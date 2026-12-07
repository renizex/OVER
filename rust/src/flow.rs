use std::collections::HashMap;
use std::hash::Hash;
use crate::errors::InterpretError;
use crate::nodes::Node;

#[derive(Clone, PartialEq, Debug)]
pub enum Flow {
    Value(Value),
    Break,
    Continue,
    Return(Option<Node>),
}

#[derive(Clone, Debug)]
pub enum Value {
    Object(usize),
    Number(f64),
    Bool(bool),
    String(String),
    List(Vec<Flow>),
    Dict(HashMap<Value, Value>),
    Nothing,
}

impl Flow {
    pub fn expect_number(&self) -> Result<f64, InterpretError> {
        match self {
            Flow::Value(Value::Number(value)) => Ok(*value),
            _ => Err(InterpretError::UnexpectedValue(format!(
                "ERROR: expected number, got {}.",
                self.type_name()
            ))),
        }
    }

    pub fn expect_bool(&self) -> Result<bool, InterpretError> {
        match self {
            Flow::Value(Value::Bool(value)) => Ok(*value),
            _ => Err(InterpretError::UnexpectedValue(format!(
                "ERROR: expected bool, got {}.",
                self.type_name()
            ))),
        }
    }

    pub fn expect_string(&self) -> Result<String, InterpretError> {
        match self {
            Flow::Value(Value::String(value)) => Ok(value.clone()),
            _ => Err(InterpretError::UnexpectedValue(format!(
                "ERROR: expected string, got {}.",
                self.type_name()
            ))),
        }
    }

    pub fn option_break(&self) -> bool {
        matches!(self, Flow::Break)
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
            Flow::Break => "break",
            Flow::Continue => "continue",
            Flow::Return(_) => "return",
        }
    }

    pub fn display(&self) -> String {
        match self {
            Flow::Value(value) => value.display(),
            Flow::Break => String::from("break"),
            Flow::Continue => String::from("continue"),
            Flow::Return(_) => String::from("return"),
        }
    }

    pub fn flow_unwrap(&self) -> Option<Value> {
        match self {
            Flow::Value(value) => Some(value.clone()),
            _ => None,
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
                let number = if *number == 0.0 {0.0} else {*number};
                number.to_bits().hash(state)
            },
            Value::Bool(bool) => bool.hash(state),
            Value::Nothing => 0u8.hash(state),
            _=> ()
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

    pub fn display(&self) -> String {
        match self {
            Value::Object(value) => format!("{:?}", value),
            Value::Number(value) => value.to_string(),
            Value::Bool(value) => value.to_string(),
            Value::String(value) => "\"".to_owned() + value + "\"",
            Value::Nothing => String::from("nothing"),
            Value::List(list) => {
                let list: Vec<String> = list
                    .iter()
                    .map(|x| match x {
                        Flow::Value(Value::String(_)) => format!("\"{}\"", x.display()),
                        _ => x.display(),
                    })
                    .collect();
                format!("[{}]", list.join(", "))
            },
            Value::Dict(dict) => {
                let mut vec = Vec::new();
                for (key, value) in dict {
                    vec.push(format!("{}: {}", key.display(), value.display()));
                }
                format!("{{{}}} ", vec.join(", "))
            }
        }
    }
}
