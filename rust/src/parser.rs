use crate::errors::{ParseError, error};
use crate::nodes::Node;
use crate::tokens::Token;
use std::fmt::Write as FmtWrite;
use crate::tokens::Token::{Divide, MultiplyAssign, Plus, PlusAssign};

struct Parser {
    tokens: Vec<Token>,
    current_index: usize,
    expression: String,
}

pub fn parse(tokens: &[Token], expression: &str) -> Result<Node, ParseError> {
    let mut nodes = Vec::<Node>::new();
    let mut parser = Parser {
        current_index: 0,
        tokens: tokens.to_owned(),
        expression: expression.to_string(),
    };

    while parser.current_index < parser.tokens.len() {
        nodes.push(parser.parse_statement()?)
    }
    if nodes.is_empty() {
        return Err(ParseError::UnexpectedEndOfInput(String::from(
            "ERROR: empty input.",
        )));
    }
    let (start, end) = nodes.last().unwrap().info();
    Ok(Node::Block(nodes, start, end))
}

impl Parser {
    fn current(&self) -> Option<&Token> {
        self.tokens.get(self.current_index)
    }

    fn get_end(&self) -> usize {
        let (_, end) = match self.current() {
            Some(some) => some.info(),
            None => self.tokens.get(self.current_index - 1).unwrap().info(),
        };
        end
    }

    fn advance(&mut self) {
        self.current_index += 1
    }

    fn optional(&mut self, expected: &[&str]) -> Option<Token> {
        if let Some(token) = self.current()
            && expected.contains(&&*token.value())
        {
            return Some(token.clone());
        }
        None
    }

