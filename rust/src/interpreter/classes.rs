use std::collections::HashMap;
use crate::errors::{error, InterpretError};
use crate::flow::{Flow, Value};
use crate::flow::Value::Nothing;
use crate::interpreter::interpret::Interpret;
use crate::nodes::Node;

impl Interpret {
    pub fn evaluate_class(&mut self, identifier: &Node, node: &Node) -> Result<Flow, InterpretError> {
        self.classes.insert(identifier.value(), node.clone());
        Ok(Flow::Value(Nothing))
    }
    
    pub fn evaluate_class_call(&mut self, identifier: &Node, fields: &Vec<Node>, start: usize, end: usize) -> Result<Flow, InterpretError> {
        let mut objects = HashMap::new();
        let arguments = match self.classes.get(&identifier.value()) {
            Some(class) => match class {
                Node::Class(_, arguments, _, _) => arguments.clone(),
                _ => unreachable!(),
            },
            None => {
                let (start, end) = identifier.info();
                return Err(InterpretError::InvalidCall(error(
                    &self.expression,
                    start,
                    end,
                    format!("class {} does not exist.", identifier.value()),
                )));
            }
        };
        if fields.len() != arguments.len() {
            return Err(InterpretError::InvalidCall(error(
                &self.expression,
                start,
                end,
                format!(
                    "expected {} arguments, got {}.\n{:?}",
                    arguments.len(),
                    fields.len(),
                    fields
                ),
            )));
        }
        for (arguments, field) in arguments.iter().zip(fields.iter()) {
            let field = match self.evaluate(field)? {
                Flow::Value(value) => value,
                _ => unreachable!(),
            };
            objects.insert(arguments.value(), field);
        }
        let maximum = *self.objects.keys().max().unwrap_or(&0) + 1;
        if !self.variables.is_empty() {
            let length = self.variables.len() - 1;
            self.variables[length]
                .insert(identifier.value(), Value::Object(maximum));
            self.objects.insert(maximum, objects.clone());
            return Ok(Flow::Value(Value::Object(maximum)));
        }
        let mut hashmap = HashMap::new();
        hashmap.insert(identifier.value(), Value::Object(maximum));
        self.variables.push(hashmap);
        self.objects.insert(maximum, objects.clone());
        Ok(Flow::Value(Value::Object(maximum)))
    }
    
    pub fn evaluate_attribute_call(&mut self, identifier: &Node, attribute: &Node) -> Result<Flow, InterpretError> {
        let evaluated = self.evaluate(identifier)?;
        match evaluated {
            Flow::Value(Value::Object(id)) => {
                match self.objects.get_mut(&id).unwrap().get(&attribute.value()) {
                    Some(value) => Ok(Flow::Value(value.clone())),
                    None => {
                        let (start, end) = attribute.info();
                        Err(InterpretError::InvalidCall(error(
                            &self.expression,
                            start,
                            end,
                            format!(
                                "object '{}' does not have attribute '{}'.",
                                identifier.value(),
                                attribute.value()
                            ),
                        )))
                    }
                }
            }
            _ => {
                let (start, end) = identifier.info();
                Err(InterpretError::InvalidCall(error(
                    &self.expression,
                    start,
                    end,
                    format!("{} does not have attributes.", evaluated.type_name()),
                )))
            }
        }
    }
    
    pub fn evaluate_methods(&mut self, identifier: &Node, methods: &Vec<Node>) -> Result<Flow, InterpretError> {
        if !self.classes.contains_key(&identifier.value()) {
            let (start, end) = identifier.info();
            return Err(InterpretError::InvalidVariable(error(
                &self.expression,
                start,
                end,
                format!("class '{}' does not exist.", identifier.value()),
            )));
        }
        for method in methods {
            self.evaluate(method)?;
        }
        Ok(Flow::Value(Nothing))
    }
}