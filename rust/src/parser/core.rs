use crate::errors::{error, ErrorDiagnostics, ParseError};
use crate::nodes::Node;
use crate::tokens::Token;
use std::fmt::Write as FmtWrite;

pub struct Parser {
    tokens: Vec<Token>,
    pub(crate) current_index: usize,
    pub(crate) expression: String,
}

pub fn parse(tokens: &[Token], expression: &str) -> Result<Node, ParseError> {
    let mut nodes = Vec::new();
    let mut parser = Parser {
        current_index: 0,
        tokens: tokens.to_owned(),
        expression: expression.to_string(),
    };

    while parser.current_index < parser.tokens.len() {
        nodes.push(parser.parse_comment()?)
    }
    if nodes.is_empty() {
        let error = ErrorDiagnostics{
            message: String::from("ERROR: empty input."),
            raw: String::from("всем привет ребята"),
            source: String::from("всем привет ребята"),
            start: 0,
            end: 0,
            
        };
        return Err(ParseError::UnexpectedEndOfInput(error))
    }
    let (start, end) = nodes.last().unwrap().info();
    Ok(Node::Block(nodes, start, end))
}

impl Parser {
    pub(crate) fn current(&self) -> Option<&Token> {
        self.tokens.get(self.current_index)
    }

    pub(crate) fn get_info(&self) -> (usize, usize) {
        match self.current() {
            Some(some) => some.info(),
            None => self.tokens.get(self.current_index - 1).unwrap().info(),
        }
    }

    pub(crate) fn advance(&mut self) {
        self.current_index += 1
    }

    pub(crate) fn optional(&mut self, expected: &[&str]) -> Option<Token> {
        if let Some(token) = self.current()
            && expected.contains(&&*token.value())
        {
            return Some(token.clone());
        }
        None
    }

    pub(crate) fn consume(&mut self, expected: &[&str]) -> Result<Token, ParseError> {
        let mut display = String::new();
        for char in expected {
            write!(display, "'{char}', ").unwrap();
        }
        if let Some(token) = self.current().cloned() {
            let value = token.value();
            if expected.contains(&&*value) {
                self.advance();
                Ok(token)
            } else {
                let value = token.value();
                let (start, end) = token.info();
                Err(ParseError::UnexpectedToken(error(
                    &self.expression,
                    start,
                    end,
                    format!("expected {display}got '{value}'."),
                )))
            }
        } else {
            Err(ParseError::UnexpectedEndOfInput(error(
                &self.expression,
                self.expression.chars().count() - 1,
                self.expression.chars().count(),
                format!("expected {display}got end of input."),
            )))
        }
    }

    pub fn parse_comment(&mut self) -> Result<Node, ParseError> {
        if self.optional(&["//"]).is_some() {
            let (start, end) = self.current().unwrap().info();
            self.advance();
            while self.optional(&["//"]).is_none() {
                self.advance();
                if self.current_index > self.expression.len() {
                    return Err(ParseError::UnexpectedEndOfInput(error(&self.expression, start, end, "forgot to end comment section?".to_string())))//
                }
            }
            self.consume(&["//"])?;
            if self.current().is_none() {
                return Ok(Node::Nothing(0, 0))
            }
        }
        self.parse_statement()
    }

