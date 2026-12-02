// SPDX-License-Identifier: GPL-2.0-only
//! Recursive-descent AST and parser for 2D Sketch Equation Curve expressions.

#[derive(Clone, Debug)]
pub(crate) enum ExprNode {
    Number {
        raw: String,
        value: f64,
        unit: Option<ExplicitUnit>,
    },
    Var(String),
    Unary {
        op: char,
        rhs: Box<ExprNode>,
    },
    Binary {
        op: char,
        lhs: Box<ExprNode>,
        rhs: Box<ExprNode>,
    },
    Call {
        name: String,
        arg: Box<ExprNode>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExplicitUnit {
    Mm,
    Cm,
    M,
    In,
    Deg,
    Rad,
    Ul,
}

impl ExplicitUnit {
    pub(super) fn powers(self) -> (i8, i8) {
        match self {
            Self::Mm | Self::Cm | Self::M | Self::In => (1, 0),
            Self::Deg | Self::Rad => (0, 1),
            Self::Ul => (0, 0),
        }
    }

    pub(super) fn suffix(self) -> &'static str {
        match self {
            Self::Mm => "mm",
            Self::Cm => "cm",
            Self::M => "m",
            Self::In => "in",
            Self::Deg => "deg",
            Self::Rad => "rad",
            Self::Ul => "ul",
        }
    }

    /// Scale a literal with this unit into preferred display units (`mm` for length, `deg` for angle).
    pub(super) fn to_preferred(self, value: f64, length_unit_name: &str) -> f64 {
        let mm_val = match self {
            Self::Mm => value,
            Self::Cm => value * 10.0,
            Self::M => value * 1000.0,
            Self::In => value * 25.4,
            Self::Deg => return value,
            Self::Rad => return value.to_degrees(),
            Self::Ul => return value,
        };
        match length_unit_name {
            "cm" => mm_val / 10.0,
            "m" => mm_val / 1000.0,
            "in" => mm_val / 25.4,
            _ => mm_val,
        }
    }
}

pub(crate) fn parse_expr(src: &str) -> Result<ExprNode, String> {
    let mut parser = Parser {
        bytes: src.as_bytes(),
        pos: 0,
    };
    let node = parser.parse_add_sub()?;
    parser.skip_ws();
    if parser.pos < parser.bytes.len() {
        return Err(format!("unexpected token at byte {}", parser.pos));
    }
    Ok(node)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.bytes.get(self.pos).copied()
    }

    fn parse_add_sub(&mut self) -> Result<ExprNode, String> {
        let mut lhs = self.parse_mul_div()?;
        loop {
            match self.peek() {
                Some(b'+') => {
                    self.pos += 1;
                    let rhs = self.parse_mul_div()?;
                    lhs = ExprNode::Binary {
                        op: '+',
                        lhs: Box::new(lhs),
                        rhs: Box::new(rhs),
                    };
                }
                Some(b'-') => {
                    self.pos += 1;
                    let rhs = self.parse_mul_div()?;
                    lhs = ExprNode::Binary {
                        op: '-',
                        lhs: Box::new(lhs),
                        rhs: Box::new(rhs),
                    };
                }
                _ => return Ok(lhs),
            }
        }
    }

