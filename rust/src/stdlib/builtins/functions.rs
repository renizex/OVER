use std::io::Write;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::interpreter::core::Interpret;
use crate::nodes::Node;
use crate::flow::Flow;
use crate::flow::Value;
use crate::errors::InterpretError;
use crate::errors::error;
use crate::stdlib::builtins::functions::Value::Nothing;

impl Interpret {
    pub(crate) fn append(&mut self, arguments: &[Node], identifier: &Node) -> Result<Flow, InterpretError> {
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
                Node::Identifier(identifier, _, _) => {
                    let mut list = match self.evaluate(&node)? {
                        Flow::Value(Value::List(id)) => self.convert(self.lists.get(&id).unwrap()),
                        _ => unreachable!(),
                    };
                    list.push(argument);
                    (list, identifier)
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

    pub(crate) fn pop(&mut self, arguments: &[Node], identifier: &Node) -> Result<Flow, InterpretError> {
        if arguments.len() > 1 {
            let (start, end) = identifier.info();
            return Err(InterpretError::InvalidCall(error(
                &self.expression,
                start,
                end,
                format!("expected 0 arguments, got {}.", arguments.len() - 1),
            )));
        }
        let ((popped, list), identifier) =
            { self.recursive_pop(&arguments[0], &mut Vec::new())? };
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

    pub fn input(&mut self, identifier: &Node, arguments: &[Node], start: usize, end: usize) -> Result<Flow, InterpretError> {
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
            print!("{}", self.display(flow));
            std::io::stdout()
                .flush()
                .map_err(|msg| InterpretError::UnexpectedValue(error(&self.expression, start, end, msg.to_string())))?;
        }
        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .map_err(|msg| InterpretError::UnexpectedValue(error(&self.expression, start, end, msg.to_string())))?;
        Ok(Flow::Value(Value::String(
            input.replace("\n", "").replace("\r", ""),
        )))
    }

    pub fn print(&mut self, arguments: &[Node]) -> Result<Flow, InterpretError> {
        let mut formatted_output = Vec::new();
        for node in arguments {
            let flow = self.evaluate(node)?;
            formatted_output.push(self.display(flow));
        }
        println!("{}", formatted_output.join(", "));
        Ok(Flow::Value(Nothing))
    }

    pub fn str(&mut self, arguments: &[Node]) -> Result<Flow, InterpretError> {
        match self.evaluate(&arguments[0])? {
            Flow::Value(Value::Object(id)) => {
                Ok(Flow::Value(Value::String(format!("{:?}", self.objects.get(&id).map_or_else(|| "nothing".to_string(), |obj| format!("{:?}", obj))))))
            },
            some => Ok(Flow::Value(Value::String(self.display(some))))
        }
    }

    pub fn system_time(&self) -> Result<Flow, InterpretError> {
        Ok(Flow::Value(Value::Number(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as f64)))
    }

    pub fn execute(&mut self, mut arguments: Vec<Node>, start: usize, end: usize) -> Result<Flow, InterpretError> {
        if arguments.len() != 1 {
            return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("expected 1 arguments, got {}.", arguments.len()))));
        }
        let code = match arguments.pop().unwrap() {
            Node::String(string, ..) => string,
            node => {
                let type_name = self.evaluate(&node)?.type_name().to_string();
                return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("expected string as Python code, got {type_name}."))))
            },
        };
        let output = Command::new("python").arg("-c").arg(code).output().map_err(|err| InterpretError::InvalidCall(error(&self.expression, start, end, err.to_string())))?;
        Ok(Flow::Value(Value::String(String::from_utf8_lossy(&output.stdout).to_string())))
    }

    pub fn is_number(&mut self, mut arguments: Vec<Node>, start: usize, end: usize) -> Result<Flow, InterpretError> {
        if arguments.len() != 1 {
            return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("expected 1 arguments, got {}.", arguments.len()))));
        }
        let number = self.evaluate(&arguments.pop().unwrap())?;
        let matches = matches!(number, Flow::Value(Value::Number(_)));
        let is_number = self.display(number).trim().parse::<f64>().is_ok();
        Ok(Flow::Value(Value::Bool(matches || is_number)))
    }

    pub fn num(&mut self, mut arguments: Vec<Node>, start: usize, end: usize) -> Result<Flow, InterpretError> {
        if arguments.len() != 1 {
            return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("expected 1 arguments, got {}.", arguments.len()))));
        }
        let number = match self.evaluate(&arguments.pop().unwrap())? {
            Flow::Value(Value::Number(number)) => number,
            Flow::Value(Value::String(string)) => {
                string.trim().parse::<f64>().map_err(|_| InterpretError::InvalidCall(error(&self.expression, start, end, format!("can not convert '{string}' to number."))))?
            },
            flow => return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("can not convert {} to number.", flow.type_name()))))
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
}