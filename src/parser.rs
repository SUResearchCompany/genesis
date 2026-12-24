use crate::ast::*;
use crate::lexer::{Span, Token, TokenKind};
use std::fmt;

#[derive(Debug, Clone)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Parse error at {}:{}: {}",
            self.span.line, self.span.col, self.message
        )
    }
}

pub fn parse(tokens: &[Token]) -> Result<Program, ParseError> {
    let mut parser = Parser { tokens, pos: 0 };
    parser.parse_program()
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn current(&self) -> &'a Token {
        self.tokens
            .get(self.pos)
            .unwrap_or_else(|| self.tokens.last().unwrap())
    }

    fn peek_kind(&self) -> &'a TokenKind {
        &self.current().kind
    }

    fn peek_at(&self, offset: usize) -> &'a TokenKind {
        self.tokens
            .get(self.pos + offset)
            .map(|t| &t.kind)
            .unwrap_or(&TokenKind::Eof)
    }

    fn advance(&mut self) -> &'a Token {
        let tok = self.current();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek_kind(), TokenKind::Newline) {
            self.advance();
        }
    }

    fn expect(&mut self, expected: &TokenKind) -> Result<&'a Token, ParseError> {
        if self.peek_kind() == expected {
            Ok(self.advance())
        } else {
            Err(ParseError {
                message: format!("expected {}, found {}", expected, self.peek_kind()),
                span: self.current().span,
            })
        }
    }

    fn expect_ident(&mut self) -> Result<(String, Span), ParseError> {
        let tok = self.current();
        match &tok.kind {
            TokenKind::Ident(name) => {
                let s = name.clone();
                let span = tok.span;
                self.advance();
                Ok((s, span))
            }
            other => Err(ParseError {
                message: format!("expected identifier, found {}", other),
                span: tok.span,
            }),
        }
    }

    fn parse_type(&mut self) -> Result<TypeExpr, ParseError> {
        let (name, _) = self.expect_ident()?;
        if (name == "list" || name == "List") && matches!(self.peek_kind(), TokenKind::LBracket) {
            self.advance(); // '['
            let inner = self.parse_type()?;
            self.expect(&TokenKind::RBracket)?;
            return Ok(TypeExpr::List(Box::new(inner)));
        }
        Ok(TypeExpr::from_name(&name))
    }

    fn parse_program(&mut self) -> Result<Program, ParseError> {
        let mut items = Vec::new();
        self.skip_newlines();
        while !matches!(self.peek_kind(), TokenKind::Eof) {
            let item = match self.peek_kind() {
                TokenKind::Import => {
                    let start = self.advance().span;
                    let tok = self.current();
                    let (path, end) = match &tok.kind {
                        TokenKind::StrLit(s) => (s.clone(), tok.span),
                        other => {
                            return Err(ParseError {
                                message: format!(
                                    "expected string path after 'import', found {}",
                                    other
                                ),
                                span: tok.span,
                            });
                        }
                    };
                    self.advance();
                    Item::Import(path, start.merge(end))
                }
                TokenKind::Struct => Item::Struct(self.parse_struct()?),
                TokenKind::Ref => Item::RefStruct(self.parse_ref_struct()?),
                TokenKind::Soa => Item::Soa(self.parse_soa()?),
                TokenKind::Style => Item::Style(self.parse_style()?),
                TokenKind::Fn => Item::Function(self.parse_function(false)?),
                TokenKind::Kernel => Item::Function(self.parse_function(true)?),
                other => {
                    return Err(ParseError {
                        message: format!(
                            "expected top-level item ('import', 'fn', 'kernel', 'struct', 'ref', 'soa', or 'style'), found {}",
                            other
                        ),
                        span: self.current().span,
                    });
                }
            };
            items.push(item);
            self.skip_newlines();
        }
        Ok(Program { items })
    }

    fn parse_ref_struct(&mut self) -> Result<RefStructDef, ParseError> {
        let start = self.expect(&TokenKind::Ref)?.span;
        let (name, _) = self.expect_ident()?;
        self.skip_newlines();

        let mut fields = Vec::new();
        while !matches!(self.peek_kind(), TokenKind::End | TokenKind::Eof) {
            let (fname, fspan) = self.expect_ident()?;
            self.expect(&TokenKind::Colon)?;
            let ty = self.parse_type()?;
            fields.push(FieldDef {
                name: fname,
                ty,
                span: fspan,
            });
            self.skip_newlines();
        }
        let end = self.expect(&TokenKind::End)?.span;
        Ok(RefStructDef {
            name,
            fields,
            span: start.merge(end),
        })
    }

    fn parse_struct(&mut self) -> Result<StructDef, ParseError> {
        let start = self.expect(&TokenKind::Struct)?.span;
        let (name, _) = self.expect_ident()?;
        self.skip_newlines();

        let mut fields = Vec::new();
        let mut invariants = Vec::new();
        while !matches!(self.peek_kind(), TokenKind::End | TokenKind::Eof) {
            if matches!(self.peek_kind(), TokenKind::Invariant) {
                let inv_start = self.advance().span;
                let expr = self.parse_expr()?;
                let text = format_expr_summary(&expr);
                let span = inv_start.merge(expr.span);
                invariants.push(ContractClause { expr, text, span });
            } else {
                let (fname, fspan) = self.expect_ident()?;
                self.expect(&TokenKind::Colon)?;
                let ty = self.parse_type()?;
                fields.push(FieldDef {
                    name: fname,
                    ty,
                    span: fspan,
                });
            }
            self.skip_newlines();
        }
        let end = self.expect(&TokenKind::End)?.span;
        Ok(StructDef {
            name,
            fields,
            invariants,
            span: start.merge(end),
        })
    }

    fn parse_soa(&mut self) -> Result<SoaDef, ParseError> {
        let start = self.expect(&TokenKind::Soa)?.span;
        let (name, _) = self.expect_ident()?;
        self.skip_newlines();

        let mut fields = Vec::new();
        while !matches!(self.peek_kind(), TokenKind::End | TokenKind::Eof) {
            let (fname, fspan) = self.expect_ident()?;
            self.expect(&TokenKind::Colon)?;
            let ty = self.parse_type()?;
            fields.push(FieldDef {
                name: fname,
                ty,
                span: fspan,
            });
            self.skip_newlines();
        }
        let end = self.expect(&TokenKind::End)?.span;
        Ok(SoaDef {
            name,
            fields,
            span: start.merge(end),
        })
    }

    fn parse_style(&mut self) -> Result<StyleDef, ParseError> {
        let start = self.expect(&TokenKind::Style)?.span;
        let (name, _) = self.expect_ident()?;
        let mut parents = Vec::new();
        if matches!(self.peek_kind(), TokenKind::Lt | TokenKind::Colon) {
            self.advance();
            loop {
                let (pname, _) = self.expect_ident()?;
                parents.push(pname);
                if matches!(self.peek_kind(), TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.skip_newlines();

        let mut props = Vec::new();
        let mut hover_props = Vec::new();
        let mut active_props = Vec::new();

        while !matches!(self.peek_kind(), TokenKind::End | TokenKind::Eof) {
            // Check contextual `hover do ... end` / `active do ... end` state override blocks
            if let TokenKind::Ident(kw) = self.peek_kind() {
                if (kw == "hover" || kw == "active") && matches!(self.peek_at(1), TokenKind::Do) {
                    let is_hover = kw == "hover";
                    self.advance(); // 'hover' / 'active'
                    self.advance(); // 'do'
                    self.skip_newlines();
                    while !matches!(self.peek_kind(), TokenKind::End | TokenKind::Eof) {
                        let prop = self.parse_style_prop()?;
                        if is_hover {
                            hover_props.push(prop);
                        } else {
                            active_props.push(prop);
                        }
                        self.skip_newlines();
                    }
                    self.expect(&TokenKind::End)?;
                    self.skip_newlines();
                    continue;
                }
            }
            props.push(self.parse_style_prop()?);
            self.skip_newlines();
        }
        let end = self.expect(&TokenKind::End)?.span;
        Ok(StyleDef {
            name,
            parents,
            props,
            hover_props,
            active_props,
            span: start.merge(end),
        })
    }

    fn parse_style_prop(&mut self) -> Result<StyleProp, ParseError> {
        let (pname, pspan) = self.expect_ident()?;
        self.expect(&TokenKind::Colon)?;
        let tok = self.current();
        let (value, end_span) = match &tok.kind {
            TokenKind::ColorLit(c) => {
                let c = *c;
                let sp = tok.span;
                self.advance();
                (StyleValue::Color(c), sp)
            }
            TokenKind::True => {
                let sp = tok.span;
                self.advance();
                (StyleValue::Bool(true), sp)
            }
            TokenKind::False => {
                let sp = tok.span;
                self.advance();
                (StyleValue::Bool(false), sp)
            }
            TokenKind::End => {
                // Contextual enum value `end` in `align: end` / `justify: end`
                let sp = tok.span;
                self.advance();
                (StyleValue::Ident("end".to_string()), sp)
            }
            TokenKind::Ident(s) => {
                let s = s.clone();
                let sp = tok.span;
                self.advance();
                (StyleValue::Ident(s), sp)
            }
            TokenKind::IntLit(_) | TokenKind::FloatLit(_) | TokenKind::Minus => {
                let (n1, sp1) = self.parse_style_number()?;
                match self.peek_kind() {
                    TokenKind::ColorLit(c) => {
                        let c = *c;
                        let sp2 = self.advance().span;
                        (StyleValue::Border(n1, c), sp1.merge(sp2))
                    }
                    TokenKind::IntLit(_) | TokenKind::FloatLit(_) | TokenKind::Minus => {
                        let (n2, sp2) = self.parse_style_number()?;
                        (StyleValue::NumberPair(n1, n2), sp1.merge(sp2))
                    }
                    _ => (StyleValue::Number(n1), sp1),
                }
            }
            other => {
                return Err(ParseError {
                    message: format!(
                        "expected style property value for '{}', found {}",
                        pname, other
                    ),
                    span: tok.span,
                });
            }
        };
        Ok(StyleProp {
            name: pname,
            value,
            span: pspan.merge(end_span),
        })
    }

    fn parse_style_number(&mut self) -> Result<(f32, Span), ParseError> {
        let neg = if matches!(self.peek_kind(), TokenKind::Minus) {
            self.advance();
            true
        } else {
            false
        };
        let tok = self.current();
        let (val, sp) = match tok.kind {
            TokenKind::IntLit(v) => (v as f32, tok.span),
            TokenKind::FloatLit(v) => (v as f32, tok.span),
            ref other => {
                return Err(ParseError {
                    message: format!("expected numeric style value, found {}", other),
                    span: tok.span,
                });
            }
        };
        self.advance();
        Ok((if neg { -val } else { val }, sp))
    }

    fn parse_function(&mut self, is_kernel: bool) -> Result<FnDef, ParseError> {
        let start = if is_kernel {
            self.expect(&TokenKind::Kernel)?.span
        } else {
            self.expect(&TokenKind::Fn)?.span
        };
        let (name, _) = self.expect_ident()?;
        self.expect(&TokenKind::LParen)?;
        self.skip_newlines();

        let mut params = Vec::new();
        while !matches!(self.peek_kind(), TokenKind::RParen | TokenKind::Eof) {
            let (pname, pspan) = self.expect_ident()?;
            self.expect(&TokenKind::Colon)?;
            let is_mut = if matches!(self.peek_kind(), TokenKind::Mut) {
                self.advance();
                true
            } else {
                false
            };
            let ty = self.parse_type()?;
            params.push(Param {
                name: pname,
                is_mut,
                ty,
                span: pspan,
            });
            self.skip_newlines();
            if matches!(self.peek_kind(), TokenKind::Comma) {
                self.advance();
                self.skip_newlines();
            } else {
                break;
            }
        }
        self.expect(&TokenKind::RParen)?;

        let ret_type = if matches!(self.peek_kind(), TokenKind::Arrow) {
            self.advance();
            self.parse_type()?
        } else {
            TypeExpr::Void
        };

        self.skip_newlines();

        // Parse optional leading requires / ensures contracts
        let mut requires = Vec::new();
        let mut ensures = Vec::new();
        loop {
            match self.peek_kind() {
                TokenKind::Requires => {
                    let cspan = self.advance().span;
                    let expr = self.parse_expr()?;
                    let text = format_expr_summary(&expr);
                    let span = cspan.merge(expr.span);
                    requires.push(ContractClause { expr, text, span });
                    self.skip_newlines();
                }
                TokenKind::Ensures => {
                    let cspan = self.advance().span;
                    let expr = self.parse_expr()?;
                    let text = format_expr_summary(&expr);
                    let span = cspan.merge(expr.span);
                    ensures.push(ContractClause { expr, text, span });
                    self.skip_newlines();
                }
                _ => break,
            }
        }

        let body = self.parse_block_until(&[TokenKind::End])?;
        let end = self.expect(&TokenKind::End)?.span;

        Ok(FnDef {
            name,
            is_kernel,
            params,
            ret_type,
            requires,
            ensures,
            body,
            span: start.merge(end),
        })
    }

    fn parse_block_until(&mut self, stop_tokens: &[TokenKind]) -> Result<Vec<Stmt>, ParseError> {
        let mut stmts = Vec::new();
        self.skip_newlines();
        while !matches!(self.peek_kind(), TokenKind::Eof)
            && !stop_tokens.iter().any(|k| self.peek_kind() == k)
        {
            stmts.push(self.parse_stmt()?);
            self.skip_newlines();
        }
        Ok(stmts)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, ParseError> {
        match self.peek_kind() {
            TokenKind::Let => self.parse_let(false),
            TokenKind::Var => self.parse_let(true),
            TokenKind::If => self.parse_if(),
            TokenKind::While => self.parse_while(),
            TokenKind::For => self.parse_for(),
            TokenKind::Settle => self.parse_settle(),
            TokenKind::Arena => self.parse_arena(),
            TokenKind::Return => self.parse_return(),
            TokenKind::Break => {
                let span = self.advance().span;
                Ok(Stmt {
                    kind: StmtKind::Break,
                    span,
                })
            }
            TokenKind::Continue => {
                let span = self.advance().span;
                Ok(Stmt {
                    kind: StmtKind::Continue,
                    span,
                })
            }
            TokenKind::Assert => {
                let start = self.advance().span;
                let cond = self.parse_expr()?;
                let text = format_expr_summary(&cond);
                let span = start.merge(cond.span);
                Ok(Stmt {
                    kind: StmtKind::Assert { cond, text },
                    span,
                })
            }
            _ => self.parse_assign_or_expr_stmt(),
        }
    }

    fn parse_let(&mut self, mutable: bool) -> Result<Stmt, ParseError> {
        let start = self.advance().span;
        let (name, _) = self.expect_ident()?;
        let ty = if matches!(self.peek_kind(), TokenKind::Colon) {
            self.advance();
            Some(self.parse_type()?)
        } else {
            None
        };
        self.expect(&TokenKind::Assign)?;
        let value = self.parse_expr()?;
        let span = start.merge(value.span);
        Ok(Stmt {
            kind: StmtKind::Let {
                name,
                ty,
                value,
                mutable,
            },
            span,
        })
    }

    fn parse_if(&mut self) -> Result<Stmt, ParseError> {
        let start = self.expect(&TokenKind::If)?.span;
        let cond = self.parse_expr()?;
        self.expect(&TokenKind::Then)?;
        let then_body =
            self.parse_block_until(&[TokenKind::Elsif, TokenKind::Else, TokenKind::End])?;

        let mut elsif_branches = Vec::new();
        while matches!(self.peek_kind(), TokenKind::Elsif) {
            self.advance();
            let econd = self.parse_expr()?;
            self.expect(&TokenKind::Then)?;
            let ebody =
                self.parse_block_until(&[TokenKind::Elsif, TokenKind::Else, TokenKind::End])?;
            elsif_branches.push((econd, ebody));
        }

        let else_body = if matches!(self.peek_kind(), TokenKind::Else) {
            self.advance();
            Some(self.parse_block_until(&[TokenKind::End])?)
        } else {
            None
        };

        let end = self.expect(&TokenKind::End)?.span;
        Ok(Stmt {
            kind: StmtKind::If {
                cond,
                then_body,
                elsif_branches,
                else_body,
            },
            span: start.merge(end),
        })
    }

    fn parse_while(&mut self) -> Result<Stmt, ParseError> {
        let start = self.expect(&TokenKind::While)?.span;
        let cond = self.parse_expr()?;
        self.expect(&TokenKind::Do)?;
        self.skip_newlines();
        let invariants = self.parse_invariants()?;
        let body = self.parse_block_until(&[TokenKind::End])?;
        let end = self.expect(&TokenKind::End)?.span;
        Ok(Stmt {
            kind: StmtKind::While {
                cond,
                invariants,
                body,
            },
            span: start.merge(end),
        })
    }

    fn parse_for(&mut self) -> Result<Stmt, ParseError> {
        let start = self.expect(&TokenKind::For)?.span;
        let (var, _) = self.expect_ident()?;
        self.expect(&TokenKind::In)?;
        let range_start = self.parse_expr()?;
        self.expect(&TokenKind::DotDot)?;
        let range_end = self.parse_expr()?;
        self.expect(&TokenKind::Do)?;
        self.skip_newlines();
        let invariants = self.parse_invariants()?;
        let body = self.parse_block_until(&[TokenKind::End])?;
        let end = self.expect(&TokenKind::End)?.span;
        Ok(Stmt {
            kind: StmtKind::For {
                var,
                start: range_start,
                end: range_end,
                invariants,
                body,
            },
            span: start.merge(end),
        })
    }

    fn parse_settle(&mut self) -> Result<Stmt, ParseError> {
        let start = self.expect(&TokenKind::Settle)?.span;
        let (var, _) = self.expect_ident()?;
        self.expect(&TokenKind::In)?;
        let range_start = self.parse_expr()?;
        self.expect(&TokenKind::DotDot)?;
        let range_end = self.parse_expr()?;
        self.expect(&TokenKind::Until)?;
        let until = self.parse_expr()?;
        self.expect(&TokenKind::Do)?;
        self.skip_newlines();
        let invariants = self.parse_invariants()?;
        let body = self.parse_block_until(&[TokenKind::End])?;
        let end = self.expect(&TokenKind::End)?.span;
        Ok(Stmt {
            kind: StmtKind::Settle {
                var,
                start: range_start,
                end: range_end,
                until,
                invariants,
                body,
            },
            span: start.merge(end),
        })
    }

    fn parse_invariants(&mut self) -> Result<Vec<ContractClause>, ParseError> {
        let mut invariants = Vec::new();
        while matches!(self.peek_kind(), TokenKind::Invariant) {
            let ispan = self.advance().span;
            let expr = self.parse_expr()?;
            let text = format_expr_summary(&expr);
            let span = ispan.merge(expr.span);
            invariants.push(ContractClause { expr, text, span });
            self.skip_newlines();
        }
        Ok(invariants)
    }

    fn parse_arena(&mut self) -> Result<Stmt, ParseError> {
        let start = self.expect(&TokenKind::Arena)?.span;
        let (name, _) = self.expect_ident()?;
        let body = self.parse_block_until(&[TokenKind::End])?;
        let end = self.expect(&TokenKind::End)?.span;
        Ok(Stmt {
            kind: StmtKind::Arena { name, body },
            span: start.merge(end),
        })
    }

    fn parse_return(&mut self) -> Result<Stmt, ParseError> {
        let start = self.expect(&TokenKind::Return)?.span;
        let value = match self.peek_kind() {
            TokenKind::Newline
            | TokenKind::End
            | TokenKind::Else
            | TokenKind::Elsif
            | TokenKind::Eof => None,
            _ => Some(self.parse_expr()?),
        };
        let span = value.as_ref().map(|v| start.merge(v.span)).unwrap_or(start);
        Ok(Stmt {
            kind: StmtKind::Return { value },
            span,
        })
    }

    fn parse_assign_or_expr_stmt(&mut self) -> Result<Stmt, ParseError> {
        let lhs = self.parse_expr()?;
        if matches!(self.peek_kind(), TokenKind::Assign) {
            self.advance();
            let value = self.parse_expr()?;
            let span = lhs.span.merge(value.span);
            let target = match lhs.kind {
                ExprKind::Var(name) => AssignTarget::Var(name),
                ExprKind::FieldAccess { object, field } => match object.kind {
                    ExprKind::Var(base) => AssignTarget::Field { base, field },
                    _ => {
                        return Err(ParseError {
                            message: "field assignment base must be a variable".to_string(),
                            span: lhs.span,
                        });
                    }
                },
                ExprKind::Index { object, index } => match object.kind {
                    ExprKind::Var(base) => AssignTarget::Index {
                        base,
                        index: *index,
                    },
                    _ => {
                        return Err(ParseError {
                            message: "indexed assignment base must be a variable".to_string(),
                            span: lhs.span,
                        });
                    }
                },
                ExprKind::SoaIndex {
                    object,
                    field,
                    index,
                } => match object.kind {
                    ExprKind::Var(base) => AssignTarget::SoaIndex {
                        base,
                        field,
                        index: *index,
                    },
                    _ => {
                        return Err(ParseError {
                            message: "SoA indexed assignment base must be a variable".to_string(),
                            span: lhs.span,
                        });
                    }
                },
                _ => {
                    return Err(ParseError {
                        message: "invalid assignment target".to_string(),
                        span: lhs.span,
                    });
                }
            };
            Ok(Stmt {
                kind: StmtKind::Assign { target, value },
                span,
            })
        } else if matches!(self.peek_kind(), TokenKind::Do) {
            // Ruby/Lua block sugar: `ui_panel(StyleName) do ... end`
            let start_span = lhs.span;
            match lhs.kind {
                ExprKind::Call { callee, mut args } if callee == "ui_panel" && args.len() == 1 => {
                    self.advance(); // 'do'
                    let body = self.parse_block_until(&[TokenKind::End])?;
                    let end = self.expect(&TokenKind::End)?.span;
                    Ok(Stmt {
                        kind: StmtKind::UiPanel {
                            style: args.remove(0),
                            body,
                        },
                        span: start_span.merge(end),
                    })
                }
                _ => Err(ParseError {
                    message: "unexpected 'do' block (use 'ui_panel(Style) do ... end' for UI container blocks)".to_string(),
                    span: self.current().span,
                }),
            }
        } else {
            let span = lhs.span;
            Ok(Stmt {
                kind: StmtKind::ExprStmt { expr: lhs },
                span,
            })
        }
    }

    // ---- Expression Parser (Pratt Precedence Climbing) ----

    fn parse_expr(&mut self) -> Result<Expr, ParseError> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_and()?;
        while matches!(self.peek_kind(), TokenKind::Or) {
            self.advance();
            let right = self.parse_and()?;
            let span = left.span.merge(right.span);
            left = Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::Or,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_comparison()?;
        while matches!(self.peek_kind(), TokenKind::And) {
            self.advance();
            let right = self.parse_comparison()?;
            let span = left.span.merge(right.span);
            left = Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::And,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_bitor()?;
        loop {
            let op = match self.peek_kind() {
                TokenKind::Eq => BinaryOp::Eq,
                TokenKind::Ne => BinaryOp::Ne,
                TokenKind::Lt => BinaryOp::Lt,
                TokenKind::Le => BinaryOp::Le,
                TokenKind::Gt => BinaryOp::Gt,
                TokenKind::Ge => BinaryOp::Ge,
                _ => break,
            };
            self.advance();
            let right = self.parse_bitor()?;
            let span = left.span.merge(right.span);
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_bitor(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_bitxor()?;
        while matches!(self.peek_kind(), TokenKind::Pipe) {
            self.advance();
            let right = self.parse_bitxor()?;
            let span = left.span.merge(right.span);
            left = Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::BitOr,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_bitxor(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_bitand()?;
        while matches!(self.peek_kind(), TokenKind::Caret) {
            self.advance();
            let right = self.parse_bitand()?;
            let span = left.span.merge(right.span);
            left = Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::BitXor,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_bitand(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_shift()?;
        while matches!(self.peek_kind(), TokenKind::Amp) {
            self.advance();
            let right = self.parse_shift()?;
            let span = left.span.merge(right.span);
            left = Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::BitAnd,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_shift(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_additive()?;
        loop {
            let op = match self.peek_kind() {
                TokenKind::Shl => BinaryOp::Shl,
                TokenKind::Shr => BinaryOp::Shr,
                _ => break,
            };
            self.advance();
            let right = self.parse_additive()?;
            let span = left.span.merge(right.span);
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let op = match self.peek_kind() {
                TokenKind::Plus => BinaryOp::Add,
                TokenKind::Minus => BinaryOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_multiplicative()?;
            let span = left.span.merge(right.span);
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.parse_cast()?;
        loop {
            let op = match self.peek_kind() {
                TokenKind::Star => BinaryOp::Mul,
                TokenKind::Slash => BinaryOp::Div,
                TokenKind::Percent => BinaryOp::Mod,
                _ => break,
            };
            self.advance();
            let right = self.parse_cast()?;
            let span = left.span.merge(right.span);
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_cast(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_unary()?;
        while matches!(self.peek_kind(), TokenKind::As) {
            self.advance();
            let (ty_name, ty_span) = self.expect_ident()?;
            let ty = TypeExpr::from_name(&ty_name);
            let span = expr.span.merge(ty_span);
            expr = Expr {
                kind: ExprKind::Cast {
                    expr: Box::new(expr),
                    ty,
                },
                span,
            };
        }
        Ok(expr)
    }

    fn parse_unary(&mut self) -> Result<Expr, ParseError> {
        match self.peek_kind() {
            TokenKind::Minus => {
                let start = self.advance().span;
                let operand = self.parse_unary()?;
                let span = start.merge(operand.span);
                Ok(Expr {
                    kind: ExprKind::Unary {
                        op: UnaryOp::Neg,
                        operand: Box::new(operand),
                    },
                    span,
                })
            }
            TokenKind::Not => {
                let start = self.advance().span;
                let operand = self.parse_unary()?;
                let span = start.merge(operand.span);
                Ok(Expr {
                    kind: ExprKind::Unary {
                        op: UnaryOp::Not,
                        operand: Box::new(operand),
                    },
                    span,
                })
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.parse_primary()?;
        loop {
            match self.peek_kind() {
                TokenKind::Dot => {
                    self.advance();
                    let (field, fspan) = self.expect_ident()?;
                    // Special case: SoaType.alloc(arena_name, count)
                    if field == "alloc" && matches!(self.peek_kind(), TokenKind::LParen) {
                        if let ExprKind::Var(soa_name) = expr.kind {
                            self.advance(); // '('
                            self.skip_newlines();
                            let (arena_name, _) = self.expect_ident()?;
                            self.expect(&TokenKind::Comma)?;
                            self.skip_newlines();
                            let count = self.parse_expr()?;
                            self.skip_newlines();
                            let rparen = self.expect(&TokenKind::RParen)?.span;
                            expr = Expr {
                                kind: ExprKind::SoaAlloc {
                                    soa_name,
                                    arena_name,
                                    count: Box::new(count),
                                },
                                span: expr.span.merge(rparen),
                            };
                            continue;
                        }
                    }
                    // Special case: List.new(), Bytes.new(n), StructName.new(args...)
                    if field == "new" && matches!(self.peek_kind(), TokenKind::LParen) {
                        if let ExprKind::Var(ref type_name) = expr.kind {
                            if type_name == "List" {
                                let (args, rparen) = self.parse_call_args()?;
                                if !args.is_empty() {
                                    return Err(ParseError {
                                        message: "'List.new()' takes 0 arguments".to_string(),
                                        span: expr.span.merge(rparen),
                                    });
                                }
                                expr = Expr {
                                    kind: ExprKind::ListNew { elem_ty: None },
                                    span: expr.span.merge(rparen),
                                };
                                continue;
                            }
                            if type_name == "Bytes" {
                                let (args, rparen) = self.parse_call_args()?;
                                let len_expr = if args.is_empty() {
                                    Expr {
                                        kind: ExprKind::IntLit(0),
                                        span: rparen,
                                    }
                                } else if args.len() == 1 {
                                    args.into_iter().next().unwrap()
                                } else {
                                    return Err(ParseError {
                                        message: "'Bytes.new(...)' takes 0 or 1 length argument".to_string(),
                                        span: expr.span.merge(rparen),
                                    });
                                };
                                expr = Expr {
                                    kind: ExprKind::BytesNew {
                                        len: Box::new(len_expr),
                                    },
                                    span: expr.span.merge(rparen),
                                };
                                continue;
                            }
                            let type_name = type_name.clone();
                            let (args, rparen) = self.parse_call_args()?;
                            expr = Expr {
                                kind: ExprKind::Call {
                                    callee: type_name,
                                    args,
                                },
                                span: expr.span.merge(rparen),
                            };
                            continue;
                        }
                    }
                    // Method call: obj.push(val), etc.
                    if matches!(self.peek_kind(), TokenKind::LParen) {
                        let (args, rparen) = self.parse_call_args()?;
                        let span = expr.span.merge(rparen);
                        expr = Expr {
                            kind: ExprKind::MethodCall {
                                object: Box::new(expr),
                                method: field,
                                args,
                            },
                            span,
                        };
                        continue;
                    }
                    // Check for SoA field indexing: p.px[i]
                    if matches!(self.peek_kind(), TokenKind::LBracket) {
                        self.advance();
                        let index = self.parse_expr()?;
                        let rbrack = self.expect(&TokenKind::RBracket)?.span;
                        let span = expr.span.merge(rbrack);
                        expr = Expr {
                            kind: ExprKind::SoaIndex {
                                object: Box::new(expr),
                                field,
                                index: Box::new(index),
                            },
                            span,
                        };
                    } else {
                        let span = expr.span.merge(fspan);
                        expr = Expr {
                            kind: ExprKind::FieldAccess {
                                object: Box::new(expr),
                                field,
                            },
                            span,
                        };
                    }
                }
                TokenKind::LBracket => {
                    self.advance();
                    let index = self.parse_expr()?;
                    let rbrack = self.expect(&TokenKind::RBracket)?.span;
                    let span = expr.span.merge(rbrack);
                    expr = Expr {
                        kind: ExprKind::Index {
                            object: Box::new(expr),
                            index: Box::new(index),
                        },
                        span,
                    };
                }
                TokenKind::LParen => {
                    if let ExprKind::Var(callee) = expr.kind {
                        let (args, rparen) = self.parse_call_args()?;
                        expr = Expr {
                            kind: ExprKind::Call { callee, args },
                            span: expr.span.merge(rparen),
                        };
                    } else {
                        return Err(ParseError {
                            message: "only named functions and constructors can be called"
                                .to_string(),
                            span: self.current().span,
                        });
                    }
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_call_args(&mut self) -> Result<(Vec<Expr>, Span), ParseError> {
        self.expect(&TokenKind::LParen)?;
        self.skip_newlines();
        let mut args = Vec::new();
        while !matches!(self.peek_kind(), TokenKind::RParen | TokenKind::Eof) {
            args.push(self.parse_expr()?);
            self.skip_newlines();
            if matches!(self.peek_kind(), TokenKind::Comma) {
                self.advance();
                self.skip_newlines();
            } else {
                break;
            }
        }
        let rparen = self.expect(&TokenKind::RParen)?.span;
        Ok((args, rparen))
    }

    fn parse_primary(&mut self) -> Result<Expr, ParseError> {
        let tok = self.current();
        match &tok.kind {
            TokenKind::IntLit(v) => {
                let val = *v;
                let span = tok.span;
                self.advance();
                Ok(Expr {
                    kind: ExprKind::IntLit(val),
                    span,
                })
            }
            TokenKind::FloatLit(v) => {
                let val = *v;
                let span = tok.span;
                self.advance();
                Ok(Expr {
                    kind: ExprKind::FloatLit(val),
                    span,
                })
            }
            TokenKind::True => {
                let span = tok.span;
                self.advance();
                Ok(Expr {
                    kind: ExprKind::BoolLit(true),
                    span,
                })
            }
            TokenKind::False => {
                let span = tok.span;
                self.advance();
                Ok(Expr {
                    kind: ExprKind::BoolLit(false),
                    span,
                })
            }
            TokenKind::StrLit(s) => {
                let val = s.clone();
                let span = tok.span;
                self.advance();
                Ok(Expr {
                    kind: ExprKind::StrLit(val),
                    span,
                })
            }
            TokenKind::Nil => {
                let span = tok.span;
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Nil,
                    span,
                })
            }
            TokenKind::Ident(name) => {
                let name = name.clone();
                let span = tok.span;
                self.advance();
                // Support `list[T].new()` constructor syntax
                if (name == "list" || name == "List") && matches!(self.peek_kind(), TokenKind::LBracket) {
                    self.advance(); // '['
                    let elem_ty = self.parse_type()?;
                    self.expect(&TokenKind::RBracket)?;
                    self.expect(&TokenKind::Dot)?;
                    let (m, mspan) = self.expect_ident()?;
                    if m != "new" {
                        return Err(ParseError {
                            message: format!("expected '.new()' after 'list[{}]', found '.{}'", elem_ty, m),
                            span: mspan,
                        });
                    }
                    let (args, rparen) = self.parse_call_args()?;
                    if !args.is_empty() {
                        return Err(ParseError {
                            message: "'list[T].new()' takes 0 arguments".to_string(),
                            span: span.merge(rparen),
                        });
                    }
                    return Ok(Expr {
                        kind: ExprKind::ListNew {
                            elem_ty: Some(elem_ty),
                        },
                        span: span.merge(rparen),
                    });
                }
                // Support optional named struct literal: Vec3 { x: 1.0, y: 2.0, z: 3.0 }
                if matches!(self.peek_kind(), TokenKind::LBrace)
                    && matches!(self.peek_at(1), TokenKind::Ident(_) | TokenKind::RBrace)
                {
                    self.advance(); // '{'
                    self.skip_newlines();
                    let mut fields = Vec::new();
                    while !matches!(self.peek_kind(), TokenKind::RBrace | TokenKind::Eof) {
                        let (fname, _) = self.expect_ident()?;
                        self.expect(&TokenKind::Colon)?;
                        let fval = self.parse_expr()?;
                        fields.push((fname, fval));
                        self.skip_newlines();
                        if matches!(self.peek_kind(), TokenKind::Comma) {
                            self.advance();
                            self.skip_newlines();
                        } else {
                            break;
                        }
                    }
                    let rbrace = self.expect(&TokenKind::RBrace)?.span;
                    return Ok(Expr {
                        kind: ExprKind::StructLit { name, fields },
                        span: span.merge(rbrace),
                    });
                }
                Ok(Expr {
                    kind: ExprKind::Var(name),
                    span,
                })
            }
            TokenKind::LParen => {
                let start = self.advance().span;
                self.skip_newlines();
                let inner = self.parse_expr()?;
                self.skip_newlines();
                let end = self.expect(&TokenKind::RParen)?.span;
                Ok(Expr {
                    kind: inner.kind,
                    span: start.merge(end),
                })
            }
            other => Err(ParseError {
                message: format!("expected expression, found {}", other),
                span: tok.span,
            }),
        }
    }
}
