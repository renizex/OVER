
use crate::errors::{LexError, error};
use crate::tokens::Token;
use crate::tokens::Token::{DivideAssign, MultiplyAssign, PlusAssign};
use itertools::Itertools;

pub fn lex(expression: &str) -> Result<Vec<Token>, LexError> {
    let mut tokens = Vec::new();
    let mut characters = expression.chars().enumerate().multipeek();
    while let Some((index, character)) = characters.next() {
        match character {
            '+' => {
                if let Some(&(_, '=')) = characters.peek() {
                    characters.next();
                    tokens.push(PlusAssign(index, index + 2));
                    continue;
                }
                tokens.push(Token::Plus(index, index + 1));
            }
            '-' => {
                if let Some(&(_, '=')) = characters.peek() {
                    characters.next();
                    tokens.push(Token::MinusAssign(index, index + 2));
                    continue;
                }
                tokens.push(Token::Minus(index, index + 1));
            }
            '*' => {
                if let Some(&(_, '=')) = characters.peek() {
                    characters.next();
                    tokens.push(MultiplyAssign(index, index + 2));
                    continue;
                }
                tokens.push(Token::Multiply(index, index + 1));
            }
            '/' => {
                let char = characters.peek();
                if let Some(&(_, '=')) = char {
                    characters.next();
                    tokens.push(DivideAssign(index, index + 2));
                    continue;
                }
                if let Some(&(_, '/')) = char {
                    characters.next();
                    tokens.push(Token::Comment(index, index + 2));
                    continue;
                }
                tokens.push(Token::Divide(index, index + 1));
            }
            '%' => tokens.push(Token::Modulo(index, index + 1)),
            '(' => tokens.push(Token::OpenParenthesis(index, index + 1)),
            ')' => tokens.push(Token::CloseParenthesis(index, index + 1)),
            '{' => tokens.push(Token::OpenBrace(index, index + 1)),
            '}' => tokens.push(Token::CloseBrace(index, index + 1)),
            '[' => tokens.push(Token::OpenBracket(index, index + 1)),
            ']' => tokens.push(Token::CloseBracket(index, index + 1)),
            ',' => tokens.push(Token::Comma(index, index + 1)),
            '.' => {
                if let Some(&(_, '.')) = characters.peek() {
                    characters.next();
                    tokens.push(Token::Range(index, index + 2));
                    continue;
                }
                tokens.push(Token::Dot(index, index + 1))
            }
            ':' => tokens.push(Token::Colon(index, index + 1)),
            '=' => {
                if let Some(&(_, '=')) = characters.peek() {
                    characters.next();
                    tokens.push(Token::Equal(index, index + 2));
                    continue;
                }
                tokens.push(Token::Assign(index, index + 1))
            }
            '>' => {
                if let Some(&(_, '=')) = characters.peek() {
                    characters.next();
                    tokens.push(Token::GreaterEqual(index, index + 2));
                    continue;
                }
                tokens.push(Token::Greater(index, index + 1));
            }
            '<' => {
                if let Some(&(_, '=')) = characters.peek() {
                    characters.next();
                    tokens.push(Token::LessEqual(index, index + 2));
                    continue;
                }
                tokens.push(Token::Less(index, index + 1));
            }
            '!' => {
                if let Some(&(_, '=')) = characters.peek() {
                    characters.next();
                    tokens.push(Token::NotEqual(index, index + 2));
                    continue;
                }
                tokens.push(Token::Not(index, index + 1));
            }
            '&' => {
                if let Some(&(_, '&')) = characters.peek() {
                    characters.next();
                    tokens.push(Token::And(index, index + 2));
                    continue;
                }
                return Err(LexError::UnexpectedSymbol(error(
                    expression,
                    index,
                    index + 1,
                    format!("unexpected '{}'.", character),
                )));
            }
            '|' => {
                if let Some(&(_, '|')) = characters.peek() {
                    characters.next();
                    tokens.push(Token::Or(index, index + 2));
                    continue;
                }
                return Err(LexError::UnexpectedSymbol(error(
                    expression,
                    index,
                    index + 1,
                    format!("unexpected '{}'.", character),
                )));
            }
            character if character.is_whitespace() => continue,
            character if character.is_numeric() => {
                let mut temp = false;
                let mut number = String::new();
                number.push(character);
                while let Some(&(_, character)) = characters.peek() {
                    if character.is_ascii_digit() || character == '.' {
                        if character == '.'
                            && let Some(&(_, '.')) = characters.peek()
                        {
                            let number_f64 = number.parse::<f64>().unwrap();
                            if let Some(&(_, '.')) = characters.peek() {
                                return Err(LexError::UnexpectedSymbol(error(
                                    expression,
                                    index + 3,
                                    index + expression.chars().filter(|&c| c == '.').count() + 1,
                                    String::from(
                                        "try '.' to make float or '..' to make range. '...' or above are not supported.",
                                    ),
                                )));
                            }
                            tokens.push(Token::Number(number_f64, index, index + number.len()));
                            temp = true;
                            break;
                        }
                        number.push(character);
                        characters.next();
                    } else {
                        break;
                    }
                }
                if temp {
                    continue;
                }
                if number.ends_with('.') {
                    return Err(LexError::InvalidNumber(error(
                        expression,
                        index,
                        index + number.len(),
                        format!("unexpected end of number '{number}'."),
                    )));
                }
                let num: f64 = match number.parse() {
                    Ok(number) => number,
                    Err(_) => {
                        return Err(LexError::InvalidNumber(error(
                            expression,
                            index,
                            index + number.len(),
                            format!("unexpected '.' in number '{number}'."),
                        )));
                    }
                };
                tokens.push(Token::Number(num, index, index + number.len()))
            }
            character if character.is_alphanumeric() || character == '_' => {
                let mut variable = String::new();
                variable.push(character);
                while let Some(&(_, character)) = characters.peek() {
                    if character.is_alphanumeric() || character == '_' {
                        variable.push(character);
                        characters.next();
                    } else {
                        break;
                    }
                }
                let length: usize = index + variable.chars().count();
                match variable.as_str() {
                    "if" => tokens.push(Token::If(index, index + 2)),
                    "else" => tokens.push(Token::Else(index, index + 4)),
                    "while" => tokens.push(Token::While(index, index + 5)),
                    "loop" => tokens.push(Token::Loop(index, index + 4)),
                    "break" => tokens.push(Token::Break(index, index + 5)),
                    "true" => tokens.push(Token::Bool(true, index, index + 4)),
                    "false" => tokens.push(Token::Bool(false, index, index + 5)),
                    "continue" => tokens.push(Token::Continue(index, index + 8)),
                    "function" => tokens.push(Token::Function(index, index + 8)),
                    "return" => tokens.push(Token::Return(index, index + 6)),
                    "class" => tokens.push(Token::Class(index, index + 5)),
                    "nothing" => tokens.push(Token::Nothing(index, index + 7)),
                    "methods" => tokens.push(Token::Methods(index, index + 7)),
                    "for" => tokens.push(Token::For(index, index + 3)),
                    "in" => tokens.push(Token::In(index, index + 2)),
                    _ => tokens.push(Token::Identifier(variable, index, length)),
                }
            }
            character if character == '"' => {
                let mut string = String::new();
                string.push(character);
                if let Some((_, character)) = characters.next() {
                    string.push(character);
                    if character == '"' {
                        string.pop();
                        string.remove(0);
                        tokens.push(Token::String(string, index, index + 2));
                        continue;
                    }
                }
                while let Some(&(_, character)) = characters.peek() {
                    if character != '"' {
                        string.push(character);
                        characters.next();
                    } else {
                        string.push('"');
                        characters.next();
                        break;
                    }
                }
                let (start, end) = (index, index + string.chars().count());
                if string.ends_with('"') && string.starts_with('"') && string.len() > 1{
                    string.pop();
                    string.remove(0);
                } else {
                    return Err(LexError::InvalidString(error(
                        expression,
                        start,
                        end,
                        String::from("invalid string. forgot '\"' at the end?"),
                    )));
                }
                tokens.push(Token::String(string, start, end))
            }
            _ => {
                return Err(LexError::UnknownSymbol(error(
                    expression,
                    index,
                    index + 1,
                    format!("'{character}' is invalid."),
                )));
            }
        }
    }
    Ok(tokens)
}
