use std::collections::HashMap;
use itertools::enumerate;
use crate::errors::{error, InterpretError};
use crate::flow::{Flow, Value};
use crate::flow::Value::Nothing;
use crate::interpreter::interpret::Interpret;
use crate::nodes::Node;

impl Interpret {
    pub fn evaluate_if(&mut self, condition: &Node, body: &Node, elsebody: &Option<Box<Node>>) -> Result<Flow, InterpretError> {
        if self.evaluate(condition)?.flow_unwrap().expect_bool()? {
            self.evaluate(body)
        } else {
            if let Some(node) = elsebody {
                return self.evaluate(node);
            }
            Ok(Flow::Value(Nothing))
        }
    }
    
    pub fn evaluate_while(&mut self, condition: &Node, body: &Node, elsebody: &Option<Box<Node>>, start: usize, end: usize) -> Result<Flow, InterpretError> {
        let mut last_result: Flow = Flow::Value(Nothing);
        let mut count: i32 = 0;
        while self.evaluate(condition)?.flow_unwrap().expect_bool()? {
            if count >= 1000000 {
                return Err(InterpretError::ExecutionLimit(error(&self.expression, start, end, String::from(
                    "execution limit exceed.",
                ))));
            }
            let result: Flow = self.evaluate(body)?;
            count += 1;
            if result.option_break() {
                return Ok(Flow::Value(Nothing));
            }
            if result.option_continue() {
                continue;
            }
            if result.option_return() {
                return Ok(result);
            }
            last_result = result
        }
        if let Some(node) = elsebody {
            last_result = self.evaluate(node)?
        }
        Ok(last_result)
    }
    
    pub fn evaluate_loop(&mut self, body: &Node, start: usize, end: usize) -> Result<Flow, InterpretError> {
        let mut count: i32 = 0;
        loop {
            if count >= 1000000 {
                return Err(InterpretError::ExecutionLimit(error(&self.expression, start, end, String::from(
                    "execution limit exceed.",
                ))));
            }
            let result: Flow = self.evaluate(body)?;
            count += 1;
            if result.option_break() {
                return Ok(Flow::Value(Nothing));
            }
            if result.option_continue() {
                continue;
            }
            if result.option_return() {
                return Ok(result);
            }
        }
    }
    
    pub fn evaluate_block(&mut self, nodes: &Vec<Node>) -> Result<Flow, InterpretError> {
        let mut result = Flow::Value(Nothing);
        for node in nodes {
            result = self.evaluate(node)?;
            if result.option_break() {
                return Ok(Flow::Break);
            }
            if result.option_continue() {
                return Ok(Flow::Continue);
            }
            if result.option_return() {
                return Ok(result);
            }
        }
        Ok(result)
    }
    
