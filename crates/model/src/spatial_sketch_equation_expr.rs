// SPDX-License-Identifier: GPL-2.0-only
//! Recursive-descent scalar expression evaluator for 3D Sketch Equation Curve parameters.

/// Evaluate a scalar parametric expression of `t`.
/// Supports `+`, `-`, `*`, `/`, `^`, unary `+/-`, parentheses, `t`, `pi`, `e`, and trig/math funcs.
pub fn eval_parametric_expr(expr: &str, t: f64) -> Result<f64, String> {
    let trimmed = expr.trim();
    if trimmed.is_empty() {
        return Err("empty expression".to_owned());
    }
    let mut parser = ExprParser::new(trimmed, t);
    let value = parser.parse_add_sub()?;
    parser.skip_ws();
    if parser.pos < parser.bytes.len() {
        return Err(format!(
            "unexpected token at byte {} in {:?}",
            parser.pos, expr
        ));
    }
    if !value.is_finite() {
        return Err(format!("non-finite result evaluating {expr:?} at t={t}"));
    }
    Ok(value)
}

struct ExprParser<'a> {
    bytes: &'a [u8],
    pos: usize,
    t: f64,
}

impl<'a> ExprParser<'a> {
    fn new(src: &'a str, t: f64) -> Self {
        Self {
            bytes: src.as_bytes(),
            pos: 0,
            t,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.bytes.get(self.pos).copied()
    }

    fn parse_add_sub(&mut self) -> Result<f64, String> {
        let mut lhs = self.parse_mul_div()?;
        loop {
            match self.peek() {
                Some(b'+') => {
                    self.pos += 1;
                    lhs += self.parse_mul_div()?;
                }
                Some(b'-') => {
                    self.pos += 1;
                    lhs -= self.parse_mul_div()?;
                }
                _ => return Ok(lhs),
            }
        }
    }

    fn parse_mul_div(&mut self) -> Result<f64, String> {
        let mut lhs = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(b'*') => {
                    self.pos += 1;
                    lhs *= self.parse_unary()?;
                }
                Some(b'/') => {
                    self.pos += 1;
                    let rhs = self.parse_unary()?;
                    if rhs.abs() < 1e-15 {
                        return Err("division by zero".to_owned());
                    }
                    lhs /= rhs;
                }
                _ => return Ok(lhs),
            }
        }
    }

    fn parse_unary(&mut self) -> Result<f64, String> {
        match self.peek() {
            Some(b'+') => {
                self.pos += 1;
                self.parse_unary()
            }
            Some(b'-') => {
                self.pos += 1;
                Ok(-self.parse_unary()?)
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<f64, String> {
        let base = self.parse_primary()?;
        if self.peek() == Some(b'^') {
            self.pos += 1;
            let exp = self.parse_unary()?;
            return Ok(base.powf(exp));
        }
        Ok(base)
    }

    fn parse_primary(&mut self) -> Result<f64, String> {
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

    fn parse_number(&mut self) -> Result<f64, String> {
        let start = self.pos;
        while self.pos < self.bytes.len()
            && (self.bytes[self.pos].is_ascii_digit() || self.bytes[self.pos] == b'.')
        {
            self.pos += 1;
        }
        if self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b'e' | b'E') {
            self.pos += 1;
            if self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b'+' | b'-') {
                self.pos += 1;
            }
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                self.pos += 1;
            }
        }
        let slice = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "invalid utf-8 number".to_owned())?;
        slice
            .parse::<f64>()
            .map_err(|_| format!("invalid number {slice:?}"))
    }

    fn parse_ident(&mut self) -> Result<f64, String> {
        let start = self.pos;
        while self.pos < self.bytes.len()
            && (self.bytes[self.pos].is_ascii_alphanumeric() || self.bytes[self.pos] == b'_')
        {
            self.pos += 1;
        }
        let name = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "invalid identifier".to_owned())?
            .to_ascii_lowercase();
        if self.peek() == Some(b'(') {
            self.pos += 1;
            let arg = self.parse_add_sub()?;
            if self.peek() != Some(b')') {
                return Err(format!("missing ')' after {name}("));
            }
            self.pos += 1;
            return match name.as_str() {
                "sin" => Ok(arg.sin()),
                "cos" => Ok(arg.cos()),
                "tan" => Ok(arg.tan()),
                "asin" => Ok(arg.asin()),
                "acos" => Ok(arg.acos()),
                "atan" => Ok(arg.atan()),
                "sinh" => Ok(arg.sinh()),
                "cosh" => Ok(arg.cosh()),
                "tanh" => Ok(arg.tanh()),
                "sqrt" => Ok(arg.sqrt()),
                "abs" => Ok(arg.abs()),
                "exp" => Ok(arg.exp()),
                "ln" => Ok(arg.ln()),
                "log" => Ok(arg.log10()),
                _ => Err(format!("unknown function {name:?}")),
            };
        }
        match name.as_str() {
            "t" => Ok(self.t),
            "pi" => Ok(std::f64::consts::PI),
            "e" => Ok(std::f64::consts::E),
            _ => Err(format!("unknown variable {name:?}")),
        }
    }
}
