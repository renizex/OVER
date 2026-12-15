use crate::errors::{ParseError, error};
use crate::nodes::Node;
use crate::parser::core::Parser;
use crate::tokens::Token;

impl Parser {
    fn parse_if(&mut self) -> Result<Node, ParseError> {
        let (start, end) = self.get_info();
        self.advance();
        if self.current().is_none() {
            return Err(ParseError::UnexpectedEndOfInput(error(
                &self.expression,
                start,
                end,
                String::from("expected expression, got nothing.\n    try: if 10 > 5 {10 * 5}"),
            )));
        }
        let condition = self.parse_statement()?;
        let body = self.parse_block()?;
        if self.optional(&["else"]).is_some() {
            self.advance();
            let elsebody = if self.optional(&["if"]).is_some() {
                self.parse_if()?
            } else {
                self.parse_block()?
            };
            let (_, end) = self.get_info();
            return Ok(Node::If(
                Box::new(condition),
                Box::new(body),
                Some(Box::new(elsebody)),
                start,
                end,
            ));
        }
        let (_, end) = self.get_info();
        Ok(Node::If(
            Box::new(condition),
            Box::new(body),
            None,
            start,
            end,
        ))
    }

    fn parse_while(&mut self) -> Result<Node, ParseError> {
        let (start, _) = self.get_info();
        self.advance();
        if self.current().is_none() {
            return Err(ParseError::UnexpectedEndOfInput(error(
                &self.expression,
                start,
                self.get_info().1,
                String::from(
                    "expected expression, got nothing.\n    try: x = 5 while x < 100 {x = x + 5} print(x)",
                ),
            )));
        }
        let condition = self.parse_statement()?;
        let body = self.parse_block()?;
        if self.optional(&["else"]).is_some() {
            self.advance();
            let elsebody = self.parse_block()?;
            let (_, end) = self.get_info();
            return Ok(Node::While(
                Box::new(condition),
                Box::new(body),
                Some(Box::new(elsebody)),
                start,
                end,
            ));
        }
        let (_, end) = self.get_info();
        Ok(Node::While(
            Box::new(condition),
            Box::new(body),
            None,
            start,
            end,
        ))
    }

    fn parse_loop(&mut self) -> Result<Node, ParseError> {
        let (start, _) = self.get_info();
        self.advance();
        let body = self.parse_block()?;
        let (_, end) = self.get_info();
        Ok(Node::Loop(Box::new(body), start, end))
    }

    fn parse_function(&mut self) -> Result<Node, ParseError> {
        let (start, _) = self.get_info();
        let identifier: Node = self.parse_factor()?;
        if !matches!(identifier, Node::Identifier(_, _, _)) {
            let (start, end) = identifier.info();
            return Err(ParseError::UnexpectedToken(error(
                &self.expression,
                start,
                end,
                format!("expected identifier, got {}.", identifier.value()),
            )));
        }
        self.consume(&["("])?;
        let mut arguments = Vec::new();
        if self.optional(&[")"]).is_some() {
            self.consume(&[")"])?;
            let body = self.parse_block()?;
            let (_, end) = self.get_info();
            return Ok(Node::Function(
                Box::new(identifier),
                arguments,
                Box::new(body),
                start,
                end,
            ));
        }
        let object = self.parse_expression()?;
        if !matches!(object, Node::Identifier(_, _, _)) {
            let (start, end) = object.info();
            return Err(ParseError::UnexpectedEndOfInput(error(
                &self.expression,
                start,
                end,
                "first argument in method must be an object.".to_string(),
            )));
        }
        arguments.push(object.clone());
        while self.optional(&[")"]).is_none() {
            self.consume(&[","])?;
            arguments.push(self.parse_expression()?);
        }
        self.consume(&[")"])?;
        let body = self.parse_block()?;
        let (_, end) = self.get_info();
        Ok(Node::Function(
            Box::new(identifier),
            arguments,
            Box::new(body),
            start,
            end,
        ))
    }

