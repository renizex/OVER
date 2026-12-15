use std::collections::HashMap;
use crate::errors::{error, InterpretError};
use crate::flow::{Flow};
use crate::flow::Value::Nothing;
use crate::interpreter::core::Interpret;
use crate::nodes::Node;

impl Interpret {
    pub fn evaluate_function(&mut self, identifier: &Node, node: &Node) -> Result<Flow, InterpretError> {
        self.functions.insert(identifier.value(), node.clone());
        Ok(Flow::Value(Nothing))
    }
    
    pub fn evaluate_function_call(&mut self, identifier: &Node, arguments: &[Node], start: usize, end: usize) -> Result<Flow, InterpretError> {
        match identifier.value().as_str() {
            "append" => self.append(arguments, identifier),
            "pop" => self.pop(arguments, identifier),
            "print" => self.print(arguments),
            "input" => self.input(identifier, arguments, start, end),
            "str" => self.input(identifier, arguments, start, end),
            "system_time" => self.system_time(),
            "execute" => self.execute(Vec::from(arguments), start, end),
            "is_number" => self.is_number(Vec::from(arguments), start, end),
            "num" => self.num(Vec::from(arguments), start, end),
            "debug" => self.debug(arguments),
            _=> {
                match self.functions.get(&identifier.value()).cloned() {
                    Some(value) => match value {
                        Node::Function(_, parameters, body, _, _) => {
                            if arguments.len() != parameters.len() {
                                return Err(InterpretError::InvalidCall(error(
                                    &self.expression,
                                    start,
                                    end,
                                    format!(
                                        "expected {} arguments, got {}.",
                                        parameters.len(),
                                        arguments.len()
                                    ),
                                )));
                            }
                            let mut local = HashMap::new();
                            for (original_argument, called_argument) in
                                parameters.iter().zip(arguments.iter())
                            {
                                let original_argument = original_argument.value();
                                let called_argument = match self.evaluate(called_argument)? {
                                    Flow::Value(value) => value,
                                    _=> unreachable!()
                                };
                                local.insert(original_argument, called_argument);
                            }
                            self.variables.push(local);
                            match self.evaluate(&body.clone())? {
                                Flow::Return(expression) => {
                                    if let Some(expression) = expression {
                                        let result = self.evaluate(&expression);
                                        self.variables.pop();
                                        return result;
                                    }
                                    Ok(Flow::Value(Nothing))
                                }
                                _ => Ok(Flow::Value(Nothing)),
                            }
                        }
                        _ => unreachable!(),
                    },
                    None => {
                        let (start, end) = identifier.info();
                        Err(InterpretError::InvalidVariable(error(
                            &self.expression,
                            start,
                            end,
                            format!("function '{}' does not exist.", identifier.value()),
                        )))
                    }
                }
            }
        }

    }
    
    pub fn evaluate_return(&mut self, expression: &Option<Box<Node>>) -> Result<Flow, InterpretError> {
        let expression = if expression.is_some() {
            Some(*expression.clone().unwrap())
        } else {
            None
        };
        Ok(Flow::Return(expression))
    }

    pub fn evaluate_break(&mut self, expression: &Option<Box<Node>>) -> Result<Flow, InterpretError> {
        let expression = if expression.is_some() {
            Some(*expression.clone().unwrap())
        } else {
            None
        };
        Ok(Flow::Break(expression))
    }
}