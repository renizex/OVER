use crate::errors::{ErrorDiagnostics, InterpretError};
use crate::errors::error;
use crate::flow::Flow;
use crate::flow::Value;
use crate::interpreter::core::Interpret;
use crate::nodes::Node;
use crate::stdlib::builtins::functions::Value::Nothing;
use std::io::Write;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

impl Interpret {
    pub(crate) fn append(
        &mut self,
        arguments: &[Node],
        identifier: &Node,
    ) -> Result<Flow, InterpretError> {
        if arguments.len() != 2 {
            let (start, end) = identifier.info();
            return Err(InterpretError::InvalidCall(error(
                &self.expression,
                start,
                end,
                format!("expected 1 arguments, got {}.", arguments.len() - 1),
            )));
        }
        let mut god = arguments.to_owned();
        let argument = god.pop().unwrap();
        let (list, list_identifier) = match god.pop() {
            Some(node) => match node.clone() {
                Node::Identifier(identifier_string, _, _) => {
                    let mut list = match self.evaluate(&node)? {
                        Flow::Value(Value::List(id)) => self.convert(self.lists.get(&id).unwrap()),
                        Flow::Value(Value::String(mut string)) => {
                            let argument = match argument {
                                Node::String(string, ..) => string,
                                node => {
                                    let type_name = self.evaluate(&node)?.type_name().to_string();
                                    let (start, end) = node.info();
                                    return Err(InterpretError::InvalidCall(error(
                                        &self.expression,
                                        start,
                                        end,
                                        format!("can not append {} to string.", type_name),
                                    )));
                                }
                            };
                            string.push_str(&argument);
                            self.evaluate(&Node::Assignment(
                                Box::new(Node::Identifier(node.value(), 0, 0)),
                                Box::new(Node::String(string, 0, 0)),
                                0,
                                0,
                            ))?;
                            return Ok(Flow::Value(Nothing));
                        }
                        flow => {
                            let (start, end) = node.info();
                            return Err(InterpretError::InvalidCall(error(
                                &self.expression,
                                start,
                                end,
                                format!("can not append to {}.", flow.type_name()),
                            )));
                        }
                    };
                    list.push(argument);
                    (list, identifier_string)
                }
                Node::Index(identifier, index, _, _) => {
                    let mut indices = vec![*index];
                    self.recursive_append(&identifier, &mut indices, argument)?
                }
                _ => {
                    let (start, end) = identifier.info();
                    return Err(InterpretError::InvalidCall(error(
                        &self.expression.clone(),
                        start,
                        end,
                        format!(
                            "{} does not have attributes.",
                            self.evaluate(&node)?.type_name()
                        ),
                    )));
                }
            },
            _ => unreachable!(),
        };
        self.evaluate(&Node::Assignment(
            Box::new(Node::Identifier(list_identifier, 0, 0)),
            Box::new(Node::List(list, 0, 0)),
            0,
            0,
        ))?;
        Ok(Flow::Value(Nothing))
    }

    pub(crate) fn pop(
        &mut self,
        arguments: &[Node],
        identifier: &Node,
    ) -> Result<Flow, InterpretError> {
        if arguments.len() > 1 {
            let (start, end) = identifier.info();
            return Err(InterpretError::InvalidCall(error(
                &self.expression,
                start,
                end,
                format!("expected 0 arguments, got {}.", arguments.len() - 1),
            )));
        }
        let ((popped, list), identifier) = { self.recursive_pop(&arguments[0], &mut Vec::new())? };
        let popped = match popped {
            Some(some) => self.evaluate(&some)?,
            None => Flow::Value(Nothing),
        };
        self.evaluate(&Node::Assignment(
            Box::new(Node::Identifier(identifier, 0, 0)),
            Box::new(Node::List(list, 0, 0)),
            0,
            0,
        ))?;
        Ok(popped)
    }

