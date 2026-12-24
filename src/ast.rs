use crate::lexer::Span;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TypeExpr {
    U8,
    I32,
    I64,
    U32,
    U64,
    F32,
    F64,
    Bool,
    Void,
    Str,
    Bytes,
    Style,
    List(Box<TypeExpr>),
    Vec3,
    Ball3,
    Rotor3,
    Named(String),
}

impl TypeExpr {
    pub fn from_name(name: &str) -> Self {
        match name {
            "u8" => TypeExpr::U8,
            "i32" => TypeExpr::I32,
            "i64" => TypeExpr::I64,
            "u32" => TypeExpr::U32,
            "u64" => TypeExpr::U64,
            "f32" => TypeExpr::F32,
            "f64" => TypeExpr::F64,
            "bool" => TypeExpr::Bool,
            "void" => TypeExpr::Void,
            "str" => TypeExpr::Str,
            "Bytes" => TypeExpr::Bytes,
            "Style" => TypeExpr::Style,
            "vec3" => TypeExpr::Vec3,
            "ball3" => TypeExpr::Ball3,
            "rotor3" => TypeExpr::Rotor3,
            other => TypeExpr::Named(other.to_string()),
        }
    }

    pub fn is_int(&self) -> bool {
        matches!(
            self,
            TypeExpr::U8 | TypeExpr::I32 | TypeExpr::I64 | TypeExpr::U32 | TypeExpr::U64
        )
    }

    pub fn is_signed_int(&self) -> bool {
        matches!(self, TypeExpr::I32 | TypeExpr::I64)
    }

    pub fn is_float(&self) -> bool {
        matches!(self, TypeExpr::F32 | TypeExpr::F64)
    }

    pub fn is_numeric(&self) -> bool {
        self.is_int() || self.is_float()
    }
}

impl fmt::Display for TypeExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TypeExpr::U8 => write!(f, "u8"),
            TypeExpr::I32 => write!(f, "i32"),
            TypeExpr::I64 => write!(f, "i64"),
            TypeExpr::U32 => write!(f, "u32"),
            TypeExpr::U64 => write!(f, "u64"),
            TypeExpr::F32 => write!(f, "f32"),
            TypeExpr::F64 => write!(f, "f64"),
            TypeExpr::Bool => write!(f, "bool"),
            TypeExpr::Void => write!(f, "void"),
            TypeExpr::Str => write!(f, "str"),
            TypeExpr::Bytes => write!(f, "Bytes"),
            TypeExpr::Style => write!(f, "Style"),
            TypeExpr::List(inner) => write!(f, "list[{}]", inner),
            TypeExpr::Vec3 => write!(f, "vec3"),
            TypeExpr::Ball3 => write!(f, "ball3"),
            TypeExpr::Rotor3 => write!(f, "rotor3"),
            TypeExpr::Named(name) => write!(f, "{}", name),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Program {
    pub items: Vec<Item>,
}

#[derive(Debug, Clone)]
pub enum Item {
    Import(String, Span),
    Struct(StructDef),
    RefStruct(RefStructDef),
    Soa(SoaDef),
    Style(StyleDef),
    Function(FnDef),
}

#[derive(Debug, Clone)]
pub enum StyleValue {
    Ident(String),
    Number(f32),
    NumberPair(f32, f32),
    Color(u32),
    Border(f32, u32),
    Bool(bool),
}

