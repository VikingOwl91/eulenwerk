//! Statement-Frame-VM: führt ein EOS-Programm schrittweise aus.
//!
//! Jede Anweisung ist ein Schritt. Schleifen und Methodenaufrufe liegen auf einem expliziten
//! Frame-Stack, sodass `step(n)` an beliebiger Stelle (auch mitten in `wiederhole immer` oder in
//! einer Rekursion) anhalten und später weitermachen kann. Aufrufe innerhalb von Ausdrücken
//! (`wenn nicht versuch() dann`) laufen dagegen synchron bis zum Ende der Methode.

use std::collections::HashMap;
use std::rc::Rc;

use wb_core::{Diagnostic, ObjectSnapshot, RuntimeSession, SessionState, StepStatus};

use crate::ast::*;
use crate::lexer::norm;
use crate::parser::parse;
use crate::value::{is_enum_const, named_color, Value};
use crate::world2d::{Class, World2D};
use crate::Dialect;

const MAX_DEPTH: usize = 256;
const SYNC_CALL_LIMIT: u64 = 2_000_000;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Int,
    Real,
    Bool,
    Str,
    Obj,
}

struct Var {
    name: String,
    type_name: String,
    kind: Kind,
    value: Value,
}

#[derive(Default)]
struct Scope {
    vars: HashMap<String, Var>,
    order: Vec<String>,
    /// (Parametername, Name der Variable beim Aufrufer) für `var`-Parameter.
    writeback: Vec<(String, String)>,
}

enum LoopKind {
    Count(i64),
    Forever,
    While(Expr),
}

enum Frame {
    Block { body: Body, pc: usize },
    Loop { body: Body, pc: usize, kind: LoopKind },
    With { body: Body, pc: usize, target: usize },
    Call { body: Body, pc: usize },
}

pub struct Eos2dSession {
    dialect: Dialect,
    provider_id: String,
    world: World2D,
    methods: HashMap<String, Rc<MethodDef>>,
    scopes: Vec<Scope>,
    frames: Vec<Frame>,
    status: StepStatus,
    steps: u64,
    diags: Vec<Diagnostic>,
    output: Vec<String>,
    rng: u64,
    cur_line: usize,
    last_ret: Option<Value>,
}

/// Nur Syntaxprüfung.
pub fn check(src: &str, dialect: Dialect) -> Vec<Diagnostic> {
    parse(src, dialect).diagnostics
}

fn kind_of(type_norm: &str) -> Option<Kind> {
    match type_norm {
        "integer" => Some(Kind::Int),
        "real" => Some(Kind::Real),
        "string" => Some(Kind::Str),
        "boolean" => Some(Kind::Bool),
        n if Class::from_norm(n).is_some() => Some(Kind::Obj),
        _ => None,
    }
}

fn default_value(kind: Kind) -> Value {
    match kind {
        Kind::Int => Value::Int(0),
        Kind::Real => Value::Real(0.0),
        Kind::Bool => Value::Bool(false),
        Kind::Str => Value::Str(String::new()),
        Kind::Obj => Value::Void,
    }
}

fn coerce(kind: Kind, v: Value) -> Result<Value, String> {
    match (kind, v) {
        (Kind::Int, Value::Int(i)) => Ok(Value::Int(i)),
        (Kind::Int, Value::Real(r)) if r.is_finite() => Ok(Value::Int(r.trunc() as i64)),
        (Kind::Real, Value::Int(i)) => Ok(Value::Real(i as f64)),
        (Kind::Real, Value::Real(r)) => Ok(Value::Real(r)),
        (Kind::Bool, Value::Bool(b)) => Ok(Value::Bool(b)),
        (Kind::Str, Value::Str(s)) => Ok(Value::Str(s)),
        (Kind::Str, v @ (Value::Int(_) | Value::Real(_) | Value::Bool(_))) => Ok(Value::Str(v.display())),
        (Kind::Obj, Value::Obj(o)) => Ok(Value::Obj(o)),
        (k, v) => Err(format!("Ein Wert vom Typ {} passt nicht zu {:?}", v.type_name(), k)),
    }
}

