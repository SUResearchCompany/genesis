use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub line: usize,
    pub col: usize,
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(line: usize, col: usize, start: usize, end: usize) -> Self {
        Self { line, col, start, end }
    }

    pub fn merge(self, other: Span) -> Span {
        Span {
            line: self.line,
            col: self.col,
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Keywords
    Import,
    Fn,
    Kernel,
    Struct,
    Ref,
    Soa,
    Style,
    Arena,
    Let,
    Var,
    Mut,
    If,
    Then,
    Elsif,
    Else,
    While,
    For,
    Settle,
    Until,
    In,
    Do,
    End,
    Return,
    Break,
    Continue,
    Requires,
    Ensures,
    Invariant,
    Assert,
    And,
    Or,
    Not,
    True,
    False,
    Nil,
    As,

    // Identifiers and Literals
    Ident(String),
    IntLit(i64),
    FloatLit(f64),
    StrLit(String),
    ColorLit(u32),

    // Punctuation
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Colon,
    Dot,
    DotDot,
    Arrow,

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Amp,
    Pipe,
    Caret,
    Shl,
    Shr,
    Assign,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,

    Newline,
    Eof,
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenKind::Import => write!(f, "'import'"),
            TokenKind::Fn => write!(f, "'fn'"),
            TokenKind::Kernel => write!(f, "'kernel'"),
            TokenKind::Struct => write!(f, "'struct'"),
            TokenKind::Ref => write!(f, "'ref'"),
            TokenKind::Soa => write!(f, "'soa'"),
            TokenKind::Style => write!(f, "'style'"),
            TokenKind::Arena => write!(f, "'arena'"),
            TokenKind::Let => write!(f, "'let'"),
            TokenKind::Var => write!(f, "'var'"),
            TokenKind::Mut => write!(f, "'mut'"),
            TokenKind::If => write!(f, "'if'"),
            TokenKind::Then => write!(f, "'then'"),
            TokenKind::Elsif => write!(f, "'elsif'"),
            TokenKind::Else => write!(f, "'else'"),
            TokenKind::While => write!(f, "'while'"),
            TokenKind::For => write!(f, "'for'"),
            TokenKind::Settle => write!(f, "'settle'"),
            TokenKind::Until => write!(f, "'until'"),
            TokenKind::In => write!(f, "'in'"),
            TokenKind::Do => write!(f, "'do'"),
            TokenKind::End => write!(f, "'end'"),
            TokenKind::Return => write!(f, "'return'"),
            TokenKind::Break => write!(f, "'break'"),
            TokenKind::Continue => write!(f, "'continue'"),
            TokenKind::Requires => write!(f, "'requires'"),
            TokenKind::Ensures => write!(f, "'ensures'"),
            TokenKind::Invariant => write!(f, "'invariant'"),
            TokenKind::Assert => write!(f, "'assert'"),
            TokenKind::And => write!(f, "'and'"),
            TokenKind::Or => write!(f, "'or'"),
            TokenKind::Not => write!(f, "'not'"),
            TokenKind::True => write!(f, "'true'"),
            TokenKind::False => write!(f, "'false'"),
            TokenKind::Nil => write!(f, "'nil'"),
            TokenKind::As => write!(f, "'as'"),
            TokenKind::Ident(s) => write!(f, "identifier '{}'", s),
            TokenKind::IntLit(v) => write!(f, "integer '{}'", v),
            TokenKind::FloatLit(v) => write!(f, "float '{}'", v),
            TokenKind::StrLit(s) => write!(f, "string \"{}\"", s),
            TokenKind::ColorLit(c) => write!(f, "color '#{:08X}'", c),
            TokenKind::LParen => write!(f, "'('"),
            TokenKind::RParen => write!(f, "')'"),
            TokenKind::LBracket => write!(f, "'['"),
            TokenKind::RBracket => write!(f, "']'"),
            TokenKind::LBrace => write!(f, "'{{'"),
            TokenKind::RBrace => write!(f, "'}}'"),
            TokenKind::Comma => write!(f, "','"),
            TokenKind::Colon => write!(f, "':'"),
            TokenKind::Dot => write!(f, "'.'"),
            TokenKind::DotDot => write!(f, "'..'"),
            TokenKind::Arrow => write!(f, "'->'"),
            TokenKind::Plus => write!(f, "'+'"),
            TokenKind::Minus => write!(f, "'-'"),
            TokenKind::Star => write!(f, "'*'"),
            TokenKind::Slash => write!(f, "'/'"),
            TokenKind::Percent => write!(f, "'%'"),
            TokenKind::Amp => write!(f, "'&'"),
            TokenKind::Pipe => write!(f, "'|'"),
            TokenKind::Caret => write!(f, "'^'"),
            TokenKind::Shl => write!(f, "'<<'"),
            TokenKind::Shr => write!(f, "'>>'"),
            TokenKind::Assign => write!(f, "'='"),
            TokenKind::Eq => write!(f, "'=='"),
            TokenKind::Ne => write!(f, "'!='"),
            TokenKind::Lt => write!(f, "'<'"),
            TokenKind::Le => write!(f, "'<='"),
            TokenKind::Gt => write!(f, "'>'"),
            TokenKind::Ge => write!(f, "'>='"),
            TokenKind::Newline => write!(f, "newline"),
            TokenKind::Eof => write!(f, "end of file"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct LexError {
    pub message: String,
    pub span: Span,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Lex error at {}:{}: {}",
            self.span.line, self.span.col, self.message
        )
    }
}

pub fn lex(source: &str) -> Result<Vec<Token>, LexError> {
    let mut lexer = Lexer::new(source);
    lexer.tokenize()
}

struct Lexer<'a> {
    bytes: &'a [u8],
    pos: usize,
    line: usize,
    col: usize,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            bytes: source.as_bytes(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn peek_next(&self) -> Option<u8> {
        self.bytes.get(self.pos + 1).copied()
    }

    fn advance(&mut self) -> Option<u8> {
        let ch = self.peek()?;
        self.pos += 1;
        if ch == b'\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    fn tokenize(&mut self) -> Result<Vec<Token>, LexError> {
        let mut tokens = Vec::new();
        while let Some(ch) = self.peek() {
            match ch {
                b' ' | b'\t' | b'\r' => {
                    self.advance();
                }
                b'#' => {
                    // Distinguish CSS hex colors (#RRGGBB / #RRGGBBAA) from `# comment`
                    let after_style_value_ctx = matches!(
                        tokens.last().map(|t: &Token| &t.kind),
                        Some(TokenKind::Colon | TokenKind::IntLit(_) | TokenKind::FloatLit(_))
                    );
                    if self.looks_like_hex_color() || (after_style_value_ctx && self.peek_next().map(|c| c.is_ascii_alphanumeric()).unwrap_or(false)) {
                        tokens.push(self.lex_color()?);
                    } else {
                        while let Some(c) = self.peek() {
                            if c == b'\n' {
                                break;
                            }
                            self.advance();
                        }
                    }
                }
                b'\n' => {
                    let start_line = self.line;
                    let start_col = self.col;
                    let start = self.pos;
                    self.advance();
                    // Collapse consecutive newlines for cleaner parsing
                    if !matches!(tokens.last().map(|t: &Token| &t.kind), Some(TokenKind::Newline)) {
                        tokens.push(Token {
                            kind: TokenKind::Newline,
                            span: Span::new(start_line, start_col, start, self.pos),
                        });
                    }
                }
                b'"' => {
                    tokens.push(self.lex_string()?);
                }
                b'0'..=b'9' => {
                    tokens.push(self.lex_number()?);
                }
                b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                    tokens.push(self.lex_ident_or_keyword());
                }
                _ => {
                    tokens.push(self.lex_punct_or_op()?);
                }
            }
        }
        tokens.push(Token {
            kind: TokenKind::Eof,
            span: Span::new(self.line, self.col, self.pos, self.pos),
        });
        Ok(tokens)
    }

    fn looks_like_hex_color(&self) -> bool {
        let mut len = 0usize;
        while let Some(&b) = self.bytes.get(self.pos + 1 + len) {
            if b.is_ascii_hexdigit() {
                len += 1;
            } else if b.is_ascii_alphanumeric() || b == b'_' {
                return false;
            } else {
                break;
            }
        }
        len == 6 || len == 8
    }

    fn lex_color(&mut self) -> Result<Token, LexError> {
        let start_line = self.line;
        let start_col = self.col;
        let start = self.pos;
        self.advance(); // '#'
        let mut raw = String::new();
        while let Some(ch) = self.peek() {
            if ch.is_ascii_alphanumeric() || ch == b'_' {
                raw.push(ch as char);
                self.advance();
            } else {
                break;
            }
        }
        let span = Span::new(start_line, start_col, start, self.pos);
        if (raw.len() != 6 && raw.len() != 8) || !raw.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(LexError {
                message: format!(
                    "invalid hex color literal '#{}' (expected #RRGGBB or #RRGGBBAA)",
                    raw
                ),
                span,
            });
        }
        let val = u32::from_str_radix(&raw, 16).map_err(|_| LexError {
            message: format!("invalid hex color literal '#{}'", raw),
            span,
        })?;
        // Pack as 0xAARRGGBB
        let argb = if raw.len() == 6 {
            0xFF00_0000u32 | val
        } else {
            let rrggbb = val >> 8;
            let aa = val & 0xFF;
            (aa << 24) | rrggbb
        };
        Ok(Token {
            kind: TokenKind::ColorLit(argb),
            span,
        })
    }

    fn lex_string(&mut self) -> Result<Token, LexError> {
        let start_line = self.line;
        let start_col = self.col;
        let start = self.pos;
        self.advance(); // opening '"'
        let mut out = String::new();
        while let Some(ch) = self.peek() {
            if ch == b'"' {
                self.advance();
                return Ok(Token {
                    kind: TokenKind::StrLit(out),
                    span: Span::new(start_line, start_col, start, self.pos),
                });
            }
            if ch == b'\n' {
                return Err(LexError {
                    message: "unterminated string literal".to_string(),
                    span: Span::new(start_line, start_col, start, self.pos),
                });
            }
            if ch == b'\\' {
                self.advance();
                match self.advance() {
                    Some(b'n') => out.push('\n'),
                    Some(b't') => out.push('\t'),
                    Some(b'r') => out.push('\r'),
                    Some(b'\\') => out.push('\\'),
                    Some(b'"') => out.push('"'),
                    Some(b'0') => out.push('\0'),
                    Some(other) => {
                        return Err(LexError {
                            message: format!("unknown escape sequence '\\{}'", other as char),
                            span: Span::new(self.line, self.col, start, self.pos),
                        });
                    }
                    None => {
                        return Err(LexError {
                            message: "unterminated escape sequence in string".to_string(),
                            span: Span::new(start_line, start_col, start, self.pos),
                        });
                    }
                }
            } else {
                // Support UTF-8 strings cleanly by reading from source slice
                let ch_start = self.pos;
                self.advance();
                let mut byte_buf = vec![ch];
                // If multi-byte UTF-8 lead byte, collect continuation bytes
                while let Some(next_b) = self.peek() {
                    if (next_b & 0b1100_0000) == 0b1000_0000 {
                        self.advance();
                        byte_buf.push(next_b);
                    } else {
                        break;
                    }
                }
                match std::str::from_utf8(&byte_buf) {
                    Ok(s) => out.push_str(s),
                    Err(_) => {
                        return Err(LexError {
                            message: "invalid UTF-8 in string literal".to_string(),
                            span: Span::new(start_line, start_col, ch_start, self.pos),
                        });
                    }
                }
            }
        }
        Err(LexError {
            message: "unterminated string literal".to_string(),
            span: Span::new(start_line, start_col, start, self.pos),
        })
    }

    fn lex_number(&mut self) -> Result<Token, LexError> {
        let start_line = self.line;
        let start_col = self.col;
        let start = self.pos;

        // Hexadecimal integer literal: 0x0F, 0xFF_FF
        if self.peek() == Some(b'0') && matches!(self.peek_next(), Some(b'x') | Some(b'X')) {
            self.advance();
            self.advance();
            let mut hex = String::new();
            while let Some(ch) = self.peek() {
                if ch.is_ascii_hexdigit() {
                    hex.push(ch as char);
                    self.advance();
                } else if ch == b'_' {
                    self.advance();
                } else {
                    break;
                }
            }
            let span = Span::new(start_line, start_col, start, self.pos);
            if hex.is_empty() {
                return Err(LexError {
                    message: "expected hexadecimal digits after '0x'".to_string(),
                    span,
                });
            }
            let val = i64::from_str_radix(&hex, 16).map_err(|_| LexError {
                message: format!("invalid hexadecimal literal '0x{}'", hex),
                span,
            })?;
            return Ok(Token {
                kind: TokenKind::IntLit(val),
                span,
            });
        }

        let mut raw = String::new();
        let mut is_float = false;

        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                raw.push(ch as char);
                self.advance();
            } else if ch == b'_' {
                self.advance();
            } else {
                break;
            }
        }

        // Fractional part: only consume '.' if NOT '..' and followed by digit
        if self.peek() == Some(b'.') && self.peek_next() != Some(b'.') {
            if let Some(next_ch) = self.peek_next() {
                if next_ch.is_ascii_digit() {
                    is_float = true;
                    raw.push('.');
                    self.advance();
                    while let Some(ch) = self.peek() {
                        if ch.is_ascii_digit() {
                            raw.push(ch as char);
                            self.advance();
                        } else if ch == b'_' {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }
            }
        }

        // Optional scientific notation exponent (e.g. 1e-5, 2.5e+3)
        if matches!(self.peek(), Some(b'e') | Some(b'E')) {
            is_float = true;
            raw.push('e');
            self.advance();
            if matches!(self.peek(), Some(b'+') | Some(b'-')) {
                raw.push(self.advance().unwrap() as char);
            }
            let mut has_exp_digits = false;
            while let Some(ch) = self.peek() {
                if ch.is_ascii_digit() {
                    has_exp_digits = true;
                    raw.push(ch as char);
                    self.advance();
                } else if ch == b'_' {
                    self.advance();
                } else {
                    break;
                }
            }
            if !has_exp_digits {
                return Err(LexError {
                    message: format!("invalid exponent in float literal '{}'", raw),
                    span: Span::new(start_line, start_col, start, self.pos),
                });
            }
        }

        let span = Span::new(start_line, start_col, start, self.pos);
        if is_float {
            let val: f64 = raw.parse().map_err(|_| LexError {
                message: format!("invalid float literal '{}'", raw),
                span,
            })?;
            Ok(Token {
                kind: TokenKind::FloatLit(val),
                span,
            })
        } else {
            let val: i64 = raw.parse().map_err(|_| LexError {
                message: format!("invalid integer literal '{}'", raw),
                span,
            })?;
            Ok(Token {
                kind: TokenKind::IntLit(val),
                span,
            })
        }
    }

    fn lex_ident_or_keyword(&mut self) -> Token {
        let start_line = self.line;
        let start_col = self.col;
        let start = self.pos;
        while let Some(ch) = self.peek() {
            if ch.is_ascii_alphanumeric() || ch == b'_' {
                self.advance();
            } else {
                break;
            }
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos]).unwrap();
        let kind = match text {
            "import" => TokenKind::Import,
            "fn" => TokenKind::Fn,
            "kernel" => TokenKind::Kernel,
            "struct" => TokenKind::Struct,
            "ref" => TokenKind::Ref,
            "soa" => TokenKind::Soa,
            "style" => TokenKind::Style,
            "arena" => TokenKind::Arena,
            "let" => TokenKind::Let,
            "var" => TokenKind::Var,
            "mut" => TokenKind::Mut,
            "if" => TokenKind::If,
            "then" => TokenKind::Then,
            "elsif" => TokenKind::Elsif,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "for" => TokenKind::For,
            "settle" => TokenKind::Settle,
            "until" => TokenKind::Until,
            "in" => TokenKind::In,
            "do" => TokenKind::Do,
            "end" => TokenKind::End,
            "return" => TokenKind::Return,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            "requires" => TokenKind::Requires,
            "ensures" => TokenKind::Ensures,
            "invariant" => TokenKind::Invariant,
            "assert" => TokenKind::Assert,
            "and" => TokenKind::And,
            "or" => TokenKind::Or,
            "not" => TokenKind::Not,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "nil" => TokenKind::Nil,
            "as" => TokenKind::As,
            _ => TokenKind::Ident(text.to_string()),
        };
        Token {
            kind,
            span: Span::new(start_line, start_col, start, self.pos),
        }
    }

    fn lex_punct_or_op(&mut self) -> Result<Token, LexError> {
        let start_line = self.line;
        let start_col = self.col;
        let start = self.pos;
        let ch = self.advance().unwrap();
        let kind = match ch {
            b'(' => TokenKind::LParen,
            b')' => TokenKind::RParen,
            b'[' => TokenKind::LBracket,
            b']' => TokenKind::RBracket,
            b'{' => TokenKind::LBrace,
            b'}' => TokenKind::RBrace,
            b',' => TokenKind::Comma,
            b':' => TokenKind::Colon,
            b'+' => TokenKind::Plus,
            b'*' => TokenKind::Star,
            b'/' => TokenKind::Slash,
            b'%' => TokenKind::Percent,
            b'&' => TokenKind::Amp,
            b'|' => TokenKind::Pipe,
            b'^' => TokenKind::Caret,
            b'-' => {
                if self.peek() == Some(b'>') {
                    self.advance();
                    TokenKind::Arrow
                } else {
                    TokenKind::Minus
                }
            }
            b'.' => {
                if self.peek() == Some(b'.') {
                    self.advance();
                    TokenKind::DotDot
                } else {
                    TokenKind::Dot
                }
            }
            b'=' => {
                if self.peek() == Some(b'=') {
                    self.advance();
                    TokenKind::Eq
                } else {
                    TokenKind::Assign
                }
            }
            b'!' => {
                if self.peek() == Some(b'=') {
                    self.advance();
                    TokenKind::Ne
                } else {
                    return Err(LexError {
                        message: "unexpected '!' (use 'not' for boolean negation or '!=' for inequality)".to_string(),
                        span: Span::new(start_line, start_col, start, self.pos),
                    });
                }
            }
            b'<' => {
                if self.peek() == Some(b'=') {
                    self.advance();
                    TokenKind::Le
                } else if self.peek() == Some(b'<') {
                    self.advance();
                    TokenKind::Shl
                } else {
                    TokenKind::Lt
                }
            }
            b'>' => {
                if self.peek() == Some(b'=') {
                    self.advance();
                    TokenKind::Ge
                } else if self.peek() == Some(b'>') {
                    self.advance();
                    TokenKind::Shr
                } else {
                    TokenKind::Gt
                }
            }
            other => {
                return Err(LexError {
                    message: format!("unexpected character '{}'", other as char),
                    span: Span::new(start_line, start_col, start, self.pos),
                });
            }
        };
        Ok(Token {
            kind,
            span: Span::new(start_line, start_col, start, self.pos),
        })
    }
}
