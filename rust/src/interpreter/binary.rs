use std::collections::HashMap;
use crate::errors::{error, InterpretError};
use crate::flow::{Flow, Value};
use crate::interpreter::core::Interpret;
use crate::nodes::Node;
use crate::operations::{and, divide, equal, greater, greater_equal, is_in, less, less_equal, minus, modulo, multiply, or, plus, range_exclusive};
use crate::tokens::Token;

impl Interpret {
    pub fn evaluate_binary(&mut self, left: &Node, operator: &Token, right: &Node, node: &Node) -> Result<Flow, InterpretError> {
        let left = self.evaluate(left)?.flow_unwrap();
        let right = self.evaluate(right)?.flow_unwrap();
        self.binary(left, operator, right, node)
    }

    pub fn evaluate_assignment(&mut self, variable: &Node, expression: &Node) -> Result<Flow, InterpretError> {
        let evaluated_expression = match self.evaluate(expression)? {
            Flow::Value(value) => value,
            Flow::Break(expression) => {
                if let Some(expression) = expression {
                    self.evaluate(&expression)?.flow_unwrap()
                }
                else {Value::Nothing}
            }
            _=> unreachable!()
        };
        match variable {
            Node::Identifier(_, _, _) => {
                if !self.variables.is_empty() {
                    let length = self.variables.len() - 1;
                    self.variables[length].insert(variable.value(), evaluated_expression.clone());
                    return Ok(Flow::Value(evaluated_expression));
                }
                let mut hashmap = HashMap::new();
                hashmap.insert(variable.value(), evaluated_expression.clone());
                self.variables.push(hashmap);
                Ok(Flow::Value(evaluated_expression))
            }
            Node::AttributeCall(object, attribute, start, end) => {
                let (start_object, end_object) = object.info();
                if let Value::Object(id) =
                    self.resolve_variable(&object.value(), start_object, end_object)?
                {
                    self.objects
                        .get_mut(&id)
                        .unwrap()
                        .insert(attribute.value(), evaluated_expression.clone());
                    return Ok(Flow::Value(evaluated_expression));
                }
                Err(InterpretError::InvalidCall(error(
                    &self.expression,
                    *start,
                    *end,
                    format!("object '{}' does not exist.", object.value()),
                )))
            },
            Node::Index(identifier, index, _, _) => {
                let mut indices = Vec::new();
                indices.push(*index.clone());
                let (original, identifier) = self.recursive_change(identifier, &mut indices, expression.clone())?;
                self.evaluate(&Node::Assignment(Box::new(Node::Identifier(identifier, 0, 0)), Box::new(Node::List(original, 0, 0)), 0, 0))
            },
            _ => unreachable!(),
        }
    }

    pub(crate) fn binary(
        &self,
        left: Value,
        operator: &Token,
        right: Value,
        node: &Node,
    ) -> Result<Flow, InterpretError> {
        let (start, end) = node.info();
        match operator {
            Token::Plus(_, _) => Ok(Flow::Value(plus(left, right, start, end, &self.expression)?)),
            Token::Minus(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::Number(minus(a, b))))
            }
            Token::Multiply(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::Number(multiply(a, b))))
            }
            Token::Divide(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::Number(divide(a, b, start, end, &self.expression)?)))
            },
            Token::Modulo(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::Number(modulo(a, b, start, end, &self.expression)?)))
            }
            Token::Greater(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::Bool(greater(a, b))))
            }
            Token::Less(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::Bool(less(a, b))))
            }
            Token::Equal(_, _) => Ok(Flow::Value(Value::Bool(equal(left, right, start, end, &self.expression)?))),
            Token::GreaterEqual(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::Bool(greater_equal(a, b))))
            }
            Token::LessEqual(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::Bool(less_equal(a, b))))
            }
            Token::NotEqual(_, _) => Ok(Flow::Value(Value::Bool(!equal(left, right, start, end, &self.expression)?))),
            Token::In(_, _) => {
                Ok(Flow::Value(Value::Bool(is_in(left, right, start, end, &self.expression)?)))
            },
            Token::Range(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::List(range_exclusive(a, b))))
            },
            Token::Or(_, _) => {
                let a = left.expect_bool()?;
                let b = right.expect_bool()?;
                Ok(Flow::Value(Value::Bool(or(a, b))))
            },
            Token::And(_, _) => {
                let a = left.expect_bool()?;
                let b = right.expect_bool()?;
                Ok(Flow::Value(Value::Bool(and(a, b))))
            },
            _ => {
                let (value, (start, end)) = (node.value(), node.info());
                Err(InterpretError::InvalidOperator(error(
                    &self.expression,
                    start,
                    end,
                    format!("unknown operator '{value}'."),
                )))
            }
        }
    }
}