    fn parse_class(&mut self) -> Result<Node, ParseError> {
        let (start, _) = self.get_info();
        self.advance();
        let identifier = self.parse_factor()?;
        if !identifier.value().chars().next().unwrap().is_uppercase() {
            let (_, end) = self.get_info();
            let value = identifier.value();
            let mut chars = value.chars();
            let try_this = if chars.clone().all(|c| c.is_alphabetic()) {
                format!(
                    " try '{}'.",
                    chars.next().unwrap().to_uppercase().to_string() + chars.as_str()
                )
            } else {
                "".to_string()
            };
            return Err(ParseError::UnexpectedToken(error(
                &self.expression,
                start,
                end,
                format!("name of class must start with uppercase.{try_this}"),
            )));
        }
        self.consume(&["{"])?;
        let mut fields = Vec::new();
        while self.optional(&["}"]).is_none() {
            let field = self.parse_factor()?;
            match field {
                Node::Identifier(_, _, _) => fields.push(field),
                _ => {
                    let (start, end) = field.info();
                    return Err(ParseError::UnexpectedToken(error(
                        &self.expression,
                        start,
                        end,
                        format!("'{}' can not be attribute.", field.value()),
                    )));
                }
            };
            if self.optional(&["}"]).is_some() {
                break;
            }
            self.consume(&[","])?;
        }
        let (_, end) = self.get_info();
        self.consume(&["}"])?;
        Ok(Node::Class(Box::new(identifier), fields, start, end))
    }

    fn parse_methods(&mut self) -> Result<Node, ParseError> {
        let (start, _) = self.get_info();
        self.advance();
        self.consume(&["for"])?;
        let class_name = self.parse_factor()?;
        self.consume(&["{"])?;
        let mut methods = Vec::new();
        while self.optional(&["}"]).is_none() {
            methods.push(self.parse_function()?)
        }
        self.consume(&["}"])?;
        let (_, end) = self.get_info();
        Ok(Node::Methods(Box::new(class_name), methods, start, end))
    }

    fn parse_for(&mut self) -> Result<Node, ParseError> {
        let (start, _) = self.get_info();
        let mut variables = Vec::new();
        self.advance();
        variables.push(self.parse_factor()?);
        while self.optional(&[","]).is_some() {
            self.consume(&[","])?;
            variables.push(self.parse_factor()?);
        }
        self.consume(&["in"])?;
        let iterable = self.parse_assignment()?;
        let body = self.parse_block()?;
        let (_, end) = self.get_info();
        Ok(Node::For(
            variables,
            Box::new(iterable),
            Box::new(body),
            start,
            end,
        ))
    }

    fn parse_block(&mut self) -> Result<Node, ParseError> {
        let (start, _) = self.get_info();
        self.consume(&["{"])?;
        let mut nodes = Vec::new();
        while self.optional(&["}"]).is_none() {
            nodes.push(self.parse_statement()?);
        }
        self.consume(&["}"])?;
        Ok(Node::Block(nodes, start, self.get_info().1))
    }

    pub(crate) fn parse_statement(&mut self) -> Result<Node, ParseError> {
        match &self.current() {
            Some(Token::If(_, _)) => self.parse_if(),
            Some(Token::While(_, _)) => self.parse_while(),
            Some(Token::Loop(_, _)) => self.parse_loop(),
            Some(Token::Break(start, end)) => {
                let (start, end) = (*start, *end);
                self.advance();
                if self.optional(&["}"]).is_some() {
                    Ok(Node::Break(None, start, end))
                } else {
                    let expression = self.parse_expression()?;
                    Ok(Node::Break(Some(Box::new(expression)), start, end))
                }
            }
            Some(Token::Continue(start, end)) => {
                let (start, end) = (*start, *end);
                self.advance();
                Ok(Node::Continue(start, end))
            }
            Some(Token::Function(_, _)) => {
                self.advance();
                self.parse_function()
            }
            Some(Token::Return(start, end)) => {
                let (start, end) = (*start, *end);
                self.advance();
                if self.optional(&["}"]).is_some() {
                    Ok(Node::Return(None, start, end))
                } else {
                    let expression = self.parse_expression()?;
                    Ok(Node::Return(Some(Box::new(expression)), start, end))
                }
            }
            Some(Token::Class(_, _)) => self.parse_class(),
            Some(Token::Methods(_, _)) => self.parse_methods(),
            Some(Token::For(_, _)) => self.parse_for(),
            _ => self.parse_assignment(),
        }
    }
}