    fn parse_mul_div(&mut self) -> Result<ExprNode, String> {
        let mut lhs = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(b'*') => {
                    self.pos += 1;
                    let rhs = self.parse_unary()?;
                    lhs = ExprNode::Binary {
                        op: '*',
                        lhs: Box::new(lhs),
                        rhs: Box::new(rhs),
                    };
                }
                Some(b'/') => {
                    self.pos += 1;
                    let rhs = self.parse_unary()?;
                    lhs = ExprNode::Binary {
                        op: '/',
                        lhs: Box::new(lhs),
                        rhs: Box::new(rhs),
                    };
                }
                _ => return Ok(lhs),
            }
        }
    }

    fn parse_unary(&mut self) -> Result<ExprNode, String> {
        match self.peek() {
            Some(b'+') => {
                self.pos += 1;
                let rhs = self.parse_unary()?;
                Ok(ExprNode::Unary {
                    op: '+',
                    rhs: Box::new(rhs),
                })
            }
            Some(b'-') => {
                self.pos += 1;
                let rhs = self.parse_unary()?;
                Ok(ExprNode::Unary {
                    op: '-',
                    rhs: Box::new(rhs),
                })
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<ExprNode, String> {
        let base = self.parse_primary()?;
        if self.peek() == Some(b'^') {
            self.pos += 1;
            let exp = self.parse_unary()?;
            return Ok(ExprNode::Binary {
                op: '^',
                lhs: Box::new(base),
                rhs: Box::new(exp),
            });
        }
        Ok(base)
    }

    fn parse_primary(&mut self) -> Result<ExprNode, String> {
        match self.peek() {
            Some(b'(') => {
                self.pos += 1;
                let inner = self.parse_add_sub()?;
                if self.peek() != Some(b')') {
                    return Err("missing closing parenthesis".to_owned());
                }
                self.pos += 1;
                Ok(inner)
            }
            Some(b) if b.is_ascii_digit() || b == b'.' => self.parse_number(),
            Some(b) if b.is_ascii_alphabetic() || b == b'_' => self.parse_ident(),
            _ => Err(format!("unexpected token at byte {}", self.pos)),
        }
    }

    fn parse_number(&mut self) -> Result<ExprNode, String> {
        let start = self.pos;
        while self.pos < self.bytes.len()
            && (self.bytes[self.pos].is_ascii_digit() || self.bytes[self.pos] == b'.')
        {
            self.pos += 1;
        }
        if self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b'e' | b'E') {
            let exp_start = self.pos;
            self.pos += 1;
            if self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b'+' | b'-') {
                self.pos += 1;
            }
            let digits_start = self.pos;
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                self.pos += 1;
            }
            if self.pos == digits_start {
                self.pos = exp_start;
            }
        }
        let raw = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "invalid utf-8 number".to_owned())?
            .to_owned();
        let value = raw
            .parse::<f64>()
            .map_err(|_| format!("invalid number {raw:?}"))?;
        let saved = self.pos;
        self.skip_ws();
        let unit = self.try_parse_unit();
        if unit.is_none() {
            self.pos = saved;
        }
        Ok(ExprNode::Number { raw, value, unit })
    }

    fn try_parse_unit(&mut self) -> Option<ExplicitUnit> {
        let start = self.pos;
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_alphabetic() {
            self.pos += 1;
        }
        let word = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
        let parsed = match word.to_ascii_lowercase().as_str() {
            "mm" => Some(ExplicitUnit::Mm),
            "cm" => Some(ExplicitUnit::Cm),
            "m" => Some(ExplicitUnit::M),
            "in" => Some(ExplicitUnit::In),
            "deg" => Some(ExplicitUnit::Deg),
            "rad" => Some(ExplicitUnit::Rad),
            "ul" => Some(ExplicitUnit::Ul),
            _ => None,
        };
        if parsed.is_none() {
            self.pos = start;
        }
        parsed
    }

    fn parse_ident(&mut self) -> Result<ExprNode, String> {
        let start = self.pos;
        while self.pos < self.bytes.len()
            && (self.bytes[self.pos].is_ascii_alphanumeric() || self.bytes[self.pos] == b'_')
        {
            self.pos += 1;
        }
        let name = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "invalid identifier".to_owned())?
            .to_owned();
        if self.peek() == Some(b'(') {
            self.pos += 1;
            let arg = self.parse_add_sub()?;
            if self.peek() != Some(b')') {
                return Err(format!("missing ')' after {name}("));
            }
            self.pos += 1;
            return Ok(ExprNode::Call {
                name: name.to_ascii_lowercase(),
                arg: Box::new(arg),
            });
        }
        Ok(ExprNode::Var(name))
    }
}
