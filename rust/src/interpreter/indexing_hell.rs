use crate::errors::{error, InterpretError};
use crate::flow::{Flow, Value};
use crate::flow::Value::Nothing;
use crate::interpreter::core::{format_to_usize, Interpret};
use crate::nodes::Node;
type ParseResult = ((Option<Node>, Vec<Node>), String);
impl Interpret {
    pub(crate) fn builtin_pop(&mut self, arguments: &[Node], identifier: &Node) -> Result<Flow, InterpretError> {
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

    fn recursive_pop(
        &mut self,
        identifier: &Node,
        indices: &mut Vec<Node>,
    ) -> Result<ParseResult, InterpretError> {
        match &identifier {
            Node::Index(identifier, index, _, _) => {
                indices.push(*index.clone());
                self.recursive_pop(identifier, indices)
            }
            Node::Identifier(string_identifier, _, _) => {
                let original = match self.evaluate(identifier)? {
                    Flow::Value(Value::List(list)) => crate::interpreter::core::convert(list),
                    _ => unreachable!(),
                };
                indices.reverse();
                Ok((
                    self.pop_original_vec(original, indices)?,
                    string_identifier.clone(),
                ))
            }
            _ => {
                let (start, end) = identifier.info();
                Err(InterpretError::InvalidCall(error(
                    &self.expression.clone(),
                    start,
                    end,
                    format!(
                        "{} does not have attributes.",
                        self.evaluate(identifier)?.type_name()
                    ),
                )))
            }
        }
    }
    fn pop_original_vec(
        &mut self,
        mut original: Vec<Node>,
        indices: &Vec<Node>,
    ) -> Result<(Option<Node>, Vec<Node>), InterpretError> {
        let mut indexed = &mut original;
        for index in indices {
            let usize_index = self.get_usize_index(index)?;
            indexed = match indexed.get_mut(usize_index) {
                Some(some) => match some {
                    Node::List(list, _, _) => list,
                    _ => unreachable!(),
                },
                None => {
                    let (start, end) = &index.info();
                    let maximum = if !original.is_empty() {
                        (original.len() - 1).to_string()
                    } else {
                        "list is empty".to_string()
                    };
                    return Err(InterpretError::InvalidCall(error(
                        &self.expression,
                        start - 1,
                        end + 1,
                        format!(
                            "index {} out of range. maximum index: {}.",
                            usize_index, maximum
                        ),
                    )));
                }
            }
        }
        let popped = indexed.pop();
        Ok((popped, original))
    }

    pub(crate) fn builtin_append(&mut self, arguments: &[Node], identifier: &Node) -> Result<Flow, InterpretError> {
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
                        Flow::Value(Value::List(list)) => crate::interpreter::core::convert(list),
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

    fn recursive_append(
        &mut self,
        identifier: &Node,
        indices: &mut Vec<Node>,
        victim: Node,
    ) -> Result<(Vec<Node>, String), InterpretError> {
        match &identifier {
            Node::Index(identifier, index, _, _) => {
                indices.push(*index.clone());
                self.recursive_append(identifier, indices, victim)
            }
            Node::Identifier(string_identifier, _, _) => {
                let original = match self.evaluate(identifier)? {
                    Flow::Value(Value::List(list)) => crate::interpreter::core::convert(list),
                    _ => unreachable!(),
                };
                indices.reverse();
                Ok((
                    self.append_original_vec(original, indices, victim)?,
                    string_identifier.clone(),
                ))
            }
            _ => unreachable!(),
        }
    }

    pub(crate) fn recursive_change(&mut self, identifier: &Node, indices: &mut Vec<Node>, victim: Node) -> Result<(Vec<Node>, String), InterpretError> {
        match &identifier {
            Node::Index(identifier, index, _, _) => {
                indices.push(*index.clone());
                self.recursive_change(identifier, indices, victim)
            }
            Node::Identifier(string_identifier, _, _) => {
                let original = match self.evaluate(identifier)? {
                    Flow::Value(Value::List(list)) => crate::interpreter::core::convert(list),
                    _ => unreachable!(),
                };
                indices.reverse();
                Ok((self.original_change(original, indices, victim)?, string_identifier.clone()))
            },
            _ => {
                let (start, end) = identifier.info();
                Err(InterpretError::InvalidCall(error(
                    &self.expression.clone(),
                    start,
                    end,
                    format!(
                        "{} does not have attributes.",
                        self.evaluate(identifier)?.type_name()
                    ),
                )))
            }
        }
    }

    fn original_change(&mut self, mut original: Vec<Node>, indices: &mut [Node], victim: Node) -> Result<Vec<Node>, InterpretError> {
        let mut indexed = &mut original;
        let (last, rest) = indices.split_last().unwrap();
        let usize_last = self.get_usize_index(last)?;
        for index in rest {
            let usize_index = self.get_usize_index(index)?;
            indexed = match indexed.get_mut(usize_index) {
                Some(Node::List(list, _, _)) => list,
                _=> unreachable!()
            }
        }
        if indexed.get(usize_last).is_some() {
            indexed[usize_last] = victim;
            return Ok(original)
        }
        let (start, end) = last.info();
        let maximum = if !original.is_empty() { (original.len() - 1).to_string() } else { "list is empty.".to_string()};
        Err(InterpretError::InvalidCall(error(&self.expression, start - 1, end + 1, format!("index {} out of range. maximum index: {}.", usize_last, maximum))))
    }

    fn append_original_vec(
        &mut self,
        mut original: Vec<Node>,
        indices: &[Node],
        victim: Node,
    ) -> Result<Vec<Node>, InterpretError> {
        let mut indexed = &mut original;
        let (last, rest) = indices.split_last().unwrap();
        let last_usize_index = self.get_usize_index(last)?;
        for index in rest {
            let usize_index = self.get_usize_index(index)?;
            let fallback = indexed[usize_index].clone();
            indexed = match &mut indexed[usize_index] {
                Node::List(list, _, _) => list,
                _ => {
                    let (start, end) = &last.info();
                    return Err(InterpretError::InvalidCall(error(
                        &self.expression.clone(),
                        start - 1,
                        end + 1,
                        format!(
                            "you can not index from {}.",
                            self.evaluate(&fallback)?.type_name()
                        ),
                    )));
                }
            };
        }
        let mut true_victim: Vec<Node> = match indexed.get(last_usize_index) {
            Some(some) => match some {
                Node::List(list, _, _) => list.clone(),
                _ => unreachable!(),
            },
            None => {
                let (start, end) = &last.info();
                let maximum = if !original.is_empty() {
                    (original.len() - 1).to_string()
                } else {
                    "list is empty.".to_string()
                };
                return Err(InterpretError::InvalidCall(error(
                    &self.expression,
                    start - 1,
                    end + 1,
                    format!(
                        "index {} out of range. maximum index: {}.",
                        last_usize_index, maximum
                    ),
                )));
            }
        };
        true_victim.push(victim);
        indexed[last_usize_index] = Node::List(true_victim.clone(), 0, 0);
        Ok(original)
    }

    fn get_usize_index(&mut self, last_index: &Node) -> Result<usize, InterpretError> {
        match self.evaluate(last_index)? {
            Flow::Value(Value::Number(number)) => {
                let (start, end) = &last_index.info();
                Ok(format_to_usize(number, &self.expression, *start, *end)?)
            }
            _ => unreachable!(),
        }
    }
}