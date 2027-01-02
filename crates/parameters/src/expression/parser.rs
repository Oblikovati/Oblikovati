// SPDX-License-Identifier: GPL-2.0-only

use super::{
    Expression, ExpressionError, ReferenceSpan,
    node::{BinaryOperator, Node},
    token::{Token, TokenKind, tokenize},
};
use oblikovati_foundation::{Dimension, Quantity, UnitsOfMeasure};
use std::collections::BTreeMap;

// Limit recursive syntax, not a left-associative formula's length. Evaluation
// and destruction use flat storage regardless of the number of operations.
const MAX_NESTING: usize = 128;
type ParsedSource = (Expression, Vec<Option<(usize, usize)>>);

struct Parser<'a> {
    fold_constants: bool,
    literal_spans: Vec<Option<(usize, usize)>>,
    tokens: Vec<Token<'a>>,
    position: usize,
    nodes: Vec<Node>,
    references: Vec<String>,
    spans: Vec<ReferenceSpan>,
    reference_indices: BTreeMap<String, usize>,
    units: &'a UnitsOfMeasure,
}

pub(super) fn compile(source: &str, units: &UnitsOfMeasure) -> Result<Expression, ExpressionError> {
    Ok(compile_with_spans(source, units, true)?.0)
}

pub(super) fn compile_unfolded(
    source: &str,
    units: &UnitsOfMeasure,
) -> Result<ParsedSource, ExpressionError> {
    compile_with_spans(source, units, false)
}

fn compile_with_spans(
    source: &str,
    units: &UnitsOfMeasure,
    fold_constants: bool,
) -> Result<ParsedSource, ExpressionError> {
    let mut parser = Parser::new(tokenize(source)?, units, fold_constants);
    let root = parser.binary(0, 0)?;
    if parser.peek().kind != TokenKind::End {
        return Err(parser.peek().expected("the end of the expression"));
    }
    Ok(parser.finish(source, root))
}

impl<'a> Parser<'a> {
    fn new(tokens: Vec<Token<'a>>, units: &'a UnitsOfMeasure, fold_constants: bool) -> Self {
        Self {
            fold_constants,
            literal_spans: Vec::new(),
            tokens,
            position: 0,
            nodes: Vec::new(),
            references: Vec::new(),
            spans: Vec::new(),
            reference_indices: BTreeMap::new(),
            units,
        }
    }

    fn finish(self, source: &str, root: usize) -> ParsedSource {
        (
            Expression {
                source: source.into(),
                nodes: self.nodes,
                references: self.references,
                spans: self.spans,
                root,
            },
            self.literal_spans,
        )
    }
}

