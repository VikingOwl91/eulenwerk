//! Rekursiver Abstiegsparser für EOS.

use std::rc::Rc;

use wb_core::Diagnostic;

use crate::ast::*;
use crate::lexer::{lex, norm, Tok, Token};
use crate::Dialect;

/// Wörter, die nie als Bezeichner in einem Ausdruck stehen.
const RESERVED: [&str; 15] = [
    "wenn", "dann", "sonst", "wiederhole", "mal", "immer", "solange", "fuer", "methode", "anweisung",
    "programm", "ende", "nicht", "und", "oder",
];

pub struct ParseResult {
    pub program: Option<Program>,
    pub diagnostics: Vec<Diagnostic>,
}

pub fn parse(src: &str, dialect: Dialect) -> ParseResult {
    let toks = match lex(src) {
        Ok(t) => t,
        Err(d) => return ParseResult { program: None, diagnostics: vec![d] },
    };
    let mut p = Parser { toks, pos: 0, dialect, diags: Vec::new() };
    match p.parse_program() {
        Ok(program) => ParseResult { program: Some(program), diagnostics: p.diags },
        Err(d) => {
            p.diags.push(d);
            ParseResult { program: None, diagnostics: p.diags }
        }
    }
}

struct Parser {
    toks: Vec<Token>,
    pos: usize,
    dialect: Dialect,
    diags: Vec<Diagnostic>,
}

type PResult<T> = Result<T, Diagnostic>;

impl Parser {
    fn peek(&self) -> &Token {
        &self.toks[self.pos.min(self.toks.len() - 1)]
    }

    fn peek_at(&self, n: usize) -> &Token {
        &self.toks[(self.pos + n).min(self.toks.len() - 1)]
    }

    fn next(&mut self) -> Token {
        let t = self.peek().clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }

    fn err<T>(&self, msg: impl Into<String>) -> PResult<T> {
        let t = self.peek();
        Err(Diagnostic::error(t.line, t.col, msg))
    }

    fn warn(&mut self, line: usize, col: usize, msg: &str) {
        self.diags.push(Diagnostic::warning(line, col, msg));
    }

    fn is_op(&self, op: &str) -> bool {
        matches!(&self.peek().tok, Tok::Op(o) if *o == op)
    }

    fn eat_op(&mut self, op: &str) -> bool {
        if self.is_op(op) {
            self.next();
            true
        } else {
            false
        }
    }

    fn expect_op(&mut self, op: &str) -> PResult<()> {
        if self.eat_op(op) {
            Ok(())
        } else {
            self.err(format!("'{}' erwartet", op))
        }
    }

    fn word_norm(&self) -> Option<String> {
        match &self.peek().tok {
            Tok::Word(w) => Some(norm(w)),
            _ => None,
        }
    }

    fn is_word(&self, w: &str) -> bool {
        self.word_norm().as_deref() == Some(w)
    }

    fn eat_word(&mut self, w: &str) -> bool {
        if self.is_word(w) {
            self.next();
            true
        } else {
            false
        }
    }

    fn expect_word(&mut self, w: &str) -> PResult<()> {
        if self.eat_word(w) {
            Ok(())
        } else {
            self.err(format!("'{}' erwartet", w))
        }
    }

    fn expect_end(&mut self, kw: &'static str) -> PResult<()> {
        match &self.peek().tok {
            Tok::End(k) if *k == kw => {
                self.next();
                Ok(())
            }
            _ => self.err(format!("'*{}' erwartet", kw)),
        }
    }

    fn ident(&mut self) -> PResult<String> {
        match &self.peek().tok {
            Tok::Word(w) if !RESERVED.contains(&norm(w).as_str()) => {
                let w = w.clone();
                self.next();
                Ok(w)
            }
            _ => self.err("Bezeichner erwartet"),
        }
    }

    // ---------- Programm und Blöcke ----------

    fn parse_program(&mut self) -> PResult<Program> {
        let stmts = self.parse_block()?;
        if self.peek().tok != Tok::Eof {
            return match &self.peek().tok {
                Tok::End(k) => self.err(format!("'*{}' ohne passenden Anfang", k)),
                _ => self.err("Unerwartetes Schlüsselwort"),
            };
        }
        Ok(Program { stmts: Rc::new(stmts) })
    }

    fn at_block_end(&self) -> bool {
        match &self.peek().tok {
            Tok::Eof | Tok::End(_) => true,
            Tok::Word(w) => matches!(norm(w).as_str(), "sonst" | "ende"),
            _ => false,
        }
    }

