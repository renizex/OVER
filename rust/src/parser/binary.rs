use crate::errors::{ParseError, error};
use crate::nodes::Node;
use crate::parser::core::Parser;
use crate::tokens::Token;
use crate::tokens::Token::{Divide, MultiplyAssign, Plus, PlusAssign};

impl Parser {
    pub(crate) fn parse_assignment(&mut self) -> Result<Node, ParseError> {
        let mut left = self.parse_and_or()?;
        if let Some(operator) = self.optional(&["=", "+=", "-=", "*=", "/="]) {
            let (start, end) = left.info();
            self.advance();
            let right = self.parse_statement()?;
            let variable = match left {
                Node::AttributeCall(..) | Node::Identifier(..) | Node::Index(..) => left,
                Node::Nothing(..) => {
                    return Err(ParseError::UnexpectedToken(error(
                        &self.expression,
                        start,
                        end,
                        format!(
                            "{} is builtin value in OVER. try another name.",
                            left.value()
                        ),
                    )));
                }
                _ => {
                    let value = left.value();
                    Err(ParseError::UnexpectedToken(error(
                        &self.expression,
                        start,
                        end,
                        format!("expected identifier, got '{value}'."),
                    )))
                }?,
            };
            let (_, end) = right.info();
            match operator {
                PlusAssign(op_start, op_end) => {
                    left = Node::Assignment(
                        Box::new(variable.clone()),
                        Box::new(Node::Binary(
                            Box::new(variable),
                            Plus(op_start, op_end),
                            Box::new(right),
                        )),
                        start,
                        end,
                    )
                }
                Token::MinusAssign(op_start, op_end) => {
                    left = Node::Assignment(
                        Box::new(variable.clone()),
                        Box::new(Node::Binary(
                            Box::new(variable),
                            Token::Minus(op_start, op_end),
                            Box::new(right),
                        )),
                        start,
                        end,
                    )
                }
                MultiplyAssign(op_start, op_end) => {
                    left = Node::Assignment(
                        Box::new(variable.clone()),
                        Box::new(Node::Binary(
                            Box::new(variable),
                            Token::Multiply(op_start, op_end),
                            Box::new(right),
                        )),
                        start,
                        end,
                    )
                }
                Token::DivideAssign(op_start, op_end) => {
                    left = Node::Assignment(
                        Box::new(variable.clone()),
                        Box::new(Node::Binary(
                            Box::new(variable),
                            Divide(op_start, op_end),
                            Box::new(right),
                        )),
                        start,
                        end,
                    )
                }
                Token::Assign(_, _) => {
                    left = Node::Assignment(Box::new(variable), Box::new(right), start, end)
                }
                _ => unreachable!(),
            }
        }
        Ok(left)
    }

    fn parse_and_or(&mut self) -> Result<Node, ParseError> {
        let mut left = self.parse_comparison()?;
        while let Some(operator) = self.optional(&["&&", "||"]) {
            self.advance();
            let right = self.parse_comparison()?;
            left = Node::Binary(Box::new(left), operator, Box::new(right));
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Node, ParseError> {
        let mut left = self.parse_range()?;
        while let Some(operator) = self.optional(&[">", "<", "==", ">=", "<=", "!=", "in"]) {
            self.advance();
            let right = self.parse_range()?;
            left = Node::Binary(Box::new(left), operator, Box::new(right));
        }
        Ok(left)
    }

    fn parse_range(&mut self) -> Result<Node, ParseError> {
        let mut left = self.parse_expression()?;
        if let Some(operator) = self.optional(&[".."]) {
            self.advance();
            let right = self.parse_expression()?;
            left = Node::Binary(Box::new(left), operator, Box::new(right));
        }
        Ok(left)
    }

    pub(crate) fn parse_expression(&mut self) -> Result<Node, ParseError> {
        let mut left: Node = self.parse_term()?;
        while let Some(operator) = self.optional(&["+", "-"]) {
            self.advance();
            let right: Node = self.parse_term()?;
            left = Node::Binary(Box::new(left), operator, Box::new(right));
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Node, ParseError> {
        let mut left: Node = self.parse_unary()?;
        while let Some(operator) = self.optional(&["*", "/", "%"]) {
            self.advance();
            let right: Node = self.parse_unary()?;
            left = Node::Binary(Box::new(left), operator, Box::new(right));
        }
        Ok(left)
    }
}
