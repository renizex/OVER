use std::fmt;

#[derive(Debug, Eq, Hash, PartialEq)]
pub enum InterpretError {
    InvalidVariable(String),
    InvalidOperator(String),
    DivisionByZero(String),
    UnexpectedValue(String),
    ExecutionLimit(String),
    InvalidType(String),
    InvalidCall(String),
}

impl fmt::Display for InterpretError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let error = match self {
            InterpretError::InvalidVariable(msg) => msg,
            InterpretError::InvalidOperator(msg) => msg,
            InterpretError::DivisionByZero(msg) => msg,
            InterpretError::UnexpectedValue(msg) => msg,
            InterpretError::ExecutionLimit(msg) => msg,
            InterpretError::InvalidType(msg) => msg,
            InterpretError::InvalidCall(msg) => msg,
        };
        write!(f, "{error}")
    }
}

#[derive(Debug)]
pub enum ParseError {
    UnexpectedToken(String),
    UnexpectedEndOfInput(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let error = match self {
            ParseError::UnexpectedToken(msg) => msg,
            ParseError::UnexpectedEndOfInput(msg) => msg,
        };
        write!(f, "{error}")
    }
}

#[derive(Debug)]
pub enum LexError {
    UnexpectedSymbol(String),
    UnknownSymbol(String),
    InvalidNumber(String),
    InvalidString(String),
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let error = match self {
            LexError::UnexpectedSymbol(msg) => msg,
            LexError::UnknownSymbol(msg) => msg,
            LexError::InvalidNumber(msg) => msg,
            LexError::InvalidString(msg) => msg,
        };
        write!(f, "{error}")
    }
}

pub fn error(expression: &str, start: usize, end: usize, msg: String) -> String {
    let mut prev = String::new();
    let mut chars: Vec<char> = expression.chars().collect();
    chars.push(' ');
    let start = start.min(chars.len());
    let end = end.clamp(start, chars.len());
    let line_number = if chars[..start].iter().filter(|&c| *c == '\n').count() > 100 {
        chars[..start].iter().filter(|&c| *c == '\n').count() - 100
    } else {
        1
    };
    let mut line_start = start;
    let mut line_end = end;
    while line_start > 0 && chars[line_start - 1] != '\n' {
        line_start -= 1;
    }
    while line_end + 1 < chars.len() && chars[line_end + 1] != '\n' {
        line_end += 1;
    }
    if line_number > 1 {
        prev = format!(
            "\n    {} | {}",
            line_number - 1,
            create_line(line_start - 1, line_start - 1, &chars)
        );
    }
    let column_start = start - line_start + 1;
    let column_end = end - line_start;
    let column = if column_start == column_end {
        format!("column {}", column_start)
    } else {
        format!("columns {}..{}", column_start, column_end)
    };
    let line: String = chars[line_start..=line_end].iter().collect();
    let line = line.replace("\n", "").replace("\r", "").replace('\t', " ");
    let pointer = " ".repeat(start - line_start + 3 + line_number.to_string().len())
        + &"^".repeat((end - start).max(1));
    format!(
        "\
        ERROR: {msg} at line {line_number}, {column}{prev}\
        \n    {line_number} | {line}\
        \n    {pointer}"
    )
}

fn create_line(start: usize, end: usize, chars: &[char]) -> String {
    let mut line_start = start;
    let mut line_end = end;
    while line_start > 0 && chars[line_start - 1] != '\n' {
        line_start -= 1;
    }
    while line_end < chars.len() && chars[line_end] != '\n' {
        line_end += 1;
    }
    let line: String = chars[line_start..=line_end].iter().collect();
    line.replace("\n", "").replace("\r", "").replace('\t', " ")
}