    fn parse_block(&mut self) -> PResult<Vec<Stmt>> {
        let mut out = Vec::new();
        while !self.at_block_end() {
            if self.is_word("programm") {
                self.next();
                let mut inner = self.parse_block()?;
                self.expect_end("programm")?;
                out.append(&mut inner);
                continue;
            }
            out.push(self.parse_stmt()?);
        }
        Ok(out)
    }

    fn parse_stmt(&mut self) -> PResult<Stmt> {
        let line = self.peek().line;
        if let Some(w) = self.word_norm() {
            match w.as_str() {
                "wenn" => return self.parse_if(line),
                "wiederhole" => return self.parse_repeat(line),
                "fuer" => return self.parse_with(line),
                "methode" | "anweisung" => return self.parse_method(line),
                "dann" | "mal" | "immer" | "solange" | "nicht" | "und" | "oder" => {
                    return self.err(format!("Unerwartetes Wort '{}'", w));
                }
                _ => {}
            }
            if matches!(&self.peek_at(1).tok, Tok::Op(",") | Tok::Op(":")) {
                return self.parse_decl(line);
            }
        }
        if !matches!(&self.peek().tok, Tok::Word(_)) {
            return self.err("Anweisung erwartet");
        }
        let e = self.parse_postfix()?;
        if self.is_op(":=") || self.is_op("=") {
            self.next();
            match &e {
                Expr::Name(_) | Expr::Member(..) => {}
                _ => return self.err("Links von der Zuweisung muss ein Name oder eine Eigenschaft stehen"),
            }
            let value = self.parse_expr()?;
            return Ok(Stmt::Assign { target: e, value, line });
        }
        match e {
            Expr::Call { .. } => Ok(Stmt::ExprStmt { expr: e, line }),
            _ => self.err("Anweisung erwartet (Aufruf oder Zuweisung)"),
        }
    }

    fn parse_decl(&mut self, line: usize) -> PResult<Stmt> {
        let mut names = vec![self.ident()?];
        while self.eat_op(",") {
            names.push(self.ident()?);
        }
        self.expect_op(":")?;
        let type_name = self.ident()?;
        Ok(Stmt::VarDecl { names, type_name, line })
    }

    fn parse_if(&mut self, line: usize) -> PResult<Stmt> {
        self.next();
        let cond = self.parse_expr()?;
        self.expect_word("dann")?;
        let then_body = self.parse_block()?;
        let else_body = if self.eat_word("sonst") { self.parse_block()? } else { Vec::new() };
        self.expect_end("wenn")?;
        Ok(Stmt::If { cond, then_body: Rc::new(then_body), else_body: Rc::new(else_body), line })
    }

    fn parse_repeat(&mut self, line: usize) -> PResult<Stmt> {
        self.next();
        if self.eat_word("immer") {
            let body = self.parse_block()?;
            self.expect_end("wiederhole")?;
            return Ok(Stmt::RepeatForever { body: Rc::new(body), line });
        }
        if self.eat_word("solange") {
            let cond = self.parse_expr()?;
            let body = self.parse_block()?;
            self.expect_end("wiederhole")?;
            return Ok(Stmt::RepeatWhile { cond, body: Rc::new(body), line });
        }
        let count = self.parse_expr()?;
        self.expect_word("mal")?;
        let body = self.parse_block()?;
        self.expect_end("wiederhole")?;
        Ok(Stmt::RepeatCount { count, body: Rc::new(body), line })
    }

    fn parse_with(&mut self, line: usize) -> PResult<Stmt> {
        self.next();
        let target = self.ident()?;
        let body = self.parse_block()?;
        self.expect_end("fuer")?;
        Ok(Stmt::With { target, body: Rc::new(body), line })
    }

