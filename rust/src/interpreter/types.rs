use std::collections::HashMap;
use crate::errors::{error, InterpretError};
use crate::flow::{Flow, Value};
use crate::flow::Value::Nothing;
use crate::interpreter::interpret::{format_to_usize, Interpret};
use crate::nodes::Node;

impl Interpret {
    pub fn evaluate_list(&mut self, list: &Vec<Node>) -> Result<Flow, InterpretError> {
        let mut result = Vec::new();
        for node in list {
            result.push(self.evaluate(node)?.flow_unwrap())
        }
        Ok(Flow::Value(Value::List(result)))
    }
    
    pub fn evaluate_dict(&mut self, dict: &Vec<(Node, Node)>, start: usize, end: usize) -> Result<Flow, InterpretError> {
        let mut result = HashMap::new();
        for (key, value) in dict {
            let key = match self.evaluate(key)? {
                Flow::Value(Value::String(string)) => Value::String(string),
                Flow::Value(Value::Number(number)) => Value::Number(number),
                Flow::Value(Value::Bool(bool)) => Value::Bool(bool),
                Flow::Value(Nothing) => Nothing,
                flow => return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("{} is invalid key for dict.", flow.type_name()))))
            };
            let value = match self.evaluate(value)? {
                Flow::Value(Value::String(string)) => Value::String(string),
                Flow::Value(Value::Number(number)) => Value::Number(number),
                Flow::Value(Value::Bool(bool)) => Value::Bool(bool),
                Flow::Value(Nothing) => Nothing,
                Flow::Value(Value::Object(id)) => Value::Object(id),
                Flow::Value(Value::List(list)) => Value::List(list),
                Flow::Value(Value::Dict(dict)) => Value::Dict(dict),
                flow => return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("{} is invalid value for dict.", flow.type_name()))))
            };
            result.insert(key, value);
        }
        Ok(Flow::Value(Value::Dict(result)))
    }
    
    pub fn evaluate_index(&mut self, identifier: &Node, index: &Node, start: usize, end: usize) -> Result<Flow, InterpretError> {
        let flow = self.evaluate(identifier)?;
        let index = self.evaluate(index)?;
        match &flow {
            Flow::Value(Value::List(list)) => match index {
                Flow::Value(Value::Number(index)) => {
                    let index = crate::interpreter::interpret::format_to_usize(index, &self.expression, start, end)?;
                    match list.get(index) {
                        Some(value) => Ok(Flow::Value(value.clone())),
                        None => {
                            let maximum = if !list.is_empty() {
                                (list.len() - 1).to_string()
                            } else {
                                "list is empty".to_string()
                            };
                            Err(InterpretError::InvalidVariable(error(
                                &self.expression,
                                start,
                                end,
                                format!(
                                    "index {} out of range. maximum index: {}",
                                    index, maximum
                                ),
                            )))
                        }
                    }
                }
                _ => {
                    Err(InterpretError::InvalidVariable(error(
                        &self.expression,
                        start,
                        end,
                        String::from("index can only be integer."),
                    )))
                }
            },
            Flow::Value(Value::Dict(dict)) => {
                let index = match index {
                    Flow::Value(value) => value,
                    _=> return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("key can not be {}.", flow.type_name()))))
                };
                match dict.get(&index) {
                    Some(value) => Ok(Flow::Value(value.clone())),
                    None => Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("key {} does not exist.", index.display()))))
                }
            }
            _ => {
                let (start, end) = identifier.info();
                Err(InterpretError::InvalidVariable(error(
                    &self.expression,
                    start,
                    end,
                    format!("'{}' is not a list or dict.", flow.display()),
                )))
            }
        }
    }
}