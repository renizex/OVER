use crate::errors::{error, ErrorDiagnostics, InterpretError};
use crate::flow::Value::Nothing;
use crate::flow::{Flow, Value};
use crate::interpreter::core::Interpret;
use crate::nodes::Node;
use std::collections::HashMap;

impl Interpret {
    pub fn evaluate_list(&mut self, list: &Vec<Node>) -> Result<Flow, InterpretError> {
        let mut result = Vec::new();
        for node in list {
            result.push(self.evaluate(node)?.flow_unwrap())
        }
        let maximum = self.lists.keys().max().unwrap_or(&0) + 1;
        self.lists.insert(maximum, result);
        Ok(Flow::Value(Value::List(maximum)))
    }

    pub fn evaluate_dict(
        &mut self,
        dict: &Vec<(Node, Node)>,
        start: usize,
        end: usize,
    ) -> Result<Flow, InterpretError> {
        let mut result = HashMap::new();
        for (key, value) in dict {
            let key = match self.evaluate(key)? {
                Flow::Value(Value::String(string)) => Value::String(string),
                Flow::Value(Value::Number(number)) => Value::Number(number),
                Flow::Value(Value::Bool(bool)) => Value::Bool(bool),
                Flow::Value(Nothing) => Nothing,
                flow => {
                    return Err(InterpretError::InvalidCall(error(
                        &self.expression,
                        start,
                        end,
                        format!("{} is invalid key for dict.", flow.type_name()),
                    )));
                }
            };
            let value = match self.evaluate(value)? {
                Flow::Value(Value::String(string)) => Value::String(string),
                Flow::Value(Value::Number(number)) => Value::Number(number),
                Flow::Value(Value::Bool(bool)) => Value::Bool(bool),
                Flow::Value(Nothing) => Nothing,
                Flow::Value(Value::Object(id)) => Value::Object(id),
                Flow::Value(Value::List(list)) => Value::List(list),
                Flow::Value(Value::Dict(dict)) => Value::Dict(dict),
                flow => {
                    return Err(InterpretError::InvalidCall(error(
                        &self.expression,
                        start,
                        end,
                        format!("{} is invalid value for dict.", flow.type_name()),
                    )));
                }
            };
            result.insert(key, value);
        }
        let maximum = self.lists.keys().max().unwrap_or(&0) + 1;
        self.dictionaries.insert(maximum, result);
        Ok(Flow::Value(Value::Dict(maximum)))
    }

    pub fn evaluate_index(
        &mut self,
        identifier: &Node,
        index: &Node,
        start: usize,
        end: usize,
    ) -> Result<Flow, InterpretError> {
        let flow = self.evaluate(identifier)?;
        match &flow {
            Flow::Value(Value::List(id)) => {
                let index = self.format_to_usize(index)?;
                let list = self.lists.get(id).unwrap();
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
                            format!("index {} out of range. maximum index: {}", index, maximum),
                        )))
                    }
                }
            }
            Flow::Value(Value::Dict(dict)) => {
                let index = match self.evaluate(index)? {
                    Flow::Value(value) => value,
                    _ => {
                        return Err(InterpretError::InvalidCall(error(
                            &self.expression,
                            start,
                            end,
                            format!("key can not be {}.", flow.type_name()),
                        )));
                    }
                };
                let dict = self.dictionaries.get(dict).unwrap();
                match dict.get(&index) {
                    Some(value) => Ok(Flow::Value(value.clone())),
                    None => Err(InterpretError::InvalidCall(error(
                        &self.expression,
                        start,
                        end,
                        format!("key {} does not exist.", self.display_value(&index)),
                    ))),
                }
            }
            Flow::Value(Value::String(string)) => {
                let index = self.format_to_usize(index)?;
                match string.chars().nth(index) {
                    Some(char) => Ok(Flow::Value(Value::String(char.to_string()))),
                    None => Err(InterpretError::InvalidCall(ErrorDiagnostics{message: String::from("gavno"), source: String::from("всем привет ребята"), raw: String::from("всем привет ребята"), start: 0, end: 0})),
                }
            }
            _ => {
                let (start, end) = identifier.info();
                Err(InterpretError::InvalidVariable(error(
                    &self.expression,
                    start,
                    end,
                    format!("{} can not be indexed.", flow.type_name()),
                )))
            }
        }
    }
}
