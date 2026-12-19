use crate::errors::{InterpretError, error};
use crate::flow::Value;
use std::collections::HashMap;

pub fn plus(
    a: Value,
    b: Value,
    start: usize,
    end: usize,
    expression: &str,
) -> Result<Value, InterpretError> {
    match (&a, &b) {
        (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),
        (Value::String(a), Value::String(b)) => Ok(Value::String(a.to_owned() + b)),
        _ => Err(InterpretError::InvalidType(error(
            expression,
            start,
            end,
            format!("expected {}, got {}.", a.type_name(), b.type_name()),
        ))),
    }
}

pub fn minus(a: f64, b: f64) -> f64 {
    a - b
}

pub fn multiply(a: f64, b: f64) -> f64 {
    a * b
}

pub fn divide(
    a: f64,
    b: f64,
    start: usize,
    end: usize,
    expression: &str,
) -> Result<f64, InterpretError> {
    if b == 0.0 {
        return Err(InterpretError::DivisionByZero(error(
            expression,
            start,
            end,
            String::from("division by zero."),
        )));
    };
    Ok(a / b)
}

pub fn modulo(
    a: f64,
    b: f64,
    start: usize,
    end: usize,
    expression: &str,
) -> Result<f64, InterpretError> {
    if b == 0.0 {
        return Err(InterpretError::DivisionByZero(error(
            expression,
            start,
            end,
            String::from("division by zero."),
        )));
    };
    Ok(a % b)
}

pub fn unary_minus(a: f64) -> f64 {
    -a
}

pub fn greater(a: f64, b: f64) -> bool {
    a > b
}

pub fn less(a: f64, b: f64) -> bool {
    a < b
}

pub fn equal(
    a: Value,
    b: Value,
    start: usize,
    end: usize,
    expression: &str,
) -> Result<bool, InterpretError> {
    match (&a, &b) {
        (Value::Number(a), Value::Number(b)) => Ok(a == b),
        (Value::String(a), Value::String(b)) => Ok(a == b),
        (Value::Bool(a), Value::Bool(b)) => Ok(a == b),
        (Value::Object(a), Value::Object(b)) => Ok(a == b),
        (Value::List(a), Value::List(b)) => Ok(a == b),
        _ => Err(InterpretError::InvalidType(error(
            expression,
            start,
            end,
            format!("expected {}, got {}.", a.type_name(), b.type_name()),
        ))),
    }
}

pub fn greater_equal(a: f64, b: f64) -> bool {
    a >= b
}

pub fn less_equal(a: f64, b: f64) -> bool {
    a <= b
}

pub fn is_in(
    a: Value,
    b: Value,
    lists: &HashMap<usize, Vec<Value>>,
    start: usize,
    end: usize,
    expression: &str,
) -> Result<bool, InterpretError> {
    match b {
        Value::List(id) => Ok(lists.get(&id).unwrap().contains(&a)),
        Value::String(string) => {
            let a = a.expect_string(expression, start, end)?;
            Ok(string.contains(&a))
        }
        _ => Err(InterpretError::InvalidType(error(
            expression,
            start,
            end,
            format!("{} cannot be in {}", a.type_name(), b.type_name()),
        ))),
    }
}

pub fn range_exclusive(a: f64, b: f64) -> Vec<Value> {
    let mut vec = Vec::new();
    let a = a as isize;
    let b = b as isize;
    if a < b {
        for number in a..b {
            vec.push(Value::Number(number as f64));
        }
        return vec;
    }
    for number in (b + 1)..=a {
        vec.push(Value::Number(number as f64));
    }
    vec.reverse();
    vec
}

pub fn or(a: bool, b: bool) -> bool {
    a || b
}

pub fn and(a: bool, b: bool) -> bool {
    a && b
}
