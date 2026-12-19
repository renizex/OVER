use crate::errors::{error, InterpretError};
use crate::nodes::Node;
use std::hash::Hash;

#[derive(Clone, PartialEq, Debug)]
pub enum Flow {
    Value(Value),
    Continue,
    Break(Option<Node>),
    Return(Option<Node>),
}

#[derive(Clone, Debug)]
pub enum Value {
    Object(usize),
    Number(f64),
    Bool(bool),
    String(String),
    List(usize),
    Dict(usize),
    Nothing,
}

impl Flow {
    pub fn option_break(&self) -> bool {
        matches!(self, Flow::Break(_))
    }

    pub fn option_continue(&self) -> bool {
        matches!(self, Flow::Continue)
    }

    pub fn option_return(&self) -> bool {
        matches!(self, Flow::Return(_))
    }

    pub fn type_name(&self) -> &str {
        match self {
            Flow::Value(value) => value.type_name(),
            Flow::Continue => "continue",
            Flow::Break(_) => "break",
            Flow::Return(_) => "return",
        }
    }

    pub fn flow_unwrap(&self) -> Value {
        match self {
            Flow::Value(value) => value.clone(),
            _ => unreachable!(),
        }
    }
}

impl Eq for Value {}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::String(a), Value::String(b)) => a == b,
            (Value::Number(a), Value::Number(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Object(a), Value::Object(b)) => a == b,
            (Value::List(a), Value::List(b)) => a == b,
            (Value::Dict(a), Value::Dict(b)) => a == b,
            (Value::Nothing, Value::Nothing) => true,
            _ => false,
        }
    }
}

impl Hash for Value {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            Value::String(string) => string.hash(state),
            Value::Number(number) => {
                let number = if *number == 0.0 { 0.0 } else { *number };
                number.to_bits().hash(state)
            }
            Value::Bool(bool) => bool.hash(state),
            Value::Nothing => 0u8.hash(state),
            _ => (),
        }
    }
}

impl Value {
    pub fn type_name(&self) -> &str {
        match self {
            Value::Object(_) => "object",
            Value::Number(_) => "number",
            Value::Bool(_) => "bool",
            Value::String(_) => "string",
            Value::Nothing => "nothing",
            Value::List(_) => "list",
            Value::Dict(_) => "dict",
        }
    }

    pub fn expect_number(&self, expression: &str, start: usize, end: usize) -> Result<f64, InterpretError> {
        match self {
            Value::Number(value) => Ok(*value),
            _ => Err(InterpretError::UnexpectedValue(error(expression, start, end, format!("expected number, got {}.", self.type_name()))))
        }
    }

    pub fn expect_bool(&self, expression: &str, start: usize, end: usize) -> Result<bool, InterpretError> {
        match self {
            Value::Bool(value) => Ok(*value),
            _ => Err(InterpretError::UnexpectedValue(error(expression, start, end, format!(
                "expected bool, got {}.",
                self.type_name()
            )))),
        }
    }

    pub fn expect_string(&self, expression: &str, start: usize, end: usize) -> Result<String, InterpretError> {
        match self {
            Value::String(value) => Ok(value.clone()),
            _ => Err(InterpretError::UnexpectedValue(error(expression, start, end, format!(
                "expected string, got {}.",
                self.type_name()
            )))),
        }
    }
}
