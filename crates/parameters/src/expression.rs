// SPDX-License-Identifier: GPL-2.0-only
//! Recursive-descent parametric expression parser and evaluator with units and dependencies.

use oblikovati_foundation::{Dimension, DomainError, Quantity, UnitRegistry};
use std::collections::{BTreeMap, BTreeSet};

/// Evaluated expression result together with referenced parameter names.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EvaluatedExpression {
    pub(crate) quantity: Quantity,
    pub(crate) references: BTreeSet<String>,
}

/// Evaluate a unit-bearing expression against existing named quantities.
pub(crate) fn evaluate_expression(
    expr: &str,
    default_dim: Dimension,
    units: &UnitRegistry,
    env: &BTreeMap<String, Quantity>,
) -> Result<EvaluatedExpression, DomainError> {
    let tokens = lex(expr)?;
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        units,
        env,
        references: BTreeSet::new(),
    };
    let mut quantity = parser.parse_add_sub()?;
    if parser.pos < parser.tokens.len() {
        return Err(DomainError::InvalidQuantity {
            operation: "parse",
            detail: format!("unexpected trailing token in {expr:?}"),
        });
    }
    if quantity.dimension == Dimension::Unitless && default_dim != Dimension::Unitless {
        let pref = units.preferred_unit(default_dim);
        quantity = units.to_working(quantity.value, pref)?;
    }
    Ok(EvaluatedExpression {
        quantity,
        references: parser.references,
    })
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Comma,
}