    fn consume(&mut self, expected: &[&str]) -> Result<Token, ParseError> {
        let mut display: String = String::new();
        for char in expected {
            write!(display, "'{char}', ").unwrap();
        }
        if let Some(token) = self.current().cloned() {
            let value: String = match token {
                Token::Number(value, start, end) => {
                    return Err(ParseError::UnexpectedToken(error(
                        &self.expression,
                        start,
                        end,
                        format!("unexpected number '{value}'."),
                    )));
                }
                Token::Identifier(value, start, end) => {
                    return Err(ParseError::UnexpectedToken(error(
                        &self.expression,
                        start,
                        end,
                        format!("unexpected identifier '{value}'"),
                    )));
                }
                _ => token.value(),
            };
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
                self.expression.chars().count() - 2,
                self.expression.chars().count() - 1,
                format!("expected {display}got end of input."),
            )))
        }
    }

    fn parse_if(&mut self) -> Result<Node, ParseError> {
        let (start, end) = self.current().unwrap().info();
        self.advance();
        if self.current().is_none() {
            return Err(ParseError::UnexpectedEndOfInput(error(
                &self.expression,
                start,
                end + 1,
                String::from("expected expression, got nothing.\n    try: if 10 > 5 {10 * 5}"),
            )));
        }
        let condition: Node = self.parse_statement()?;
        let body: Node = self.parse_block()?;
        if self.optional(&["else"]).is_some() {
            self.advance();
            let elsebody = if self.optional(&["if"]).is_some() {self.parse_if()?} else {self.parse_block()?};
            let end = self.get_end();
            return Ok(Node::If(
                Box::new(condition),
                Box::new(body),
                Some(Box::new(elsebody)),
                start,
                end,
            ));
        }
        let end = self.get_end();
        Ok(Node::If(
            Box::new(condition),
            Box::new(body),
            None,
            start,
            end,
        ))
    }

    fn parse_while(&mut self) -> Result<Node, ParseError> {
        let (start, _) = self.current().unwrap().info();
        self.advance();
        if self.current().is_none() {
            return Err(ParseError::UnexpectedEndOfInput(error(
                &self.expression,
                start,
                self.current_index + 5,
                String::from(
                    "expected expression, got nothing.\n    try: x = 5 while x < 100 {x = x + 5} print(x)",
                ),
            )));
        }
        let condition: Node = self.parse_statement()?;
        let body: Node = self.parse_block()?;
        if self.optional(&["else"]).is_some() {
            self.advance();
            let elsebody = self.parse_block()?;
            let end = self.get_end();
            return Ok(Node::While(
                Box::new(condition),
                Box::new(body),
                Some(Box::new(elsebody)),
                start,
                end,
            ));
        }
        let end = self.get_end();
        Ok(Node::While(
            Box::new(condition),
            Box::new(body),
            None,
            start,
            end,
        ))
    }

    fn parse_loop(&mut self) -> Result<Node, ParseError> {
        let (start, _) = self.current().unwrap().info();
        self.advance();
        let body = self.parse_block()?;
        let end = self.get_end();
        Ok(Node::Loop(Box::new(body), start, end))
    }

    fn parse_function(&mut self) -> Result<Node, ParseError> {
        let start = self.get_end();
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
            let end = self.current_index;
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
        let end = self.current_index;
        Ok(Node::Function(
            Box::new(identifier),
            arguments,
            Box::new(body),
            start,
            end,
        ))
    }

    fn parse_class(&mut self) -> Result<Node, ParseError> {
        let (start, _) = self.current().unwrap().info();
        self.advance();
        let identifier = self.parse_factor()?;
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
        }
        if self.optional(&["}"]).is_none() {
            self.consume(&["}"])?;
        }
        let (_, end) = self.current().unwrap().info();
        self.consume(&["}"])?;
        Ok(Node::Class(Box::new(identifier), fields, start, end))
    }

    fn parse_methods(&mut self) -> Result<Node, ParseError> {
        let (start, _) = self.current().unwrap().info();
        self.advance();
        self.consume(&["for"])?;
        let class_name = self.parse_factor()?;
        self.consume(&["{"])?;
        let mut methods = Vec::new();
        while self.optional(&["}"]).is_none() {
            methods.push(self.parse_function()?)
        }
        self.consume(&["}"])?;
        let end = self.get_end();
        Ok(Node::Methods(Box::new(class_name), methods, start, end))
    }

    fn parse_for(&mut self) -> Result<Node, ParseError> {
        let (start, _) = self.current().unwrap().info();
        self.advance();
        let variable = self.parse_factor()?;
        self.consume(&["in"])?;
        let iterable = self.parse_assignment()?;
        let body = self.parse_block()?;
        let end = self.get_end();
        Ok(Node::For(Box::new(variable), Box::new(iterable), Box::new(body), start, end))
    }

    fn parse_block(&mut self) -> Result<Node, ParseError> {
        self.consume(&["{"])?;
        let start = self.current_index;
        let mut nodes = Vec::new();
        while self.optional(&["}"]).is_none() {
            nodes.push(self.parse_statement()?);
        }
        self.consume(&["}"])?;
        Ok(Node::Block(nodes, start, self.current_index))
    }

    fn parse_statement(&mut self) -> Result<Node, ParseError> {
        match &self.current() {
            Some(Token::If(_, _)) => self.parse_if(),
            Some(Token::While(_, _)) => self.parse_while(),
            Some(Token::Loop(_, _)) => self.parse_loop(),
            Some(Token::Break(start, end)) => {
                let (start, end) = (*start, *end);
                self.advance();
                Ok(Node::Break(start, end))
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

    fn parse_assignment(&mut self) -> Result<Node, ParseError> {
        let mut left = self.parse_and_or()?;
        if let Some(operator) = self.optional(&["=", "+=", "-=", "*=", "/="]) {
            let (start, _) = left.info();
            self.advance();
            let right = self.parse_and_or()?;
            let variable = match left {
                Node::AttributeCall(_, _, _, _) | Node::Identifier(_, _, _) | Node::Index(_, _, _, _)=> left,
                _ => {
                    let value = left.value();
                    let (start, end) = left.info();
                    Err(ParseError::UnexpectedToken(error(
                        &self.expression,
                        start,
                        end,
                        format!("expected identifier, got '{value}'."),
                    )))
                }?,
            };
            let (_, end) = right.info();
            if matches!(operator, Token::Assign(_, _)) {
                left = Node::Assignment(Box::new(variable), Box::new(right), start, end);
            }
            else {
                match operator {
                    PlusAssign(op_start, op_end) => left = Node::Assignment(Box::new(variable.clone()), Box::new(Node::Binary(Box::new(variable), Plus(op_start, op_end), Box::new(right))), start, end),
                    Token::MinusAssign(op_start, op_end) => left = Node::Assignment(Box::new(variable.clone()), Box::new(Node::Binary(Box::new(variable), Token::Minus(op_start, op_end), Box::new(right))), start, end),
                    MultiplyAssign(op_start, op_end) => left = Node::Assignment(Box::new(variable.clone()), Box::new(Node::Binary(Box::new(variable), Token::Multiply(op_start, op_end), Box::new(right))), start, end),
                    Token::DivideAssign(op_start, op_end) => left = Node::Assignment(Box::new(variable.clone()), Box::new(Node::Binary(Box::new(variable), Divide(op_start, op_end), Box::new(right))), start, end),
                    _ => unreachable!(),
                }
            }
        }
        Ok(left)
    }

    fn parse_and_or(&mut self) -> Result<Node, ParseError> {
        let mut left = self.parse_comparison()?;
        while let Some(operator) = self.optional(&["&&", "||"]) {
            self.advance();
            let right = self.parse_comparison()?;
            left = Node::Binary(Box::new(left), operator, Box::new(right));
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Node, ParseError> {
        let mut left = self.parse_not()?;
        while let Some(operator) = self.optional(&[">", "<", "==", ">=", "<=", "!=", "in"]) {
            self.advance();
            let right = self.parse_not()?;
            left = Node::Binary(Box::new(left), operator, Box::new(right));
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> Result<Node, ParseError> {
        if self.optional(&["!"]).is_some() {
            let start = self.current().unwrap().info().0;
            self.advance();
            let right = self.parse_range()?;
            let end = self.get_end();
            return Ok(Node::Not(Box::new(right), start, end));
        }
        self.parse_range()
    }

    fn parse_range(&mut self) -> Result<Node, ParseError> {
        let mut left = self.parse_expression()?;
        if let Some(operator) = self.optional(&[".."]) {
            self.advance();
            let right = self.parse_expression()?;
            left = Node::Binary(Box::new(left), operator, Box::new(right));
        }
        Ok(left)
    }

    fn parse_expression(&mut self) -> Result<Node, ParseError> {
        let mut left: Node = self.parse_term()?;
        while let Some(operator) = self.optional(&["+", "-"]) {
            self.advance();
            let right: Node = self.parse_term()?;
            left = Node::Binary(Box::new(left), operator, Box::new(right));
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Node, ParseError> {
        let mut left: Node = self.parse_unary()?;
        while let Some(operator) = self.optional(&["*", "/", "%"]) {
            self.advance();
            let right: Node = self.parse_unary()?;
            left = Node::Binary(Box::new(left), operator, Box::new(right));
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Node, ParseError> {
        if self.optional(&["-"]).is_some() {
            self.advance();
            let expression: Node = self.parse_unary()?;
            return Ok(Node::UnaryMinus(Box::new(expression)));
        }
        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> Result<Node, ParseError> {
        let mut prefix: Node = self.parse_factor()?;
        while let Some(postfix) = self.optional(&["[", ".", "(", "{"]) {
            let (start, _) = self.current().unwrap().info();
            if postfix.value() == "[" {
                self.advance();
                let index = self.parse_expression()?;
                if !self.optional(&["]"]).is_some() {
                    self.consume(&["]"])?;
                }
                let (_, end) = self.current().unwrap().info();
                self.consume(&["]"])?;
                prefix = Node::Index(Box::new(prefix.clone()), Box::new(index), start, end);
            } else if postfix.value() == "(" {
                self.advance();
                let mut arguments = Vec::new();
                if self.optional(&[")"]).is_some() {
                    let (_, end) = self.current().unwrap().info();
                    self.advance();
                    return Ok(Node::FunctionCall(Box::new(prefix), arguments, start, end));
                }
                arguments.push(self.parse_assignment()?);
                while self.optional(&[","]).is_some() {
                    self.advance();
                    arguments.push(self.parse_assignment()?);
                }
                if !self.optional(&[")"]).is_some() {
                    self.consume(&[")"])?;
                }
                let (_, end) = self.current().unwrap().info();
                self.consume(&[")"])?;
                return Ok(Node::FunctionCall(Box::new(prefix), arguments, start, end));
            } else if postfix.value() == "{" {
                if !matches!(prefix.clone(), Node::Identifier(identifier, _, _) if identifier.chars().next().unwrap().is_uppercase())
                {
                    return Ok(prefix);
                }
                self.advance();
                let mut fields = Vec::new();
                while self.optional(&["}"]).is_none() {
                    fields.push(self.parse_expression()?);
                }
                if self.optional(&["}"]).is_none() {
                    self.consume(&["}"])?;
                }
                let (_, end) = self.current().unwrap().info();
                self.consume(&["}"])?;
                prefix = Node::ClassCall(Box::new(prefix), fields, start, end)
            }
            while self.optional(&["."]).is_some() {
                self.advance();
                let mut object = Vec::new();
                let postfix = self.parse_factor()?;
                if self.optional(&["("]).is_some() {
                    self.advance();
                    let mut arguments = Vec::new();
                    if self.optional(&[")"]).is_some() {
                        let (_, end) = self.current().unwrap().info();
                        self.advance();
                        return Ok(Node::FunctionCall(
                            Box::new(postfix),
                            vec![prefix],
                            start,
                            end,
                        ));
                    }
                    arguments.push(self.parse_assignment()?);
                    while self.optional(&[","]).is_some() {
                        self.advance();
                        arguments.push(self.parse_assignment()?);
                    }
                    if !self.optional(&[")"]).is_some() {
                        self.consume(&[")"])?;
                    }
                    let (_, end) = self.current().unwrap().info();
                    self.consume(&[")"])?;
                    object.push(prefix.clone());
                    for _ in 0..arguments.len() {
                        object.push(arguments[arguments.len() - 1].clone());
                    }
                    prefix = Node::FunctionCall(Box::new(postfix), object, start, end)
                } else {
                    let end = self.get_end();
                    prefix = Node::AttributeCall(Box::new(prefix), Box::new(postfix), start, end);
                }
            }
        }
        Ok(prefix)
    }

    fn parse_factor(&mut self) -> Result<Node, ParseError> {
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
                    let (_, end) = self.current().unwrap().info();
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
                        if self.optional(&["}"]).is_some() {break}
                        self.consume(&[","])?;
                    }
                    self.consume(&["}"])?;
                    let end = self.get_end();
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
                let (start, end) = self.tokens.get(self.current_index - 1).unwrap().info();
                Err(ParseError::UnexpectedToken(error(
                    &self.expression,
                    start + 1,
                    end + 1,
                    String::from("expected expression, got nothing."),
                )))
            }
        }
    }
}