impl Eos2dSession {
    pub fn new(provider_id: &str, dialect: Dialect, src: &str) -> Self {
        let result = parse(src, dialect);
        let mut s = Eos2dSession {
            dialect,
            provider_id: provider_id.to_string(),
            world: World2D::new(dialect),
            methods: HashMap::new(),
            scopes: vec![Scope::default()],
            frames: Vec::new(),
            status: StepStatus::Ready,
            steps: 0,
            diags: result.diagnostics.clone(),
            output: Vec::new(),
            rng: 0x2545_F491_4F6C_DD1D,
            cur_line: 1,
            last_ret: None,
        };
        let first_error = result.diagnostics.iter().find(|d| d.is_error()).cloned();
        match (result.program, first_error) {
            (Some(program), None) => {
                for st in program.stmts.iter() {
                    if let Stmt::MethodDef(m) = st {
                        let key = norm(&m.name);
                        if s.methods.contains_key(&key) {
                            s.diags.push(Diagnostic::error(m.line, 1, format!("Methode '{}' ist doppelt definiert", m.name)));
                            s.status = StepStatus::Error(format!("Methode '{}' ist doppelt definiert", m.name));
                        }
                        s.methods.insert(key, m.clone());
                    }
                }
                if s.status == StepStatus::Ready {
                    s.frames.push(Frame::Block { body: program.stmts.clone(), pc: 0 });
                    if dialect != Dialect::Eos1 {
                        s.insert_var("fenster", "Fenster", Kind::Obj, Value::Obj(0));
                    }
                }
            }
            (_, err) => {
                let msg = err.map(|d| d.message).unwrap_or_else(|| "Syntaxfehler".into());
                s.status = StepStatus::Error(msg);
            }
        }
        s
    }

    fn rand(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x
    }

    fn insert_var(&mut self, name: &str, type_name: &str, kind: Kind, value: Value) {
        let key = norm(name);
        let scope = self.scopes.last_mut().expect("scope");
        scope.order.push(key.clone());
        scope.vars.insert(key, Var { name: name.to_string(), type_name: type_name.to_string(), kind, value });
    }

    fn find_var(&self, key: &str) -> Option<&Var> {
        self.scopes.last().and_then(|s| s.vars.get(key)).or_else(|| self.scopes[0].vars.get(key))
    }

    fn assign_var(&mut self, key: &str, v: Value) -> Result<bool, String> {
        let last = self.scopes.len() - 1;
        let idx = if self.scopes[last].vars.contains_key(key) {
            last
        } else if self.scopes[0].vars.contains_key(key) {
            0
        } else {
            return Ok(false);
        };
        let var = self.scopes[idx].vars.get_mut(key).expect("var");
        var.value = coerce(var.kind, v).map_err(|e| format!("Zuweisung an '{}': {}", var.name, e))?;
        Ok(true)
    }

    fn with_target(&self) -> Option<usize> {
        self.frames.iter().rev().find_map(|f| match f {
            Frame::With { target, .. } => Some(*target),
            _ => None,
        })
    }

    fn declare(&mut self, name: &str, type_name: &str) -> Result<(), String> {
        let tn = norm(type_name);
        let kind = match kind_of(&tn) {
            Some(k) => k,
            None => {
                return Err(match tn.as_str() {
                    "roboter" | "welt" => {
                        format!("Die Klasse '{}' gibt es in diesem Provider noch nicht (Robot-Erweiterung fehlt)", type_name)
                    }
                    _ => format!("Unbekannter Typ '{}'", type_name),
                })
            }
        };
        let key = norm(name);
        if self.scopes.last().expect("scope").vars.contains_key(&key) {
            return Err(format!("'{}' ist schon deklariert", name));
        }
        let value = if kind == Kind::Obj {
            let class = Class::from_norm(&tn).expect("class");
            let id = self.world.create(class, name);
            Value::Obj(id)
        } else {
            default_value(kind)
        };
        self.insert_var(name, type_name, kind, value);
        Ok(())
    }

    // ---------- Schritt ----------