fn lex(input: &str) -> Result<Vec<Token>, DomainError> {
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < bytes.len() {
        let ch = bytes[i] as char;
        if ch.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if ch.is_ascii_digit() || (ch == '.' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit)) {
            let start = i;
            while i < bytes.len() && ((bytes[i] as char).is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            let num = input[start..i]
                .parse::<f64>()
                .map_err(|_| DomainError::InvalidQuantity {
                    operation: "lex",
                    detail: format!("invalid number {:?}", &input[start..i]),
                })?;
            out.push(Token::Number(num));
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < bytes.len()
                && ((bytes[i] as char).is_ascii_alphanumeric() || bytes[i] == b'_')
            {
                i += 1;
            }
            let ident = &input[start..i];
            if matches!(ident, "mm" | "cm" | "m" | "in")
                && bytes.get(i) == Some(&b'^')
                && bytes.get(i + 1).is_some_and(|b| matches!(b, b'2' | b'3'))
            {
                i += 2;
            }
            out.push(Token::Ident(input[start..i].to_owned()));
            continue;
        }
        let tok = match ch {
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Star,
            '/' => Token::Slash,
            '^' => Token::Caret,
            '(' => Token::LParen,
            ')' => Token::RParen,
            ',' => Token::Comma,
            _ => {
                return Err(DomainError::InvalidQuantity {
                    operation: "lex",
                    detail: format!("unexpected character {ch:?} in expression {input:?}"),
                });
            }
        };
        out.push(tok);
        i += 1;
    }
    if out.is_empty() {
        return Err(DomainError::InvalidQuantity {
            operation: "parse",
            detail: "empty expression: expected a number, unit, or formula".into(),
        });
    }
    Ok(out)
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    units: &'a UnitRegistry,
    env: &'a BTreeMap<String, Quantity>,
    references: BTreeSet<String>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<&Token> {
        let tok = self.tokens.get(self.pos)?;
        self.pos += 1;
        Some(tok)
    }

    fn parse_add_sub(&mut self) -> Result<Quantity, DomainError> {
        let mut lhs = self.parse_mul_div()?;
        loop {
            match self.peek() {
                Some(Token::Plus) => {
                    self.next();
                    let rhs = self.parse_mul_div()?;
                    lhs = lhs.checked_add(rhs)?;
                }
                Some(Token::Minus) => {
                    self.next();
                    let rhs = self.parse_mul_div()?;
                    lhs = lhs.checked_sub(rhs)?;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_mul_div(&mut self) -> Result<Quantity, DomainError> {
        let mut lhs = self.parse_pow()?;
        loop {
            match self.peek() {
                Some(Token::Star) => {
                    self.next();
                    let rhs = self.parse_pow()?;
                    lhs = lhs.checked_mul(rhs)?;
                }
                Some(Token::Slash) => {
                    self.next();
                    let rhs = self.parse_pow()?;
                    lhs = lhs.checked_div(rhs)?;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_pow(&mut self) -> Result<Quantity, DomainError> {
        let base = self.parse_unary()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.next();
            let exp = self.parse_unary()?;
            if exp.dimension != Dimension::Unitless {
                return Err(DomainError::InvalidQuantity {
                    operation: "^",
                    detail: "exponent must be unitless".into(),
                });
            }
            let dim = if (exp.value - 2.0).abs() < 1e-9 && base.dimension == Dimension::Length {
                Dimension::Area
            } else if (exp.value - 3.0).abs() < 1e-9 && base.dimension == Dimension::Length {
                Dimension::Volume
            } else {
                base.dimension
            };
            return Ok(Quantity::new(base.value.powf(exp.value), dim));
        }
        Ok(base)
    }

    fn parse_unary(&mut self) -> Result<Quantity, DomainError> {
        if matches!(self.peek(), Some(Token::Minus)) {
            self.next();
            return Ok(self.parse_unary()?.negated());
        }
        if matches!(self.peek(), Some(Token::Plus)) {
            self.next();
            return self.parse_unary();
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Quantity, DomainError> {
        match self.next().cloned() {
            Some(Token::Number(value)) => {
                if let Some(Token::Ident(unit)) = self.peek().cloned()
                    && self.units.to_working(value, &unit).is_ok()
                {
                    self.next();
                    return self.units.to_working(value, &unit);
                }
                Ok(Quantity::new(value, Dimension::Unitless))
            }
            Some(Token::Ident(name)) => self.parse_ident(name),
            Some(Token::LParen) => {
                let inner = self.parse_add_sub()?;
                if !matches!(self.next(), Some(Token::RParen)) {
                    return Err(DomainError::InvalidQuantity {
                        operation: "()",
                        detail: "expected closing ')'".into(),
                    });
                }
                Ok(inner)
            }
            other => Err(DomainError::InvalidQuantity {
                operation: "parse",
                detail: format!("unexpected token {other:?}: expected number, identifier, or '('"),
            }),
        }
    }

    fn parse_ident(&mut self, name: String) -> Result<Quantity, DomainError> {
        if matches!(self.peek(), Some(Token::LParen)) {
            return self.parse_function(&name);
        }
        if name.eq_ignore_ascii_case("pi") {
            return Ok(Quantity::new(std::f64::consts::PI, Dimension::Unitless));
        }
        self.references.insert(name.clone());
        self.env.get(&name).copied().ok_or(DomainError::NotFound {
            kind: "Parameter",
            key: name,
        })
    }

    fn parse_function(&mut self, name: &str) -> Result<Quantity, DomainError> {
        self.next(); // consume '('
        let mut args = Vec::new();
        if !matches!(self.peek(), Some(Token::RParen)) {
            loop {
                args.push(self.parse_add_sub()?);
                if matches!(self.peek(), Some(Token::Comma)) {
                    self.next();
                    continue;
                }
                break;
            }
        }
        if !matches!(self.next(), Some(Token::RParen)) {
            return Err(DomainError::InvalidQuantity {
                operation: "call",
                detail: format!("missing ')' in call to {name}"),
            });
        }
        eval_builtin(name, &args)
    }
}

fn eval_builtin(name: &str, args: &[Quantity]) -> Result<Quantity, DomainError> {
    let lower = name.to_ascii_lowercase();
    match (lower.as_str(), args) {
        ("abs", [a]) => Ok(Quantity::new(a.value.abs(), a.dimension)),
        ("sqrt", [a]) if a.value >= 0.0 => {
            let dim = if a.dimension == Dimension::Area {
                Dimension::Length
            } else {
                Dimension::Unitless
            };
            Ok(Quantity::new(a.value.sqrt(), dim))
        }
        ("sin", [a]) => Ok(Quantity::new(a.value.sin(), Dimension::Unitless)),
        ("cos", [a]) => Ok(Quantity::new(a.value.cos(), Dimension::Unitless)),
        ("tan", [a]) => Ok(Quantity::new(a.value.tan(), Dimension::Unitless)),
        ("min", [a, b]) if a.dimension == b.dimension => {
            Ok(Quantity::new(a.value.min(b.value), a.dimension))
        }
        ("max", [a, b]) if a.dimension == b.dimension => {
            Ok(Quantity::new(a.value.max(b.value), a.dimension))
        }
        _ => Err(DomainError::InvalidQuantity {
            operation: "call",
            detail: format!(
                "unsupported function {name} with {} argument(s)",
                args.len()
            ),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expression_evaluator_covers_unary_builtins_and_error_paths() {
        let units = UnitRegistry::default();
        let env = BTreeMap::new();
        let val = evaluate_expression(
            "abs(-5 mm) + (+2 mm) - 1 mm",
            Dimension::Length,
            &units,
            &env,
        )
        .unwrap()
        .quantity;
        assert!((val.value - 0.6).abs() < 1e-9);
        let trig = evaluate_expression("sin(0) + tan(0) + pi", Dimension::Unitless, &units, &env)
            .unwrap()
            .quantity;
        assert!((trig.value - std::f64::consts::PI).abs() < 1e-9);
        let area = evaluate_expression("10 mm^2", Dimension::Area, &units, &env)
            .unwrap()
            .quantity;
        assert_eq!(area.dimension, Dimension::Area);
        let vol = evaluate_expression("(2 cm)^3", Dimension::Volume, &units, &env)
            .unwrap()
            .quantity;
        assert_eq!(vol.dimension, Dimension::Volume);
        assert!(evaluate_expression("", Dimension::Length, &units, &env).is_err());
        assert!(evaluate_expression("10 @ 2", Dimension::Length, &units, &env).is_err());
        assert!(evaluate_expression("(1 + 2", Dimension::Unitless, &units, &env).is_err());
        assert!(evaluate_expression("1 2", Dimension::Unitless, &units, &env).is_err());
        assert!(evaluate_expression("2^(1 mm)", Dimension::Unitless, &units, &env).is_err());
        assert!(evaluate_expression("unknown_fn(1)", Dimension::Unitless, &units, &env).is_err());
        assert!(evaluate_expression("sin(1, 2", Dimension::Unitless, &units, &env).is_err());
    }
}
