use std::collections::HashMap;
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::errors::{error, InterpretError};
use crate::flow::{Flow, Value};
use crate::flow::Value::Nothing;
use crate::interpreter::core::Interpret;
use crate::nodes::Node;

impl Interpret {
    pub fn evaluate_function(&mut self, identifier: &Node, node: &Node) -> Result<Flow, InterpretError> {
        self.functions.insert(identifier.value(), node.clone());
        Ok(Flow::Value(Nothing))
    }
    
    pub fn evaluate_function_call(&mut self, identifier: &Node, arguments: &Vec<Node>, start: usize, end: usize) -> Result<Flow, InterpretError> {
        if &identifier.value() == "append" {
            return self.builtin_append(arguments, identifier)
        }
        if &identifier.value() == "pop" {
            return self.builtin_pop(arguments, identifier)
        }
        if &identifier.value() == "print" {
            let mut formatted_output = Vec::new();
            for node in arguments {
                let flow = self.evaluate(node)?;
                formatted_output.push(self.display(flow));
            }
            println!("{}", formatted_output.join(", "));
            return Ok(Flow::Value(Nothing));
        }
        if &identifier.value() == "input" {
            if arguments.len() > 1 {
                let (start, end) = identifier.info();
                return Err(InterpretError::InvalidCall(error(
                    &self.expression,
                    start,
                    end,
                    format!("expected 1 arguments, got {}.", arguments.len() - 1),
                )));
            }
            if let Some(some) = arguments.first() {
                let flow = self.evaluate(some)?;
                println!("{}", self.display(flow));
                std::io::stdout()
                    .flush()
                    .map_err(|msg| InterpretError::UnexpectedValue(error(&self.expression, start, end, msg.to_string())))?;
            }
            let mut input = String::new();
            std::io::stdin()
                .read_line(&mut input)
                .map_err(|msg| InterpretError::UnexpectedValue(error(&self.expression, start, end, msg.to_string())))?;
            return Ok(Flow::Value(Value::String(
                input.replace("\n", "").replace("\r", ""),
            )));
        }
        if &identifier.value() == "str" {
            return match self.evaluate(&arguments[0])? {
                Flow::Value(Value::Object(id)) => {
                    Ok(Flow::Value(Value::String(format!("{:?}", self.objects.get(&id).map_or_else(|| "nothing".to_string(), |obj| format!("{:?}", obj))))))
                },
                some => return Ok(Flow::Value(Value::String(self.display(some))))
            }
        }
        if &identifier.value() == "system_time" {
            return Ok(Flow::Value(Value::Number(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as f64)))
        }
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