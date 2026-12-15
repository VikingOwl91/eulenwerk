//! Syntaxbaum.

use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Int(i64),
    Real(f64),
    Str(String),
    Color(String),
    Name(String),
    Member(Box<Expr>, String),
    Call { target: Option<Box<Expr>>, name: String, args: Vec<Expr> },
    /// `-` oder `nicht`
    Unary(&'static str, Box<Expr>),
    /// `+ - * / = <> < <= > >= und oder`
    Binary(&'static str, Box<Expr>, Box<Expr>),
}

pub type Body = Rc<Vec<Stmt>>;

#[derive(Clone, Debug)]
pub struct Param {
    pub name: String,
    pub type_name: String,
    pub by_ref: bool,
}

#[derive(Debug)]
pub struct MethodDef {
    pub name: String,
    pub params: Vec<Param>,
    pub return_type: Option<String>,
    pub body: Body,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub enum Stmt {
    VarDecl { names: Vec<String>, type_name: String, line: usize },
    Assign { target: Expr, value: Expr, line: usize },
    ExprStmt { expr: Expr, line: usize },
    If { cond: Expr, then_body: Body, else_body: Body, line: usize },
    RepeatCount { count: Expr, body: Body, line: usize },
    RepeatForever { body: Body, line: usize },
    RepeatWhile { cond: Expr, body: Body, line: usize },
    With { target: String, body: Body, line: usize },
    MethodDef(Rc<MethodDef>),
}

impl Stmt {
    pub fn line(&self) -> usize {
        match self {
            Stmt::VarDecl { line, .. }
            | Stmt::Assign { line, .. }
            | Stmt::ExprStmt { line, .. }
            | Stmt::If { line, .. }
            | Stmt::RepeatCount { line, .. }
            | Stmt::RepeatForever { line, .. }
            | Stmt::RepeatWhile { line, .. }
            | Stmt::With { line, .. } => *line,
            Stmt::MethodDef(m) => m.line,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Program {
    pub stmts: Body,
}
