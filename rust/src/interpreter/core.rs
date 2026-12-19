use crate::errors::{InterpretError, error};
use crate::flow::Value::Nothing;
use crate::flow::{Flow, Value};
use crate::nodes::Node;
use crate::operations::*;
use std::collections::HashMap;

pub fn interpret(node: &Node, expression: &str) -> Result<(Flow, Interpret), InterpretError> {
    let mut interpret = Interpret {
        variables: vec![HashMap::new()],
        objects: HashMap::new(),
        classes: HashMap::new(),
        lists: HashMap::new(),
        dictionaries: HashMap::new(),
        functions: HashMap::new(),
        expression: expression.to_string(),
    };
    Ok((interpret.evaluate(node)?, interpret))
}

pub struct Interpret {
    pub(crate) variables: Vec<HashMap<String, Value>>,
    pub(crate) objects: HashMap<usize, HashMap<String, Value>>,
    pub(crate) lists: HashMap<usize, Vec<Value>>,
    pub(crate) dictionaries: HashMap<usize, HashMap<Value, Value>>,
    pub(crate) classes: HashMap<String, Node>,
    pub(crate) functions: HashMap<String, Node>,
    pub(crate) expression: String,
}

impl Interpret {
    pub(crate) fn evaluate(&mut self, node: &Node) -> Result<Flow, InterpretError> {
        match node {
            Node::Number(value, _, _) => Ok(Flow::Value(Value::Number(*value))),
            Node::Identifier(value, _, _) => {
                let (start, end) = node.info();
                Ok(Flow::Value(self.resolve_variable(value, start, end)?))
            }
            Node::String(value, _, _) => Ok(Flow::Value(Value::String(value.clone()))),
            Node::Nothing(_, _) => Ok(Flow::Value(Nothing)),
            Node::Binary(left, operator, right) => {
                self.evaluate_binary(left, operator, right, node)
            }
            Node::Assignment(variable, expression, _, _) => {
                self.evaluate_assignment(variable, expression)
            }
            Node::If(condition, body, elsebody, _, _) => {
                self.evaluate_if(condition, body, elsebody)
            }
            Node::While(condition, body, elsebody, start, end) => {
                self.evaluate_while(condition, body, elsebody, *start, *end)
            }
            Node::Loop(body, start, end) => self.evaluate_loop(body, *start, *end),
            Node::Break(expression, _, _) => self.evaluate_break(expression),
            Node::Continue(_, _) => Ok(Flow::Continue),
            Node::Block(nodes, _, _) => self.evaluate_block(nodes),
            Node::Bool(bool, _, _) => Ok(Flow::Value(Value::Bool(*bool))),
            Node::UnaryMinus(node, start, end) => {
                let number = self.evaluate(node)?.flow_unwrap().expect_number(&self.expression, *start, *end)?;
                Ok(Flow::Value(Value::Number(unary_minus(number))))
            }
            Node::Function(identifier, _, _, _, _) => self.evaluate_function(identifier, node),
            Node::FunctionCall(identifier, arguments, start, end) => {
                self.evaluate_function_call(identifier, arguments, *start, *end)
            }
            Node::Return(expression, _, _) => self.evaluate_return(expression),
            Node::List(list, _, _) => self.evaluate_list(list),
            Node::Dict(dict, start, end) => self.evaluate_dict(dict, *start, *end),
            Node::Index(identifier, index, start, end) => {
                self.evaluate_index(identifier, index, *start, *end)
            }
            Node::Class(identifier, _, _, _) => self.evaluate_class(identifier, node),
            Node::ClassCall(identifier, fields, start, end) => {
                self.evaluate_class_call(identifier, fields, *start, *end)
            }
            Node::AttributeCall(identifier, attribute, _, _) => {
                self.evaluate_attribute_call(identifier, attribute)
            }
            Node::Methods(identifier, methods, _, _) => self.evaluate_methods(identifier, methods),
            Node::For(variables, iterable, body, _, _) => {
                self.evaluate_for(variables, iterable, body)
            }
            Node::Not(expression, _, _) => match self.evaluate(expression)? {
                Flow::Value(Value::Bool(bool)) => Ok(Flow::Value(Value::Bool(!bool))),
                _ => unreachable!(),
            },
        }
    }