impl Parser<'_> {
    fn peek(&self) -> Token<'_> {
        self.tokens[self.position]
    }

    fn advance(&mut self) -> Token<'_> {
        let token = self.tokens[self.position];
        if token.kind != TokenKind::End {
            self.position += 1;
        }
        token
    }

    fn append(&mut self, node: Node) -> usize {
        let index = self.nodes.len();
        let node = if self.fold_constants {
            node.fold(&self.nodes)
        } else {
            node
        };
        self.nodes.push(node);
        self.literal_spans.push(None);
        index
    }

    fn binary(&mut self, precedence: u8, nesting: usize) -> Result<usize, ExpressionError> {
        if precedence == 2 {
            return self.factor(nesting);
        }
        let mut left = self.binary(precedence + 1, nesting)?;
        while let Some(operator) = operator(self.peek().kind, precedence) {
            self.advance();
            let right = self.binary(precedence + 1, nesting)?;
            left = self.append(Node::Binary(operator, left, right));
        }
        Ok(left)
    }

    fn factor(&mut self, nesting: usize) -> Result<usize, ExpressionError> {
        if nesting > MAX_NESTING {
            return Err(self
                .peek()
                .expected("at most 128 nested groups, calls, or unary operators"));
        }
        match self.peek().kind {
            TokenKind::Minus => {
                self.advance();
                let child = self.factor(nesting + 1)?;
                Ok(self.append(Node::Negate(child)))
            }
            TokenKind::Number => self.number(),
            TokenKind::Name => self.identifier(nesting),
            TokenKind::Open => self.parenthesized(nesting),
            _ => Err(self
                .peek()
                .expected("a number, reference, function call, or parenthesized expression")),
        }
    }

    fn number(&mut self) -> Result<usize, ExpressionError> {
        let token = self.tokens[self.position];
        self.advance();
        let quantity = match self.named_literal(token.text) {
            Some(quantity) => quantity,
            None => self
                .units
                .parse(token.text, Dimension::Unitless)
                .map_err(|_| token.expected("a finite decimal literal"))?,
        };
        let last = self.tokens[self.position - 1];
        let end = last.position + last.text.len();
        let index = self.append(Node::Literal(quantity));
        self.literal_spans[index] = Some((token.position, end));
        Ok(index)
    }

    fn named_literal(&mut self, number: &str) -> Option<Quantity> {
        let unit = self.tokens[self.position];
        if unit.kind != TokenKind::Name {
            return None;
        }
        let (suffix, consumed) = self.unit_suffix(unit);
        let quantity = self
            .units
            .parse(&format!("{number} {suffix}"), Dimension::Unitless)
            .ok()?;
        self.position += consumed;
        Some(quantity)
    }

    fn unit_suffix(&self, unit: Token<'_>) -> (String, usize) {
        let following = self.tokens.get(self.position + 1..self.position + 3);
        if let Some([caret, exponent]) = following
            && caret.kind == TokenKind::Caret
            && exponent.kind == TokenKind::Number
            && caret.position == unit.position + unit.text.len()
            && exponent.position == caret.position + 1
        {
            return (format!("{}^{}", unit.text, exponent.text), 3);
        }
        (unit.text.into(), 1)
    }

    fn identifier(&mut self, nesting: usize) -> Result<usize, ExpressionError> {
        let start = self.peek().position;
        let name = self.advance().text.to_owned();
        let end = start + name.len();
        if self.peek().kind == TokenKind::Open {
            let arguments = self.arguments(nesting + 1)?;
            return Ok(self.append(Node::Call(name, arguments)));
        }
        let reference = self.reference_index(name);
        self.spans.push(ReferenceSpan {
            start,
            end,
            reference,
        });
        Ok(self.append(Node::Reference(reference)))
    }

    fn reference_index(&mut self, name: String) -> usize {
        if let Some(index) = self.reference_indices.get(&name) {
            return *index;
        }
        let index = self.references.len();
        self.reference_indices.insert(name.clone(), index);
        self.references.push(name);
        index
    }

    fn parenthesized(&mut self, nesting: usize) -> Result<usize, ExpressionError> {
        self.advance();
        let inner = self.binary(0, nesting + 1)?;
        self.close()?;
        Ok(inner)
    }

    fn arguments(&mut self, nesting: usize) -> Result<Vec<usize>, ExpressionError> {
        self.advance();
        let mut arguments = Vec::new();
        if self.peek().kind != TokenKind::Close {
            arguments = self.argument_list(nesting)?;
        }
        self.close()?;
        Ok(arguments)
    }

    fn argument_list(&mut self, nesting: usize) -> Result<Vec<usize>, ExpressionError> {
        let mut arguments = vec![self.binary(0, nesting)?];
        while self.peek().kind == TokenKind::Comma {
            self.advance();
            arguments.push(self.binary(0, nesting)?);
        }
        Ok(arguments)
    }

    fn close(&mut self) -> Result<(), ExpressionError> {
        if self.peek().kind != TokenKind::Close {
            return Err(self.peek().expected("')'"));
        }
        self.advance();
        Ok(())
    }
}

fn operator(kind: TokenKind, precedence: u8) -> Option<BinaryOperator> {
    match (kind, precedence) {
        (TokenKind::Plus, 0) => Some(BinaryOperator::Add),
        (TokenKind::Minus, 0) => Some(BinaryOperator::Subtract),
        (TokenKind::Star, 1) => Some(BinaryOperator::Multiply),
        (TokenKind::Slash, 1) => Some(BinaryOperator::Divide),
        _ => None,
    }
}