    pub fn evaluate_for(&mut self, variables: &Vec<Node>, iterable: &Node, body: &Node, start: usize, end: usize) -> Result<Flow, InterpretError> {
        let variable_name = variables[0].value();
        let iterable_name = iterable.value();
        let length = self.variables.len() - 1;
        if self.variables.is_empty() {
            self.variables.push(HashMap::new());
        }
        match self.evaluate(iterable)? {
            Flow::Value(Value::List(mut list)) => {
                if variables.len() != 1 {
                    return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("expected 1 variable, got {}.", variables.len()))))
                }
                for (index, value) in enumerate(list.clone()) {
                    let variable_name = variables[0].value();
                    self.variables[length].insert(variable_name.clone(), value.clone());
                    let result = self.evaluate(body)?;
                    let new_value = self.variables[length].remove(&variable_name).unwrap();
                    list[index] = new_value;
                    if result.option_break() {
                        break;
                    }
                    if result.option_continue() {
                        continue;
                    }
                    if result.option_return() {
                        self.variables[length].insert(iterable_name, Value::List(list));
                        return Ok(result);
                    }
                }
                self.variables[length].insert(iterable_name, Value::List(list));
            },
            Flow::Value(Value::String(string)) => {
                let mut new_string = String::new();
                if variables.len() != 1 {
                    let (start, _) = variables[0].info();
                    let (_, end) = variables[variables.len() -1].info();
                    return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("expected 1 variable, got {}.", variables.len()))))
                }
                for char in string.chars() {
                    self.variables[length].insert(variable_name.clone(), Value::String(char.to_string()));
                    let result = self.evaluate(body)?;
                    let new_char = match self.variables[length].remove(&variable_name).unwrap() {
                        Value::String(char) => char,
                        value => {
                            let (start, end) = body.info();
                            return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("expected string, got {}.", value.type_name()))))
                        }
                    };
                    new_string.push_str(&new_char);
                    if result.option_break() {
                        break;
                    }
                    if result.option_continue() {
                        continue;
                    }
                    if result.option_return() {
                        self.variables[length].insert(iterable_name, Value::String(new_string));
                        return Ok(result);
                    }
                }
                self.variables[length].insert(iterable_name, Value::String(new_string));
            },
            Flow::Value(Value::Object(id)) => {
                if variables.len() > 2 {
                    let (start, _) = variables[0].info();
                    let (_, end) = variables[variables.len() -1].info();
                    return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("expected 1 or 2 variable, got {}.", variables.len()))))
                }
                let mut object = self.objects.get(&id).unwrap().clone();
                for (name, attribute) in object.clone() {
                    if variables.len() == 1 {
                        let mut hashmap = HashMap::new();
                        hashmap.insert(Value::String(name.clone()), attribute.clone());
                        self.variables[length].insert(variables[0].value(), Value::Dict(hashmap));
                    }
                    else {
                        self.variables[length].insert(variables[0].value(), Value::String(name.clone()));
                        self.variables[length].insert(variables[1].value(), attribute.clone());
                    }
                    let result = self.evaluate(body)?;
                    if variables.len() == 1 {
                        let value = match self.variables[length].remove(&variables[0].value()).unwrap() {
                            Value::Dict(hashmap) => hashmap.into_values().next().unwrap(),
                            _=> unreachable!()
                        };
                        object.insert(name, value);
                    }
                    else {
                        object.insert(name, self.variables[length].remove(&variables[1].value()).unwrap());
                        self.variables[length].remove(&variables[0].value());
                    }
                    if result.option_break() {
                        break;
                    }
                    if result.option_continue() {
                        continue;
                    }
                    if result.option_return() {
                        self.objects.insert(id, object);
                        return Ok(result);
                    }
                };
                self.objects.insert(id, object);
            },
            Flow::Value(Value::Dict(dict)) => {
                if variables.len() > 2 {
                    let (start, _) = variables[0].info();
                    let (_, end) = variables[variables.len() -1].info();
                    return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("expected 1 or 2 variable, got {}.", variables.len()))))
                }
                for (key, value) in dict {
                    if variables.len() == 2 {
                        self.variables[length].insert(variables[0].value(), key.clone());
                        self.variables[length].insert(variables[1].value(), value);
                    }
                    else {
                        let mut hashmap = HashMap::new();
                        hashmap.insert(key.clone(), value);
                        self.variables[length].insert(variables[0].value(), Value::Dict(hashmap));
                    }
                    let result = self.evaluate(body)?;
                    if variables.len() == 2 {
                        let new_value = self.variables[length].remove(&variables[1].value()).unwrap();
                        let dict = match self.variables[length].get_mut(&iterable.value()).unwrap() {
                            Value::Dict(dict) => dict,
                            _=> unreachable!()
                        };
                        dict.insert(key, new_value);
                    }
                    else {
                        let value = match self.variables[length].remove(&variables[0].value()).unwrap() {
                            Value::Dict(hashmap) => hashmap.into_values().next().unwrap(),
                            _=> unreachable!()
                        };
                        let dict = match self.variables[length].get_mut(&iterable.value()).unwrap() {
                            Value::Dict(dict) => dict,
                            _=> unreachable!()
                        };
                        dict.insert(key, value);
                    }
                    if result.option_break() {
                        break;
                    }
                    if result.option_continue() {
                        continue;
                    }
                    if result.option_return() {
                        return Ok(result);
                    }
                }
            }
            _=> unreachable!()
        }
        Ok(Flow::Value(Nothing))
    }
}