    fn parse_method(&mut self, line: usize) -> PResult<Stmt> {
        let start = self.next();
        let kw: &'static str = match &start.tok {
            Tok::Word(w) if norm(w) == "anweisung" => "anweisung",
            _ => "methode",
        };
        let name = self.ident()?;
        let mut params = Vec::new();
        if self.eat_op("(") {
            if !self.is_op(")") {
                loop {
                    let by_ref = self.eat_word("var");
                    let mut names = vec![self.ident()?];
                    while self.eat_op(",") {
                        names.push(self.ident()?);
                    }
                    self.expect_op(":")?;
                    let type_name = self.ident()?;
                    for n in names {
                        params.push(Param { name: n, type_name: type_name.clone(), by_ref });
                    }
                    if self.is_op(";") {
                        let t = self.peek().clone();
                        if self.dialect == Dialect::Eos2 {
                            self.warn(t.line, t.col, "In EOS 2 trennt ',' die Parameter, nicht ';'");
                        }
                        self.next();
                        continue;
                    }
                    if self.eat_op(",") {
                        continue;
                    }
                    break;
                }
            }
            self.expect_op(")")?;
        }
        let return_type = if self.eat_op(":") { Some(self.ident()?) } else { None };
        let body = self.parse_block()?;
        let t = self.peek().clone();
        match &t.tok {
            Tok::Word(w) if norm(w) == "ende" => {
                if self.dialect == Dialect::Eos2 {
                    self.warn(t.line, t.col, "In EOS 2 endet eine Methode mit '*methode', nicht mit 'ende'");
                }
                self.next();
            }
            Tok::End(k) if *k == kw => {
                if self.dialect == Dialect::Eos1 {
                    self.warn(t.line, t.col, "In EOS 1 endet eine Methode mit 'ende', nicht mit '*methode'");
                }
                self.next();
            }
            _ => return self.err(format!("'ende' oder '*{}' erwartet", kw)),
        }
        Ok(Stmt::MethodDef(Rc::new(MethodDef {
            name,
            params,
            return_type,
            body: Rc::new(body),
            line,
        })))
    }

    // ---------- Ausdrücke ----------

    pub fn parse_expr(&mut self) -> PResult<Expr> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> PResult<Expr> {
        let mut l = self.parse_and()?;
        while self.eat_word("oder") {
            let r = self.parse_and()?;
            l = Expr::Binary("oder", Box::new(l), Box::new(r));
        }
        Ok(l)
    }

    fn parse_and(&mut self) -> PResult<Expr> {
        let mut l = self.parse_not()?;
        while self.eat_word("und") {
            let r = self.parse_not()?;
            l = Expr::Binary("und", Box::new(l), Box::new(r));
        }
        Ok(l)
    }

    fn parse_not(&mut self) -> PResult<Expr> {
        if self.eat_word("nicht") {
            let e = self.parse_not()?;
            return Ok(Expr::Unary("nicht", Box::new(e)));
        }
        self.parse_cmp()
    }

    fn parse_cmp(&mut self) -> PResult<Expr> {
        let l = self.parse_add()?;
        let op: Option<&'static str> = match &self.peek().tok {
            Tok::Op("=") => Some("="),
            Tok::Op("<>") => Some("<>"),
            Tok::Op("<") => Some("<"),
            Tok::Op("<=") => Some("<="),
            Tok::Op(">") => Some(">"),
            Tok::Op(">=") => Some(">="),
            _ => None,
        };
        if let Some(op) = op {
            self.next();
            let r = self.parse_add()?;
            return Ok(Expr::Binary(op, Box::new(l), Box::new(r)));
        }
        Ok(l)
    }

    fn parse_add(&mut self) -> PResult<Expr> {
        let mut l = self.parse_mul()?;
        loop {
            let op: &'static str = match &self.peek().tok {
                Tok::Op("+") => "+",
                Tok::Op("-") => "-",
                _ => break,
            };
            self.next();
            let r = self.parse_mul()?;
            l = Expr::Binary(op, Box::new(l), Box::new(r));
        }
        Ok(l)
    }

    fn parse_mul(&mut self) -> PResult<Expr> {
        let mut l = self.parse_unary()?;
        loop {
            let op: &'static str = match &self.peek().tok {
                Tok::Op("*") => "*",
                Tok::Op("/") => "/",
                _ => break,
            };
            self.next();
            let r = self.parse_unary()?;
            l = Expr::Binary(op, Box::new(l), Box::new(r));
        }
        Ok(l)
    }

    fn parse_unary(&mut self) -> PResult<Expr> {
        if self.eat_op("-") {
            let e = self.parse_unary()?;
            return Ok(Expr::Unary("-", Box::new(e)));
        }
        if self.eat_op("+") {
            return self.parse_unary();
        }
        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> PResult<Expr> {
        let mut e = self.parse_primary()?;
        while self.is_op(".") {
            self.next();
            let name = match &self.peek().tok {
                Tok::Word(w) => w.clone(),
                _ => return self.err("Name nach '.' erwartet"),
            };
            self.next();
            if self.is_op("(") {
                let args = self.parse_args()?;
                e = Expr::Call { target: Some(Box::new(e)), name, args };
            } else {
                e = Expr::Member(Box::new(e), name);
            }
        }
        Ok(e)
    }

    fn parse_args(&mut self) -> PResult<Vec<Expr>> {
        self.expect_op("(")?;
        let mut args = Vec::new();
        if !self.is_op(")") {
            loop {
                args.push(self.parse_expr()?);
                if self.eat_op(",") || self.eat_op(";") {
                    continue;
                }
                break;
            }
        }
        self.expect_op(")")?;
        Ok(args)
    }

    fn parse_primary(&mut self) -> PResult<Expr> {
        let t = self.peek().clone();
        match t.tok {
            Tok::Int(v) => {
                self.next();
                Ok(Expr::Int(v))
            }
            Tok::Real(v) => {
                self.next();
                Ok(Expr::Real(v))
            }
            Tok::Str(s) => {
                self.next();
                Ok(Expr::Str(s))
            }
            Tok::Color(c) => {
                self.next();
                if self.dialect == Dialect::Eos1 {
                    self.warn(t.line, t.col, "Hex-Farben gibt es erst ab EOS 2");
                }
                Ok(Expr::Color(c))
            }
            Tok::Op("(") => {
                self.next();
                let e = self.parse_expr()?;
                self.expect_op(")")?;
                Ok(e)
            }
            Tok::Word(_) => {
                let name = self.ident()?;
                if self.is_op("(") {
                    let args = self.parse_args()?;
                    Ok(Expr::Call { target: None, name, args })
                } else {
                    Ok(Expr::Name(name))
                }
            }
            _ => self.err("Ausdruck erwartet"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(src: &str, d: Dialect) -> Program {
        let r = parse(src, d);
        assert!(r.diagnostics.iter().all(|x| !x.is_error()), "{:?}", r.diagnostics);
        r.program.unwrap()
    }

    #[test]
    fn parses_decl_and_calls_on_one_line() {
        let p = ok("k1,k2:KREIS\nf:FENSTER\nf.zeichne(k1) f.zeichne(k2)", Dialect::Eos2);
        assert_eq!(p.stmts.len(), 4);
        assert!(matches!(&p.stmts[0], Stmt::VarDecl { names, .. } if names.len() == 2));
    }

    #[test]
    fn parses_property_assignment_both_forms() {
        let p = ok("r:RECHTECK\nr.links := -50\nr.oben = 40", Dialect::Eos1);
        assert!(matches!(&p.stmts[1], Stmt::Assign { .. }));
        assert!(matches!(&p.stmts[2], Stmt::Assign { .. }));
    }

    #[test]
    fn parses_methods_both_dialects() {
        ok("methode a(i,j:integer)\ng:Integer\ng := i\nende", Dialect::Eos1);
        ok("methode a(n: integer, l: real)\nwenn n > 0 dann a(n-1, l) *wenn\n*methode", Dialect::Eos2);
        ok("methode a(var i:integer; j:integer)\ni := i + j\nende", Dialect::Eos1);
    }

    #[test]
    fn dialect_mismatch_is_a_warning() {
        let r = parse("methode a()\nende", Dialect::Eos2);
        assert!(r.program.is_some());
        assert!(r.diagnostics.iter().any(|d| d.severity == "warning"));
        let r = parse("methode a()\n*methode", Dialect::Eos3);
        assert!(r.diagnostics.is_empty());
    }

    #[test]
    fn parses_loops_and_conditions() {
        ok(
            "wiederhole 3 mal\nwiederhole solange nicht k.x = 3 und wahr\nk.x := k.x + 1\n*wiederhole\n*wiederhole\nwiederhole immer\n*wiederhole",
            Dialect::Eos2,
        );
        ok("wenn i = 361 dann i := 0 *wenn", Dialect::Eos1);
        ok("wenn a dann b() sonst c() *wenn", Dialect::Eos1);
        ok("für r\nrechtsSetzen(30)\n*für", Dialect::Eos1);
    }

    #[test]
    fn reports_errors_with_position() {
        let r = parse("wenn a dann\nb()", Dialect::Eos2);
        assert!(r.program.is_none());
        assert!(r.diagnostics[0].is_error());
        let r = parse("*wenn", Dialect::Eos2);
        assert!(r.program.is_none());
    }

    #[test]
    fn expression_precedence() {
        let p = ok("x := 1 + 2 * 3", Dialect::Eos2);
        match &p.stmts[0] {
            Stmt::Assign { value: Expr::Binary("+", _, r), .. } => {
                assert!(matches!(**r, Expr::Binary("*", _, _)));
            }
            other => panic!("{:?}", other),
        }
    }
}