#[derive(Debug, Clone)]
pub struct StyleProp {
    pub name: String,
    pub value: StyleValue,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct StyleDef {
    pub name: String,
    pub parent: Option<String>,
    pub props: Vec<StyleProp>,
    pub hover_props: Vec<StyleProp>,
    pub active_props: Vec<StyleProp>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct RefStructDef {
    pub name: String,
    pub fields: Vec<FieldDef>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct FieldDef {
    pub name: String,
    pub ty: TypeExpr,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct StructDef {
    pub name: String,
    pub fields: Vec<FieldDef>,
    pub invariants: Vec<ContractClause>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct SoaDef {
    pub name: String,
    pub fields: Vec<FieldDef>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub is_mut: bool,
    pub ty: TypeExpr,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct ContractClause {
    pub expr: Expr,
    pub text: String,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct FnDef {
    pub name: String,
    pub is_kernel: bool,
    pub params: Vec<Param>,
    pub ret_type: TypeExpr,
    pub requires: Vec<ContractClause>,
    pub ensures: Vec<ContractClause>,
    pub body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum AssignTarget {
    Var(String),
    Field {
        base: String,
        field: String,
    },
    Index {
        base: String,
        index: Expr,
    },
    SoaIndex {
        base: String,
        field: String,
        index: Expr,
    },
}

#[derive(Debug, Clone)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum StmtKind {
    Let {
        name: String,
        ty: Option<TypeExpr>,
        value: Expr,
        mutable: bool,
    },
    Assign {
        target: AssignTarget,
        value: Expr,
    },
    If {
        cond: Expr,
        then_body: Vec<Stmt>,
        elsif_branches: Vec<(Expr, Vec<Stmt>)>,
        else_body: Option<Vec<Stmt>>,
    },
    While {
        cond: Expr,
        invariants: Vec<ContractClause>,
        body: Vec<Stmt>,
    },
    For {
        var: String,
        start: Expr,
        end: Expr,
        invariants: Vec<ContractClause>,
        body: Vec<Stmt>,
    },
    Settle {
        var: String,
        start: Expr,
        end: Expr,
        until: Expr,
        invariants: Vec<ContractClause>,
        body: Vec<Stmt>,
    },
    Arena {
        name: String,
        body: Vec<Stmt>,
    },
    UiPanel {
        style: Expr,
        body: Vec<Stmt>,
    },
    Return {
        value: Option<Expr>,
    },
    Break,
    Continue,
    Assert {
        cond: Expr,
        text: String,
    },
    ExprStmt {
        expr: Expr,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnaryOp {
    Neg,
    Not,
}

impl fmt::Display for UnaryOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnaryOp::Neg => write!(f, "-"),
            UnaryOp::Not => write!(f, "not "),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

impl BinaryOp {
    pub fn is_comparison(self) -> bool {
        matches!(
            self,
            BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge
        )
    }

    pub fn is_logical(self) -> bool {
        matches!(self, BinaryOp::And | BinaryOp::Or)
    }

    pub fn is_arithmetic(self) -> bool {
        matches!(
            self,
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod
        )
    }

    pub fn is_bitwise(self) -> bool {
        matches!(
            self,
            BinaryOp::BitAnd | BinaryOp::BitOr | BinaryOp::BitXor | BinaryOp::Shl | BinaryOp::Shr
        )
    }
}

impl fmt::Display for BinaryOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::Mod => "%",
            BinaryOp::BitAnd => "&",
            BinaryOp::BitOr => "|",
            BinaryOp::BitXor => "^",
            BinaryOp::Shl => "<<",
            BinaryOp::Shr => ">>",
            BinaryOp::Eq => "==",
            BinaryOp::Ne => "!=",
            BinaryOp::Lt => "<",
            BinaryOp::Le => "<=",
            BinaryOp::Gt => ">",
            BinaryOp::Ge => ">=",
            BinaryOp::And => "and",
            BinaryOp::Or => "or",
        };
        write!(f, "{}", s)
    }
}

#[derive(Debug, Clone)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum ExprKind {
    IntLit(i64),
    FloatLit(f64),
    BoolLit(bool),
    StrLit(String),
    Nil,
    Var(String),
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        callee: String,
        args: Vec<Expr>,
    },
    MethodCall {
        object: Box<Expr>,
        method: String,
        args: Vec<Expr>,
    },
    ListNew {
        elem_ty: Option<TypeExpr>,
    },
    BytesNew {
        len: Box<Expr>,
    },
    StructLit {
        name: String,
        fields: Vec<(String, Expr)>,
    },
    SoaAlloc {
        soa_name: String,
        arena_name: String,
        count: Box<Expr>,
    },
    FieldAccess {
        object: Box<Expr>,
        field: String,
    },
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },
    SoaIndex {
        object: Box<Expr>,
        field: String,
        index: Box<Expr>,
    },
    Cast {
        expr: Box<Expr>,
        ty: TypeExpr,
    },
}

pub fn format_expr_summary(expr: &Expr) -> String {
    match &expr.kind {
        ExprKind::IntLit(v) => v.to_string(),
        ExprKind::FloatLit(v) => format!("{}", v),
        ExprKind::BoolLit(b) => b.to_string(),
        ExprKind::StrLit(s) => format!("\"{}\"", s),
        ExprKind::Nil => "nil".to_string(),
        ExprKind::Var(name) => name.clone(),
        ExprKind::Unary { op, operand } => format!("{}{}", op, format_expr_summary(operand)),
        ExprKind::Binary { op, left, right } => {
            format!(
                "{} {} {}",
                format_expr_summary(left),
                op,
                format_expr_summary(right)
            )
        }
        ExprKind::Call { callee, args } => {
            let a: Vec<String> = args.iter().map(format_expr_summary).collect();
            format!("{}({})", callee, a.join(", "))
        }
        ExprKind::MethodCall {
            object,
            method,
            args,
        } => {
            let a: Vec<String> = args.iter().map(format_expr_summary).collect();
            format!("{}.{}({})", format_expr_summary(object), method, a.join(", "))
        }
        ExprKind::ListNew { elem_ty } => match elem_ty {
            Some(t) => format!("list[{}].new()", t),
            None => "List.new()".to_string(),
        },
        ExprKind::BytesNew { len } => format!("Bytes.new({})", format_expr_summary(len)),
        ExprKind::Index { object, index } => {
            format!("{}[{}]", format_expr_summary(object), format_expr_summary(index))
        }
        ExprKind::StructLit { name, fields } => {
            let f: Vec<String> = fields
                .iter()
                .map(|(k, v)| format!("{}: {}", k, format_expr_summary(v)))
                .collect();
            format!("{} {{ {} }}", name, f.join(", "))
        }
        ExprKind::SoaAlloc {
            soa_name,
            arena_name,
            count,
        } => format!(
            "{}.alloc({}, {})",
            soa_name,
            arena_name,
            format_expr_summary(count)
        ),
        ExprKind::FieldAccess { object, field } => {
            format!("{}.{}", format_expr_summary(object), field)
        }
        ExprKind::SoaIndex {
            object,
            field,
            index,
        } => format!(
            "{}.{}[{}]",
            format_expr_summary(object),
            field,
            format_expr_summary(index)
        ),
        ExprKind::Cast { expr, ty } => format!("({} as {})", format_expr_summary(expr), ty),
    }
}
