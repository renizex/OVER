use crate::errors::{InterpretError, error};
use crate::flow::{Flow, Value};
use crate::interpreter::core::Interpret;
use crate::nodes::Node;
type ParseResult = ((Option<Node>, Vec<Node>), String);
impl Interpret {
    pub fn recursive_pop(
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
                    Flow::Value(Value::List(id)) => self.convert(self.lists.get(&id).unwrap()),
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
            let usize_index = self.format_to_usize(index)?;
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

    pub fn recursive_append(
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
                    Flow::Value(Value::List(id)) => self.convert(self.lists.get(&id).unwrap()),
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

    pub(crate) fn recursive_change(
        &mut self,
        identifier: &Node,
        indices: &mut Vec<Node>,
        victim: Node,
    ) -> Result<(Node, String), InterpretError> {
        match &identifier {
            Node::Index(identifier, index, _, _) => {
                indices.push(*index.clone());
                self.recursive_change(identifier, indices, victim)
            }
            Node::Identifier(string_identifier, _, _) => {
                indices.reverse();
                match self.evaluate(identifier)? {
                    Flow::Value(Value::List(id)) => {
                        let original = self.convert(self.lists.get(&id).unwrap());
                        Ok((
                            self.original_change(original, indices, victim)?,
                            string_identifier.clone(),
                        ))
                    }
                    Flow::Value(Value::String(mut string)) => {
                        let index = self.format_to_usize(&indices.pop().unwrap())?;
                        let victim = match victim.clone() {
                            Node::String(string, ..) => string,
                            _ => {
                                let (start, end) = victim.info();
                                let type_name = self.evaluate(&victim)?.type_name().to_string();
                                return Err(InterpretError::InvalidCall(error(
                                    &self.expression,
                                    start,
                                    end,
                                    format!("can not assign {} to string.", type_name),
                                )));
                            }
                        };
                        let bite_index = string.char_indices().nth(index).unwrap().0;
                        let victim_index = victim.len();
                        string.insert_str(bite_index, &victim);
                        string.remove(victim_index + bite_index);
                        Ok((
                            Node::String(string.clone(), 0, 0),
                            string_identifier.clone(),
                        ))
                    }
                    _ => unreachable!(),
                }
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

    fn original_change(
        &mut self,
        mut original: Vec<Node>,
        indices: &mut [Node],
        victim: Node,
    ) -> Result<Node, InterpretError> {
        let mut indexed = &mut original;
        let (last, rest) = indices.split_last().unwrap();
        let usize_last = self.format_to_usize(last)?;
        for index in rest {
            let usize_index = self.format_to_usize(index)?;
            indexed = match indexed.get_mut(usize_index) {
                Some(Node::List(list, _, _)) => list,
                Some(Node::String(string, ..)) => {
                    let victim = match victim.clone() {
                        Node::String(string, ..) => string,
                        _ => unreachable!(),
                    };
                    let bite_index = string.char_indices().nth(usize_index).unwrap().0;
                    let victim_index = victim.len();
                    string.insert_str(bite_index, &victim);
                    string.remove(victim_index + bite_index);
                    return Ok(Node::List(original, 0, 0));
                }
                _ => unreachable!(),
            }
        }
        if indexed.get(usize_last).is_some() {
            indexed[usize_last] = victim;
            return Ok(Node::List(original, 0, 0));
        }
        let (start, end) = last.info();
        let maximum = if !original.is_empty() {
            (original.len() - 1).to_string()
        } else {
            "list is empty.".to_string()
        };
        Err(InterpretError::InvalidCall(error(
            &self.expression,
            start - 1,
            end + 1,
            format!(
                "index {} out of range. maximum index: {}.",
                usize_last, maximum
            ),
        )))
    }

    fn append_original_vec(
        &mut self,
        mut original: Vec<Node>,
        indices: &[Node],
        victim: Node,
    ) -> Result<Vec<Node>, InterpretError> {
        let mut indexed = &mut original;
        let (last, rest) = indices.split_last().unwrap();
        let last_usize_index = self.format_to_usize(last)?;
        for index in rest {
            let usize_index = self.format_to_usize(index)?;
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
}