    pub fn input(
        &mut self,
        identifier: &Node,
        arguments: &[Node],
        start: usize,
        end: usize,
    ) -> Result<Flow, InterpretError> {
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
            print!("{}", self.display_flow(&flow));
            std::io::stdout().flush().map_err(|msg| {
                InterpretError::UnexpectedValue(error(
                    &self.expression,
                    start,
                    end,
                    msg.to_string(),
                ))
            })?;
        }
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).map_err(|msg| {
            InterpretError::UnexpectedValue(error(&self.expression, start, end, msg.to_string()))
        })?;
        Ok(Flow::Value(Value::String(
            input.replace("\n", "").replace("\r", ""),
        )))
    }

    pub fn print(&mut self, arguments: &[Node]) -> Result<Flow, InterpretError> {
        let mut formatted_output = Vec::new();
        for node in arguments {
            let flow = self.evaluate(node)?;
            formatted_output.push(self.display_flow(&flow));
        }
        println!("{}", formatted_output.join(", "));
        Ok(Flow::Value(Nothing))
    }

    pub fn str(
        &mut self,
        arguments: &[Node],
        start: usize,
        end: usize,
    ) -> Result<Flow, InterpretError> {
        if arguments.len() != 1 {
            return Err(InterpretError::InvalidCall(error(
                &self.expression,
                start,
                end,
                format!("expected 1 argument, got {}.", arguments.len()),
            )));
        }
        let string = self.evaluate(&arguments[0])?;
        Ok(Flow::Value(Value::String(self.display_flow(&string))))
    }

    pub fn system_time(&self) -> Result<Flow, InterpretError> {
        Ok(Flow::Value(Value::Number(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|_| InterpretError::InvalidCall(
                    ErrorDiagnostics{
                        message: String::from("how's C going"),
                        raw: String::from("всем привет ребята"),
                        source: String::from("всем привет ребята"),
                        start: 0,
                        end: 0,
                    }
                ))?.as_millis() as f64,
        )))
    }

    pub fn execute(
        &mut self,
        arguments: Vec<Node>,
        start: usize,
        end: usize,
    ) -> Result<Flow, InterpretError> {
        if arguments.len() != 1 {
            return Err(InterpretError::InvalidCall(error(
                &self.expression,
                start,
                end,
                format!("expected 1 argument, got {}.", arguments.len()),
            )));
        }
        let code = match &arguments[0] {
            Node::String(string, ..) => string,
            node => {
                let type_name = self.evaluate(node)?.type_name().to_string();
                return Err(InterpretError::InvalidCall(error(
                    &self.expression,
                    start,
                    end,
                    format!("expected string as Python code, got {type_name}."),
                )));
            }
        };
        let output = Command::new("python")
            .arg("-c")
            .arg(code)
            .output()
            .map_err(|err| {
                InterpretError::InvalidCall(error(&self.expression, start, end, err.to_string()))
            })?;
        if output.status.success() {
            return Ok(Flow::Value(Value::String(
                String::from_utf8_lossy(&output.stdout).to_string(),
            )));
        }
        Err(InterpretError::InvalidCall(error(
            &self.expression,
            start,
            end,
            String::from("Python execution failed."),
        )))
    }

    pub fn is_number(
        &mut self,
        arguments: Vec<Node>,
        start: usize,
        end: usize,
    ) -> Result<Flow, InterpretError> {
        if arguments.len() != 1 {
            return Err(InterpretError::InvalidCall(error(
                &self.expression,
                start,
                end,
                format!("expected 1 argument, got {}.", arguments.len()),
            )));
        }
        let number = self.evaluate(&arguments[0])?;
        let is_number = match number {
            Flow::Value(Value::Number(_)) => true,
            Flow::Value(Value::String(string)) => string.trim().parse::<f64>().is_ok(),
            _ => false,
        };
        Ok(Flow::Value(Value::Bool(is_number)))
    }

    pub fn num(
        &mut self,
        arguments: Vec<Node>,
        start: usize,
        end: usize,
    ) -> Result<Flow, InterpretError> {
        if arguments.len() != 1 {
            return Err(InterpretError::InvalidCall(error(
                &self.expression,
                start,
                end,
                format!("expected 1 argument, got {}.", arguments.len()),
            )));
        }
        let number = match self.evaluate(&arguments[0])? {
            Flow::Value(Value::Number(number)) => number,
            Flow::Value(Value::String(string)) => string.trim().parse::<f64>().map_err(|_| {
                InterpretError::InvalidCall(error(
                    &self.expression,
                    start,
                    end,
                    format!("can not convert '{string}' to number."),
                ))
            })?,
            flow => {
                return Err(InterpretError::InvalidCall(error(
                    &self.expression,
                    start,
                    end,
                    format!("can not convert {} to number.", flow.type_name()),
                )));
            }
        };
        Ok(Flow::Value(Value::Number(number)))
    }

    pub fn debug(&mut self, arguments: &[Node]) -> Result<Flow, InterpretError> {
        let mut formatted_output = Vec::new();
        for node in arguments {
            let flow = self.evaluate(node)?;
            formatted_output.push(flow);
        }
        println!("{:?}", formatted_output);
        Ok(Flow::Value(Nothing))
    }

    pub fn join(
        &mut self,
        arguments: &mut Vec<Node>,
        start: usize,
        end: usize,
    ) -> Result<Flow, InterpretError> {
        if arguments.len() != 2 {
            return Err(InterpretError::InvalidCall(error(
                &self.expression,
                start,
                end,
                format!("expected 2 arguments, got {}.", arguments.len()),
            )));
        }
        let argument = arguments.pop().unwrap();
        let string = match self.evaluate(&argument)? {
            Flow::Value(Value::String(string)) => string,
            flow => {
                let (start, end) = argument.info();
                return Err(InterpretError::InvalidCall(error(
                    &self.expression,
                    start,
                    end,
                    format!("expected string as argument, got {}.", flow.type_name()),
                )));
            }
        };
        let value = arguments.pop().unwrap();
        match self.evaluate(&value)? {
            Flow::Value(Value::List(id)) => {
                let list = self.lists.get(&id).unwrap();
                let mut result = String::new();
                for (index, value) in list.iter().enumerate() {
                    if index > 0 {
                        result.push_str(&string);
                    }
                    result.push_str(&self.display_value(value));
                }
                Ok(Flow::Value(Value::String(result)))
            }
            flow => {
                let (start, end) = value.info();
                Err(InterpretError::InvalidCall(error(
                    &self.expression,
                    start,
                    end,
                    format!("expected list as value, got {}.", flow.type_name()),
                )))
            }
        }
    }
}