    pub(crate) fn parse_unary(&mut self) -> Result<Node, ParseError> {
        if let Some(operator) = self.optional(&["-", "!"]) {
            let (start, _) = self.get_info();
            self.advance();
            let expression = self.parse_unary()?;
            let (_, end) = self.get_info();
            if matches!(operator, Token::Not(_, _)) {
                return Ok(Node::Not(Box::new(expression), start, end));
            }
            return Ok(Node::UnaryMinus(Box::new(expression), start, end));
        }
        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> Result<Node, ParseError> {
        let mut prefix = self.parse_factor()?;
        while let Some(postfix) = self.optional(&["[", ".", ":", "(", "{"]) {
            let (start, _) = self.get_info();
            if postfix.value() == "[" {
                self.advance();
                let index = self.parse_expression()?;
                self.consume(&["]"])?;
                let (_, end) = self.get_info();
                prefix = Node::Index(Box::new(prefix.clone()), Box::new(index), start, end);
            } else if postfix.value() == "(" {
                self.advance();
                let mut arguments = Vec::new();
                if self.optional(&[")"]).is_some() {
                    self.advance();
                    let (_, end) = self.get_info();
                    return Ok(Node::FunctionCall(Box::new(prefix), arguments, start, end));
                }
                arguments.push(self.parse_assignment()?);
                while self.optional(&[","]).is_some() {
                    self.advance();
                    arguments.push(self.parse_assignment()?);
                }
                self.consume(&[")"])?;
                let (_, end) = self.get_info();
                return Ok(Node::FunctionCall(Box::new(prefix), arguments, start, end));
            } else if postfix.value() == "{" {
                if !matches!(prefix.clone(), Node::Identifier(identifier, _, _) if identifier.chars().next().unwrap().is_uppercase()) {return Ok(prefix)}
                self.advance();
                let mut fields = Vec::new();
                while self.optional(&["}"]).is_none() {
                    fields.push(self.parse_expression()?);
                    if self.optional(&["}"]).is_some() {
                        break;
                    }
                    println!("{:?}", fields);
                    self.consume(&[","])?;
                }
                self.consume(&["}"])?;
                let (_, end) = self.get_info();
                prefix = Node::ClassCall(Box::new(prefix), fields, start, end)
            } else if self.optional(&["."]).is_some() {
                self.advance();
                let postfix = self.parse_factor()?;
                let (_, end) = self.get_info();
                if self.optional(&["("]).is_some() {
                    return Err(ParseError::UnexpectedToken(error(
                        &self.expression,
                        start - 1,
                        end,
                        String::from("incorrect method call. use ':' instead of '.'."),
                    )));
                }
                prefix = Node::AttributeCall(Box::new(prefix), Box::new(postfix), start, end);
            } else if self.optional(&[":"]).is_some() {
                let mut arguments = vec![prefix.clone()];
                let (start, _) = self.get_info();
                while self.optional(&[":"]).is_some() {
                    self.advance();
                    arguments.push(self.parse_factor()?);
                }
                let identifier = arguments.pop().unwrap();
                if self.optional(&["("]).is_some() {
                    self.advance();
                    if self.optional(&[")"]).is_some() {
                        let (_, end) = self.get_info();
                        self.advance();
                        return Ok(Node::FunctionCall(
                            Box::new(identifier),
                            arguments,
                            start,
                            end,
                        ));
                    }
                    arguments.push(self.parse_assignment()?);
                    while self.optional(&[","]).is_some() {
                        self.consume(&[","])?;
                        arguments.push(self.parse_assignment()?);
                    }
                    let (_, end) = self.get_info();
                    self.consume(&[")"])?;
                    return Ok(Node::FunctionCall(
                        Box::new(identifier),
                        arguments,
                        start,
                        end,
                    ));
                }
            }
        }
        Ok(prefix)
    }

    pub(crate) fn parse_factor(&mut self) -> Result<Node, ParseError> {
        if let Some(token) = self.current() {
            match token {
                Token::Number(token, start, end) => {
                    let node = Ok(Node::Number(*token, *start, *end));
                    self.advance();
                    node
                }
                Token::Identifier(token, start, end) => {
                    let node = Ok(Node::Identifier(token.clone(), *start, *end));
                    self.advance();
                    node
                }
                Token::String(value, start, end) => {
                    let (value, start, end) = (value.clone(), *start, *end);
                    self.advance();
                    Ok(Node::String(value, start, end))
                }
                Token::OpenBracket(start, _) => {
                    let start = *start;
                    let mut list = Vec::new();
                    self.advance();
                    if self.optional(&["]"]).is_some() {
                        self.advance();
                        return Ok(Node::List(list, start, start + 1));
                    }
                    list.push(self.parse_factor()?);
                    while self.optional(&[","]).is_some() {
                        self.advance();
                        list.push(self.parse_factor()?)
                    }
                    let (_, end) = self.get_info();
                    self.consume(&["]"])?;
                    Ok(Node::List(list, start, end))
                }
                Token::OpenBrace(start, end) => {
                    let start = *start;
                    let end = *end;
                    let mut dict = Vec::new();
                    self.advance();
                    if self.optional(&["}"]).is_some() {
                        self.advance();
                        return Ok(Node::Dict(dict, start, end));
                    }
                    while self.optional(&["}"]).is_none() {
                        let key = self.parse_factor()?;
                        self.consume(&[":"])?;
                        let value = self.parse_expression()?;
                        dict.push((key, value));
                        if self.optional(&["}"]).is_some() {
                            break;
                        }
                        self.consume(&[","])?;
                    }
                    self.consume(&["}"])?;
                    let (_, end) = self.get_info();
                    Ok(Node::Dict(dict, start, end))
                }
                Token::Bool(bool, start, end) => {
                    let (bool, start, end) = (*bool, *start, *end);
                    self.advance();
                    Ok(Node::Bool(bool, start, end))
                }
                Token::Nothing(start, end) => {
                    let (start, end) = (*start, *end);
                    self.advance();
                    Ok(Node::Nothing(start, end))
                }
                Token::OpenParenthesis(_, _) => {
                    self.advance();
                    let expression = self.parse_assignment()?;
                    self.consume(&[")"])?;
                    Ok(expression)
                }
                _ => {
                    let (value, (start, end)) = (token.value(), token.info());
                    Err(ParseError::UnexpectedToken(error(
                        &self.expression,
                        start,
                        end,
                        format!("unexpected '{value}'."),
                    )))
                }
            }
        } else {
            {
                let (start, end) = self.get_info();
                Err(ParseError::UnexpectedToken(error(
                    &self.expression,
                    start,
                    end,
                    String::from("expected expression, got nothing."),
                )))
            }
        }
    }
}
