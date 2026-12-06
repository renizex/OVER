use over::flow::{Flow, Value};
use over::{interpreter, lexer, parser};

fn main() {
    let random = include_str!("/home/renizex/projects/OVER/rust/std/random.over");
    let standard = include_str!("/home/renizex/projects/OVER/rust/std/standard.over");
    let path: String = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("ERROR: path is invalid.");
            return;
        }
    };
    let expression = match std::fs::read_to_string(path) {
        Ok(expression) => expression,
        Err(_) => {
            println!("ERROR: failed to read.");
            return;
        }
    };
    let expression = standard.to_owned() + random + &expression;
    let tokens = match lexer::lex(&expression) {
        Ok(tokens) => tokens,
        Err(error) => {
            println!("{error}\n");
            return;
        }
    };
    let node = match parser::parse(&tokens, &expression) {
        Ok(node) => node,
        Err(error) => {
            println!("{error}\n");
            return;
        }
    };
    let result = match interpreter::interpret(&node, &expression) {
        Ok(result) => result,
        Err(error) => {
            println!("{error}\n");
            return;
        }
    };
    if !matches!(result, Flow::Value(Value::Nothing)) {
        println!("ERROR: try to use print() function to see your output.")
    }
}