    pub(crate) fn resolve_variable(
        &self,
        variable: &str,
        start: usize,
        end: usize,
    ) -> Result<Value, InterpretError> {
        if self.variables.is_empty() {
            return Err(InterpretError::InvalidVariable(error(
                &self.expression,
                start,
                end,
                format!("variable '{variable}' does not exist."),
            )));
        }
        for scope in self.variables.iter().rev() {
            if let Some(flow) = scope.get(variable) {
                return Ok(flow.clone());
            }
        }
        Err(InterpretError::InvalidVariable(error(
            &self.expression,
            start,
            end,
            format!("variable '{variable}' does not exist."),
        )))
    }

    pub(crate) fn format_to_usize(&mut self, victim: &Node) -> Result<usize, InterpretError> {
        let (start, end) = victim.info();
        let victim = match self.evaluate(victim)? {
            Flow::Value(Value::Number(number)) => number,
            _ => {
                println!("{:?}", victim);
                return Err(InterpretError::InvalidVariable(error(
                    &self.expression,
                    start,
                    end,
                    String::from("index can only be integer."),
                )));
            }
        };
        if victim.fract() != 0.0 {
            {
                Err(InterpretError::InvalidVariable(error(
                    &self.expression,
                    start,
                    end,
                    format!("float indexes like '{victim}' are not allowed."),
                )))
            }
        } else if victim < 0.0 {
            {
                Err(InterpretError::InvalidVariable(error(
                    &self.expression,
                    start,
                    end,
                    String::from("indexes can not be negative."),
                )))
            }
        } else {
            Ok(victim as usize)
        }
    }

    pub(crate) fn convert(&self, list: &Vec<Value>) -> Vec<Node> {
        let mut converted = Vec::new();
        for value in list {
            match value {
                Value::Number(number) => converted.push(Node::Number(*number, 0, 0)),
                Value::Bool(bool) => converted.push(Node::Bool(*bool, 0, 0)),
                Value::String(string) => converted.push(Node::String(string.clone(), 0, 0)),
                Value::List(id) => {
                    converted.push(Node::List(self.convert(self.lists.get(id).unwrap()), 0, 0))
                }
                Nothing => converted.push(Node::Nothing(0, 0)),
                _ => unreachable!(),
            }
        }
        converted
    }

    pub fn display_value(&self, value: &Value) -> String {
        match value {
            Value::Number(value) => value.to_string(),
            Value::Bool(value) => value.to_string(),
            Value::String(value) => value.clone(),
            Nothing => String::from("nothing"),
            Value::List(id) => {
                let list: Vec<String> = self
                    .lists
                    .get(&id)
                    .unwrap()
                    .iter()
                    .map(|x| match x {
                        Value::String(_) => format!("\"{}\"", self.display_value(&x.clone())),
                        _ => self.display_value(&x.clone()),
                    })
                    .collect();
                format!("[{}]", list.join(", "))
            }
            Value::Dict(id) => {
                let mut vec = Vec::new();
                for (key, value) in self.dictionaries.get(&id).unwrap() {
                    vec.push(format!(
                        "{}: {}",
                        self.display_value(&key.clone()),
                        self.display_value(&value.clone())
                    ));
                }
                format!("{{{}}} ", vec.join(", "))
            }
            Value::Object(id) => {
                let mut vec = Vec::new();
                for (name, value) in self.objects.get(&id).unwrap() {
                    vec.push(format!(
                        "{}: {}",
                        self.display_value(&Value::String(name.clone())),
                        self.display_value(&value.clone())
                    ));
                }
                format!("{{{}}} ", vec.join(", "))
            }
        }
    }

    pub fn display_flow(&self, flow: &Flow) -> String {
        match flow {
            Flow::Value(value) => self.display_value(value),
            Flow::Continue => String::from("continue"),
            Flow::Break(_) => String::from("break"),
            Flow::Return(_) => String::from("return"),
        }
    }
}