    fn step_one(&mut self) -> Result<bool, String> {
        let stmt = {
            let top = match self.frames.last_mut() {
                Some(t) => t,
                None => return Ok(false),
            };
            match top {
                Frame::Block { body, pc } | Frame::Loop { body, pc, .. } | Frame::With { body, pc, .. } | Frame::Call { body, pc } => {
                    if *pc < body.len() {
                        let s = body[*pc].clone();
                        *pc += 1;
                        Some(s)
                    } else {
                        None
                    }
                }
            }
        };
        self.steps += 1;
        match stmt {
            Some(s) => {
                self.cur_line = s.line();
                self.exec(s)?;
            }
            None => self.finish_frame()?,
        }
        Ok(true)
    }

    fn finish_frame(&mut self) -> Result<(), String> {
        match self.frames.pop() {
            Some(Frame::Loop { body, kind, .. }) => match kind {
                LoopKind::Forever => self.frames.push(Frame::Loop { body, pc: 0, kind: LoopKind::Forever }),
                LoopKind::Count(r) => {
                    if r > 0 {
                        self.frames.push(Frame::Loop { body, pc: 0, kind: LoopKind::Count(r - 1) });
                    }
                }
                LoopKind::While(cond) => {
                    if self.eval(&cond)?.as_bool()? {
                        self.frames.push(Frame::Loop { body, pc: 0, kind: LoopKind::While(cond) });
                    }
                }
            },
            Some(Frame::Call { .. }) => {
                let scope = self.scopes.pop().expect("call scope");
                self.last_ret = scope.vars.get("ergebnis").map(|v| v.value.clone());
                for (param, caller) in &scope.writeback {
                    if let Some(v) = scope.vars.get(param) {
                        let value = v.value.clone();
                        if !self.assign_var(caller, value)? {
                            return Err(format!("Variable '{}' nicht gefunden", caller));
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn exec(&mut self, stmt: Stmt) -> Result<(), String> {
        match stmt {
            Stmt::VarDecl { names, type_name, .. } => {
                for n in &names {
                    self.declare(n, &type_name)?;
                }
            }
            Stmt::Assign { target, value, .. } => {
                let v = self.eval(&value)?;
                self.assign(&target, v)?;
            }
            Stmt::ExprStmt { expr, .. } => self.exec_call_stmt(&expr)?,
            Stmt::If { cond, then_body, else_body, .. } => {
                let body = if self.eval(&cond)?.as_bool()? { then_body } else { else_body };
                if !body.is_empty() {
                    self.frames.push(Frame::Block { body, pc: 0 });
                }
            }
            Stmt::RepeatCount { count, body, .. } => {
                let n = match self.eval(&count)? {
                    Value::Int(i) => i,
                    Value::Real(r) if r.is_finite() => r.trunc() as i64,
                    other => return Err(format!("Anzahl muss eine Zahl sein, nicht {}", other.type_name())),
                };
                if n > 0 {
                    self.frames.push(Frame::Loop { body, pc: 0, kind: LoopKind::Count(n - 1) });
                }
            }
            Stmt::RepeatForever { body, .. } => {
                self.frames.push(Frame::Loop { body, pc: 0, kind: LoopKind::Forever });
            }
            Stmt::RepeatWhile { cond, body, .. } => {
                if self.eval(&cond)?.as_bool()? {
                    self.frames.push(Frame::Loop { body, pc: 0, kind: LoopKind::While(cond) });
                }
            }
            Stmt::With { target, body, .. } => {
                let key = norm(&target);
                match self.find_var(&key).map(|v| v.value.clone()) {
                    Some(Value::Obj(id)) => self.frames.push(Frame::With { body, pc: 0, target: id }),
                    Some(_) => return Err(format!("'{}' ist kein Objekt", target)),
                    None => return Err(format!("Unbekannte Variable '{}'", target)),
                }
            }
            Stmt::MethodDef(_) => {}
        }
        Ok(())
    }

    fn assign(&mut self, target: &Expr, v: Value) -> Result<(), String> {
        match target {
            Expr::Name(n) => {
                let key = norm(n);
                if self.assign_var(&key, v.clone())? {
                    return Ok(());
                }
                if let Some(w) = self.with_target() {
                    return self.world.set_prop(w, &key, &[v]);
                }
                Err(format!("Variable '{}' ist nicht deklariert", n))
            }
            Expr::Member(e, prop) => match self.eval(e)? {
                Value::Obj(id) => self.world.set_prop(id, &norm(prop), &[v]),
                other => Err(format!("Ein Wert vom Typ {} hat keine Eigenschaften", other.type_name())),
            },
            _ => Err("Ungültiges Zuweisungsziel".into()),
        }
    }

    fn exec_call_stmt(&mut self, expr: &Expr) -> Result<(), String> {
        if let Expr::Call { target: None, name, args } = expr {
            if let Some(m) = self.methods.get(&norm(name)).cloned() {
                return self.begin_call(&m, args);
            }
        }
        self.eval(expr).map(|_| ())
    }

    // ---------- Aufrufe ----------

    fn begin_call(&mut self, m: &Rc<MethodDef>, args: &[Expr]) -> Result<(), String> {
        if args.len() != m.params.len() {
            return Err(format!(
                "Methode '{}' erwartet {} Argument(e), bekommen {}",
                m.name,
                m.params.len(),
                args.len()
            ));
        }
        if self.scopes.len() > MAX_DEPTH {
            return Err("Rekursionstiefe überschritten (zu viele verschachtelte Aufrufe)".into());
        }
        let mut scope = Scope::default();
        for (p, a) in m.params.iter().zip(args) {
            let tn = norm(&p.type_name);
            let kind = kind_of(&tn).ok_or_else(|| format!("Unbekannter Typ '{}'", p.type_name))?;
            let v = coerce(kind, self.eval(a)?).map_err(|e| format!("Parameter '{}': {}", p.name, e))?;
            if p.by_ref {
                match a {
                    Expr::Name(n) => scope.writeback.push((norm(&p.name), norm(n))),
                    _ => return Err(format!("Für den var-Parameter '{}' muss eine Variable übergeben werden", p.name)),
                }
            }
            let key = norm(&p.name);
            scope.order.push(key.clone());
            scope.vars.insert(key, Var { name: p.name.clone(), type_name: p.type_name.clone(), kind, value: v });
        }
        if let Some(rt) = &m.return_type {
            let kind = kind_of(&norm(rt)).ok_or_else(|| format!("Unbekannter Ergebnistyp '{}'", rt))?;
            scope.vars.insert(
                "ergebnis".into(),
                Var { name: "ergebnis".into(), type_name: rt.clone(), kind, value: default_value(kind) },
            );
        }
        self.scopes.push(scope);
        self.frames.push(Frame::Call { body: m.body.clone(), pc: 0 });
        Ok(())
    }

    fn call_sync(&mut self, m: &Rc<MethodDef>, args: &[Expr]) -> Result<Value, String> {
        let base = self.frames.len();
        self.begin_call(m, args)?;
        let mut guard = 0u64;
        while self.frames.len() > base {
            self.step_one()?;
            guard += 1;
            if guard > SYNC_CALL_LIMIT {
                return Err(format!("Die Methode '{}' läuft zu lange", m.name));
            }
        }
        Ok(self.last_ret.take().unwrap_or(Value::Void))
    }

    fn eval_args(&mut self, args: &[Expr]) -> Result<Vec<Value>, String> {
        args.iter().map(|a| self.eval(a)).collect()
    }

    fn builtin(&mut self, name: &str, args: &[Value]) -> Result<Option<Value>, String> {
        let n1 = |args: &[Value]| -> Result<f64, String> {
            args.first().ok_or_else(|| format!("'{}' braucht ein Argument", name))?.as_f64()
        };
        let v = match name {
            "round" => Value::Int(n1(args)?.round() as i64),
            "trunc" => Value::Int(n1(args)?.trunc() as i64),
            "abs" => match args.first() {
                Some(Value::Int(i)) => Value::Int(i.abs()),
                _ => Value::Real(n1(args)?.abs()),
            },
            "sqrt" | "wurzel" => {
                let x = n1(args)?;
                if x < 0.0 {
                    return Err("Die Wurzel einer negativen Zahl gibt es nicht".into());
                }
                Value::Real(x.sqrt())
            }
            "sin" => Value::Real(n1(args)?.to_radians().sin()),
            "cos" => Value::Real(n1(args)?.to_radians().cos()),
            "tan" => Value::Real(n1(args)?.to_radians().tan()),
            "arctan" => Value::Real(n1(args)?.atan().to_degrees()),
            "zufall" => {
                if args.len() < 2 {
                    return Err("'zufall' braucht zwei Argumente (von, bis)".into());
                }
                let (a, b) = (args[0].as_f64()? as i64, args[1].as_f64()? as i64);
                let (lo, hi) = (a.min(b), a.max(b));
                let span = (hi - lo + 1) as u64;
                Value::Int(lo + (self.rand() % span) as i64)
            }
            _ => return Ok(None),
        };
        Ok(Some(v))
    }

    // ---------- Ausdrücke ----------

    fn eval(&mut self, e: &Expr) -> Result<Value, String> {
        match e {
            Expr::Int(i) => Ok(Value::Int(*i)),
            Expr::Real(r) => Ok(Value::Real(*r)),
            Expr::Str(s) => Ok(Value::Str(s.clone())),
            Expr::Color(c) => Ok(Value::Color(c.clone())),
            Expr::Name(n) => self.eval_name(n),
            Expr::Member(t, prop) => match self.eval(t)? {
                Value::Obj(id) => self.world.get_prop(id, &norm(prop)),
                other => Err(format!("Ein Wert vom Typ {} hat keine Eigenschaften", other.type_name())),
            },
            Expr::Call { target, name, args } => match target {
                Some(t) => match self.eval(t)? {
                    Value::Obj(id) => {
                        let a = self.eval_args(args)?;
                        self.world.call_method(id, &norm(name), &a)
                    }
                    other => Err(format!("Ein Wert vom Typ {} hat keine Methoden", other.type_name())),
                },
                None => {
                    let key = norm(name);
                    if let Some(m) = self.methods.get(&key).cloned() {
                        return self.call_sync(&m, args);
                    }
                    let a = self.eval_args(args)?;
                    if let Some(v) = self.builtin(&key, &a)? {
                        return Ok(v);
                    }
                    if let Some(w) = self.with_target() {
                        return self.world.call_method(w, &key, &a);
                    }
                    Err(format!("Unbekannte Methode oder Funktion '{}'", name))
                }
            },
            Expr::Unary(op, x) => {
                let v = self.eval(x)?;
                match (*op, v) {
                    ("-", Value::Int(i)) => Ok(Value::Int(-i)),
                    ("-", Value::Real(r)) => Ok(Value::Real(-r)),
                    ("nicht", Value::Bool(b)) => Ok(Value::Bool(!b)),
                    (o, v) => Err(format!("'{}' passt nicht zu {}", o, v.type_name())),
                }
            }
            Expr::Binary(op, l, r) => self.eval_binary(op, l, r),
        }
    }

    fn eval_name(&mut self, n: &str) -> Result<Value, String> {
        let key = norm(n);
        if let Some(v) = self.find_var(&key) {
            return Ok(v.value.clone());
        }
        if let Some(w) = self.with_target() {
            if let Ok(v) = self.world.get_prop(w, &key) {
                return Ok(v);
            }
        }
        match key.as_str() {
            "wahr" => return Ok(Value::Bool(true)),
            "falsch" => return Ok(Value::Bool(false)),
            "pi" => return Ok(Value::Real(std::f64::consts::PI)),
            _ => {}
        }
        if let Some(c) = named_color(&key) {
            return Ok(Value::Color(c.to_string()));
        }
        if is_enum_const(&key) {
            return Ok(Value::Enum(key));
        }
        Err(format!("Unbekannter Name '{}'", n))
    }

    fn eval_binary(&mut self, op: &str, l: &Expr, r: &Expr) -> Result<Value, String> {
        if op == "und" || op == "oder" {
            let a = self.eval(l)?.as_bool()?;
            if (op == "und" && !a) || (op == "oder" && a) {
                return Ok(Value::Bool(a));
            }
            return Ok(Value::Bool(self.eval(r)?.as_bool()?));
        }
        let a = self.eval(l)?;
        let b = self.eval(r)?;
        match op {
            "+" | "-" | "*" | "/" => {
                if op == "+" && (matches!(a, Value::Str(_)) || matches!(b, Value::Str(_))) {
                    return Ok(Value::Str(format!("{}{}", a.display(), b.display())));
                }
                if let (Value::Int(x), Value::Int(y)) = (&a, &b) {
                    if op != "/" {
                        let res = match op {
                            "+" => x.checked_add(*y),
                            "-" => x.checked_sub(*y),
                            _ => x.checked_mul(*y),
                        };
                        return res.map(Value::Int).ok_or_else(|| "Zahlenüberlauf".to_string());
                    }
                }
                let (x, y) = (a.as_f64()?, b.as_f64()?);
                match op {
                    "+" => Ok(Value::Real(x + y)),
                    "-" => Ok(Value::Real(x - y)),
                    "*" => Ok(Value::Real(x * y)),
                    _ => {
                        if y == 0.0 {
                            Err("Division durch null".into())
                        } else {
                            Ok(Value::Real(x / y))
                        }
                    }
                }
            }
            _ => {
                let ord = match (&a, &b) {
                    (Value::Int(_) | Value::Real(_), Value::Int(_) | Value::Real(_)) => {
                        a.as_f64()?.partial_cmp(&b.as_f64()?)
                    }
                    (Value::Str(x), Value::Str(y)) => Some(x.cmp(y)),
                    _ => {
                        if a == b {
                            Some(std::cmp::Ordering::Equal)
                        } else if matches!(op, "=" | "<>") {
                            Some(std::cmp::Ordering::Less)
                        } else {
                            return Err(format!("{} und {} lassen sich nicht vergleichen", a.type_name(), b.type_name()));
                        }
                    }
                };
                use std::cmp::Ordering::*;
                let res = match (op, ord) {
                    (_, None) => false,
                    ("=", Some(o)) => o == Equal,
                    ("<>", Some(o)) => o != Equal,
                    ("<", Some(o)) => o == Less,
                    ("<=", Some(o)) => o != Greater,
                    (">", Some(o)) => o == Greater,
                    (">=", Some(o)) => o != Less,
                    _ => return Err(format!("Unbekannter Operator '{}'", op)),
                };
                Ok(Value::Bool(res))
            }
        }
    }

    // ---------- Zustand ----------

    fn peek_line(&self) -> Option<usize> {
        match self.frames.last()? {
            Frame::Block { body, pc } | Frame::Loop { body, pc, .. } | Frame::With { body, pc, .. } | Frame::Call { body, pc } => {
                body.get(*pc).map(|s| s.line())
            }
        }
    }

    fn snapshot_objects(&self) -> Vec<ObjectSnapshot> {
        let g = &self.scopes[0];
        g.order
            .iter()
            .filter_map(|k| g.vars.get(k))
            .map(|v| match &v.value {
                Value::Obj(id) => ObjectSnapshot {
                    name: v.name.clone(),
                    class_name: self.world.class_of(*id).name().to_string(),
                    properties: self.world.describe(*id),
                },
                other => ObjectSnapshot {
                    name: v.name.clone(),
                    class_name: v.type_name.clone(),
                    properties: vec![("wert".to_string(), other.display())],
                },
            })
            .collect()
    }
}

impl RuntimeSession for Eos2dSession {
    fn step(&mut self, max_steps: usize) -> SessionState {
        if matches!(self.status, StepStatus::Finished | StepStatus::Error(_)) {
            return self.state();
        }
        self.status = StepStatus::Running;
        for _ in 0..max_steps {
            match self.step_one() {
                Ok(true) => {
                    if self.frames.is_empty() {
                        self.status = StepStatus::Finished;
                        break;
                    }
                }
                Ok(false) => {
                    self.status = StepStatus::Finished;
                    break;
                }
                Err(msg) => {
                    self.diags.push(Diagnostic::error(self.cur_line, 1, msg.clone()));
                    self.status = StepStatus::Error(msg);
                    break;
                }
            }
        }
        self.state()
    }

    fn state(&self) -> SessionState {
        let current_line = match &self.status {
            StepStatus::Error(_) => {
                self.diags.iter().rev().find(|d| d.is_error()).map(|d| d.line)
            }
            StepStatus::Finished => None,
            _ => self.peek_line().or(Some(self.cur_line)),
        };
        SessionState {
            provider_id: self.provider_id.clone(),
            status: self.status.clone(),
            current_line,
            steps_executed: self.steps,
            diagnostics: self.diags.clone(),
            objects: self.snapshot_objects(),
            scene: self.world.scene(),
            output: self.output.clone(),
        }
    }
}

impl Eos2dSession {
    pub fn dialect(&self) -> Dialect {
        self.dialect
    }
}
