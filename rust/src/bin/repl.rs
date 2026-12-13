use over::flow::{Flow, Value};
use over::*;
use std::io::{self, Write};
use over::interpreter::core;

fn main() {
    let random = include_str!("/home/renizex/projects/OVER/rust/std/random.over");
    let standard = include_str!("/home/renizex/projects/OVER/rust/std/standard.over");
    let mut expression: String = String::new();
    let mut debug: bool = false;
    println!("OVER\n");
    loop {
        print!("> ");
        io::stdout().flush().unwrap();
        expression.clear();
        if let Err(error) = io::stdin().read_line(&mut expression) {
            println!("your stdin sucks.\ndebug: {:?}", error);
            continue;
        }
        if expression.trim() == "/debug" {
            if !debug {
                println!("debug mode ON\n");
                debug = true;
                continue;
            }
            println!("debug mode OFF\n");
            debug = false;
            continue;
        }
        let expression = random.to_owned() + standard + &*expression;
        let tokens = match lexer::lex(&expression) {
            Ok(tokens) => tokens,
            Err(error) => {
                println!("{error}\n");
                continue;
            }
        };
        if debug {
            println!("\ntokens: {tokens:?}");
        }
        let node = match parser::core::parse(&tokens, &expression) {
            Ok(node) => node,
            Err(error) => {
                println!("{error}\n");
                continue;
            }
        };
        if debug {
            println!("ast: {node:?}");
        }
        let result = match core::interpret(&node, &expression) {
            Ok(result) => result.0,
            Err(error) => {
                println!("{error}\n");
                continue;
            }
        };
        if !matches!(result, Flow::Value(Value::Nothing)) {
            println!("ERROR: try to use print() function to see your output.")
        }
    }
}
