use crate::errors::{InterpretError, error};
use crate::flow::Value::Nothing;
use crate::flow::{Flow, Value};
use crate::nodes::{Node};
use crate::operations::*;
use crate::tokens::Token;
use std::collections::HashMap;
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};
use itertools::enumerate;

pub fn interpret(node: &Node, expression: &str) -> Result<Flow, InterpretError> {
    let mut interpret = Interpret {
        variables: Vec::new(),
        objects: HashMap::new(),
        classes: HashMap::new(),
        functions: HashMap::new(),
        expression: expression.to_string(),
    };
    interpret.evaluate(node)
}

struct Interpret {
    variables: Vec<HashMap<String, Value>>,
    objects: HashMap<usize, HashMap<String, Value>>,
    classes: HashMap<String, Node>,
    functions: HashMap<String, Node>,
    expression: String,
}

impl Interpret {
    fn binary(
        &self,
        left: Value,
        operator: &Token,
        right: Value,
        node: &Node,
    ) -> Result<Flow, InterpretError> {
        let (start, end) = node.info();
        match operator {
            Token::Plus(_, _) => Ok(Flow::Value(plus(left, right, start, end, &self.expression)?)),
            Token::Minus(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::Number(minus(a, b))))
            }
            Token::Multiply(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::Number(multiply(a, b))))
            }
            Token::Divide(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::Number(divide(a, b, start, end, &self.expression)?)))
            },
            Token::Modulo(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::Number(modulo(a, b, start, end, &self.expression)?)))
            }
            Token::Greater(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::Bool(greater(a, b))))
            }
            Token::Less(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::Bool(less(a, b))))
            }
            Token::Equal(_, _) => Ok(Flow::Value(Value::Bool(equal(left, right, start, end, &self.expression)?))),
            Token::GreaterEqual(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::Bool(greater_equal(a, b))))
            }
            Token::LessEqual(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::Bool(less_equal(a, b))))
            }
            Token::NotEqual(_, _) => Ok(Flow::Value(Value::Bool(!equal(left, right, start, end, &self.expression)?))),
            Token::In(_, _) => {
                Ok(Flow::Value(Value::Bool(is_in(left, right, start, end, &self.expression)?)))
            },
            Token::Range(_, _) => {
                let a: f64 = left.expect_number()?;
                let b: f64 = right.expect_number()?;
                Ok(Flow::Value(Value::List(range_exclusive(a, b))))
            },
            Token::Or(_, _) => {
                let a = left.expect_bool()?;
                let b = right.expect_bool()?;
                Ok(Flow::Value(Value::Bool(or(a, b))))
            },
            Token::And(_, _) => {
                let a = left.expect_bool()?;
                let b = right.expect_bool()?;
                Ok(Flow::Value(Value::Bool(and(a, b))))
            },
            _ => {
                let (value, (start, end)) = (node.value(), node.info());
                Err(InterpretError::InvalidOperator(error(
                    &self.expression,
                    start,
                    end,
                    format!("unknown operator '{value}'."),
                )))
            }
        }
    }

    fn evaluate(&mut self, node: &Node) -> Result<Flow, InterpretError> {
        match node {
            Node::Number(value, _, _) => Ok(Flow::Value(Value::Number(*value))),
            Node::Identifier(value, _, _) => { let (start, end) = node.info(); Ok(Flow::Value(self.resolve_variable(value, start, end)?))},
            Node::String(value, _, _) => Ok(Flow::Value(Value::String(value.clone()))),
            Node::Nothing(_, _) => Ok(Flow::Value(Nothing)),
            Node::Binary(left, operator, right) => {
                let left = self.evaluate(left)?.flow_unwrap();
                let right = self.evaluate(right)?.flow_unwrap();
                self.binary(left, operator, right, node)
            }
            Node::Assignment(variable, expression, _, _) => {
                let evaluated_expression = match self.evaluate(expression)? {
                    Flow::Value(value) => value,
                    _=> unreachable!()
                };
                match &**variable {
                    Node::Identifier(_, _, _) => {
                        if !self.variables.is_empty() {
                            let length = self.variables.len() - 1;
                            self.variables[length].insert(variable.value(), evaluated_expression.clone());
                            return Ok(Flow::Value(evaluated_expression));
                        }
                        let mut hashmap = HashMap::new();
                        hashmap.insert(variable.value(), evaluated_expression.clone());
                        self.variables.push(hashmap);
                        Ok(Flow::Value(evaluated_expression))
                    }
                    Node::AttributeCall(object, attribute, start, end) => {
                        let (start_object, end_object) = object.info();
                        if let Value::Object(id) =
                            self.resolve_variable(&object.value(), start_object, end_object)?
                        {
                            self.objects
                                .get_mut(&id)
                                .unwrap()
                                .insert(attribute.value(), evaluated_expression.clone());
                            return Ok(Flow::Value(evaluated_expression));
                        }
                        Err(InterpretError::InvalidCall(error(
                            &self.expression,
                            *start,
                            *end,
                            format!("object '{}' does not exist.", object.value()),
                        )))
                    },
                    Node::Index(identifier, index, _, _) => {
                        let mut indices = Vec::new();
                        indices.push(*index.clone());
                        let (original, identifier) = self.recursive_change(identifier, &mut indices, *expression.clone())?;
                        self.evaluate(&Node::Assignment(Box::new(Node::Identifier(identifier, 0, 0)), Box::new(Node::List(original, 0, 0)), 0, 0))
                    },
                    _ => unreachable!(),
                }
            }
            Node::If(condition, body, elsebody, _, _) => {
                if self.evaluate(condition)?.flow_unwrap().expect_bool()? {
                    self.evaluate(body)
                } else {
                    if let Some(node) = elsebody {
                        return self.evaluate(node);
                    }
                    Ok(Flow::Value(Nothing))
                }
            }
            Node::While(condition, body, elsebody, start, end) => {
                let mut last_result: Flow = Flow::Value(Nothing);
                let mut count: i32 = 0;
                while self.evaluate(condition)?.flow_unwrap().expect_bool()? {
                    if count >= 1000000 {
                        return Err(InterpretError::ExecutionLimit(error(&self.expression, *start, *end, String::from(
                            "execution limit exceed.",
                        ))));
                    }
                    let result: Flow = self.evaluate(body)?;
                    count += 1;
                    if result.option_break() {
                        return Ok(Flow::Value(Nothing));
                    }
                    if result.option_continue() {
                        continue;
                    }
                    if result.option_return() {
                        return Ok(result);
                    }
                    last_result = result
                }
                if let Some(node) = elsebody {
                    last_result = self.evaluate(node)?
                }
                Ok(last_result)
            }
            Node::Loop(body, start, end) => {
                let mut count: i32 = 0;
                loop {
                    if count >= 1000000 {
                        return Err(InterpretError::ExecutionLimit(error(&self.expression, *start, *end, String::from(
                            "execution limit exceed.",
                        ))));
                    }
                    let result: Flow = self.evaluate(body)?;
                    count += 1;
                    if result.option_break() {
                        return Ok(Flow::Value(Nothing));
                    }
                    if result.option_continue() {
                        continue;
                    }
                    if result.option_return() {
                        return Ok(result);
                    }
                }
            }
            Node::Break(_, _) => Ok(Flow::Break),
            Node::Continue(_, _) => Ok(Flow::Continue),
            Node::Block(nodes, _, _) => {
                let mut result = Flow::Value(Nothing);
                for node in nodes {
                    result = self.evaluate(node)?;
                    if result.option_break() {
                        return Ok(Flow::Break);
                    }
                    if result.option_continue() {
                        return Ok(Flow::Continue);
                    }
                    if result.option_return() {
                        return Ok(result);
                    }
                }
                Ok(result)
            }
            Node::Bool(bool, _, _) => {
                let bool = *bool;
                Ok(Flow::Value(Value::Bool(bool)))
            }
            Node::UnaryMinus(node) => {
                let number: f64 = self.evaluate(node)?.flow_unwrap().expect_number()?;
                Ok(Flow::Value(Value::Number(unary_minus(number))))
            }
            Node::Function(identifier, _, _, _, _) => {
                self.functions.insert(identifier.value(), node.clone());
                Ok(Flow::Value(Nothing))
            }
            Node::FunctionCall(identifier, arguments, start, end) => {
                if &identifier.value() == "append" {
                    return self.builtin_append(arguments, identifier)
                }
                if &identifier.value() == "pop" {
                    return self.builtin_pop(arguments, identifier)
                }
                if &identifier.value() == "print" {
                    let mut formatted_output = Vec::new();
                    for node in arguments {
                        formatted_output.push(self.evaluate(node)?.display())
                    }
                    println!("{}", formatted_output.join(", "));
                    return Ok(Flow::Value(Nothing));
                }
                if &identifier.value() == "input" {
                    if arguments.len() > 1 {
                        let (start, end) = identifier.info();
                        return Err(InterpretError::InvalidCall(error(
                            &self.expression,
                            start,
                            end,
                            format!("expected 1 arguments, got {}.", arguments.len() - 1),
                        )));
                    }
                    if let Some(some) = arguments.first() {
                        print!("{}", self.evaluate(some)?.display());
                        std::io::stdout()
                            .flush()
                            .map_err(|msg| InterpretError::UnexpectedValue(error(&self.expression, *start, *end, msg.to_string())))?;
                    }
                    let mut input = String::new();
                    std::io::stdin()
                        .read_line(&mut input)
                        .map_err(|msg| InterpretError::UnexpectedValue(error(&self.expression, *start, *end, msg.to_string())))?;
                    return Ok(Flow::Value(Value::String(
                        input.replace("\n", "").replace("\r", ""),
                    )));
                }
                if &identifier.value() == "str" {
                    return match self.evaluate(&arguments[0])? {
                        Flow::Value(Value::Object(id)) => {
                            Ok(Flow::Value(Value::String(format!("{:?}", self.objects.get(&id).map_or_else(|| "nothing".to_string(), |obj| format!("{:?}", obj))))))
                        },
                        some => return Ok(Flow::Value(Value::String(some.display())))
                    }
                }
                if &identifier.value() == "system_time" {
                    return Ok(Flow::Value(Value::Number(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as f64)))
                }
                match self.functions.get(&identifier.value()).cloned() {
                    Some(value) => match value {
                        Node::Function(_, parameters, body, _, _) => {
                            if arguments.len() != parameters.len() {
                                return Err(InterpretError::InvalidCall(error(
                                    &self.expression,
                                    *start,
                                    *end,
                                    format!(
                                        "expected {} arguments, got {}.",
                                        parameters.len(),
                                        arguments.len()
                                    ),
                                )));
                            }
                            let mut local = HashMap::new();
                            for (original_argument, called_argument) in
                                parameters.iter().zip(arguments.iter())
                            {
                                let original_argument = original_argument.value();
                                let called_argument = match self.evaluate(called_argument)? {
                                    Flow::Value(value) => value,
                                    _=> unreachable!()
                                };
                                local.insert(original_argument, called_argument);
                            }
                            self.variables.push(local);
                            match self.evaluate(&body.clone())? {
                                Flow::Return(expression) => {
                                    if let Some(expression) = expression {
                                        let result = self.evaluate(&expression);
                                        self.variables.pop();
                                        return result;
                                    }
                                    Ok(Flow::Value(Nothing))
                                }
                                _ => Ok(Flow::Value(Nothing)),
                            }
                        }
                        _ => unreachable!(),
                    },
                    None => {
                        let (start, end) = identifier.info();
                        Err(InterpretError::InvalidVariable(error(
                            &self.expression,
                            start,
                            end,
                            format!("function '{}' does not exist.", identifier.value()),
                        )))
                    }
                }
            }
            Node::Return(expression, _, _) => {
                let expression = if expression.is_some() {
                    Some(*expression.clone().unwrap())
                } else {
                    None
                };
                Ok(Flow::Return(expression))
            }
            Node::List(list, _, _) => {
                let mut result = Vec::new();
                for node in list {
                    result.push(self.evaluate(node)?.flow_unwrap())
                }
                Ok(Flow::Value(Value::List(result)))
            },
            Node::Dict(dict, start, end) => {
                let mut result = HashMap::new();
                for (key, value) in dict {
                    let key = match self.evaluate(key)? {
                        Flow::Value(Value::String(string)) => Value::String(string),
                        Flow::Value(Value::Number(number)) => Value::Number(number),
                        Flow::Value(Value::Bool(bool)) => Value::Bool(bool),
                        Flow::Value(Nothing) => Nothing,
                        flow => return Err(InterpretError::InvalidCall(error(&self.expression, *start, *end, format!("{} is invalid key for dict.", flow.type_name()))))
                    };
                    let value = match self.evaluate(value)? {
                        Flow::Value(Value::String(string)) => Value::String(string),
                        Flow::Value(Value::Number(number)) => Value::Number(number),
                        Flow::Value(Value::Bool(bool)) => Value::Bool(bool),
                        Flow::Value(Nothing) => Nothing,
                        Flow::Value(Value::Object(id)) => Value::Object(id),
                        Flow::Value(Value::List(list)) => Value::List(list),
                        Flow::Value(Value::Dict(dict)) => Value::Dict(dict),
                        flow => return Err(InterpretError::InvalidCall(error(&self.expression, *start, *end, format!("{} is invalid value for dict.", flow.type_name()))))
                    };
                    result.insert(key, value);
                }
                Ok(Flow::Value(Value::Dict(result)))
            },
            Node::Index(identifier, index, start, end) => {
                let flow = self.evaluate(identifier)?;
                let index = self.evaluate(index)?;
                match &flow {
                    Flow::Value(Value::List(list)) => match index {
                        Flow::Value(Value::Number(index)) => {
                            let index = format_to_usize(index, &self.expression, start, end)?;
                            match list.get(index) {
                                Some(value) => Ok(Flow::Value(value.clone())),
                                None => {
                                    let (start, end) = (*start, *end);
                                    let maximum = if !list.is_empty() {
                                        (list.len() - 1).to_string()
                                    } else {
                                        "list is empty".to_string()
                                    };
                                    Err(InterpretError::InvalidVariable(error(
                                        &self.expression,
                                        start,
                                        end,
                                        format!(
                                            "index {} out of range. maximum index: {}",
                                            index, maximum
                                        ),
                                    )))
                                }
                            }
                        }
                        _ => {
                            let (start, end) = (*start, *end);
                            Err(InterpretError::InvalidVariable(error(
                                &self.expression,
                                start,
                                end,
                                String::from("index can only be integer."),
                            )))
                        }
                    },
                    Flow::Value(Value::Dict(dict)) => {
                        let index = match index {
                            Flow::Value(value) => value,
                            _=> return Err(InterpretError::InvalidCall(error(&self.expression, *start, *end, format!("key can not be {}.", flow.type_name()))))
                        };
                        match dict.get(&index) {
                            Some(value) => Ok(Flow::Value(value.clone())),
                            None => Err(InterpretError::InvalidCall(error(&self.expression, *start, *end, format!("key {} does not exist.", index.display()))))
                        }
                    }
                    _ => {
                        let (start, end) = identifier.info();
                        Err(InterpretError::InvalidVariable(error(
                            &self.expression,
                            start,
                            end,
                            format!("'{}' is not a list or dict.", flow.display()),
                        )))
                    }
                }
            }
            Node::Class(identifier, _, _, _) => {
                self.classes.insert(identifier.value(), node.clone());
                Ok(Flow::Value(Nothing))
            }
            Node::ClassCall(identifier, fields, start, end) => {
                let mut objects = HashMap::new();
                let arguments = match self.classes.get(&identifier.value()) {
                    Some(class) => match class {
                        Node::Class(_, arguments, _, _) => arguments.clone(),
                        _ => unreachable!(),
                    },
                    None => {
                        let (start, end) = identifier.info();
                        return Err(InterpretError::InvalidCall(error(
                            &self.expression,
                            start,
                            end,
                            format!("class {} does not exist.", identifier.value()),
                        )));
                    }
                };
                if fields.len() != arguments.len() {
                    return Err(InterpretError::InvalidCall(error(
                        &self.expression,
                        *start,
                        *end,
                        format!(
                            "expected {} arguments, got {}.\n{:?}",
                            arguments.len(),
                            fields.len(),
                            fields
                        ),
                    )));
                }
                for (arguments, field) in arguments.iter().zip(fields.iter()) {
                    let field = match self.evaluate(field)? {
                        Flow::Value(value) => value,
                        _ => unreachable!(),
                    };
                    objects.insert(arguments.value(), field);
                }
                let maximum = *self.objects.keys().max().unwrap_or(&0) + 1;
                if !self.variables.is_empty() {
                    let length = self.variables.len() - 1;
                    self.variables[length]
                        .insert(identifier.value(), Value::Object(maximum));
                    self.objects.insert(maximum, objects.clone());
                    return Ok(Flow::Value(Value::Object(maximum)));
                }
                let mut hashmap = HashMap::new();
                hashmap.insert(identifier.value(), Value::Object(maximum));
                self.variables.push(hashmap);
                self.objects.insert(maximum, objects.clone());
                Ok(Flow::Value(Value::Object(maximum)))
            }
            Node::AttributeCall(identifier, attribute, _, _) => {
                let evaluated = self.evaluate(identifier)?;
                match evaluated {
                    Flow::Value(Value::Object(id)) => {
                        match self.objects.get_mut(&id).unwrap().get(&attribute.value()) {
                            Some(value) => Ok(Flow::Value(value.clone())),
                            None => {
                                let (start, end) = attribute.info();
                                Err(InterpretError::InvalidCall(error(
                                    &self.expression,
                                    start,
                                    end,
                                    format!(
                                        "object '{}' does not have attribute '{}'.",
                                        identifier.value(),
                                        attribute.value()
                                    ),
                                )))
                            }
                        }
                    }
                    _ => {
                        let (start, end) = identifier.info();
                        Err(InterpretError::InvalidCall(error(
                            &self.expression,
                            start,
                            end,
                            format!("{} does not have attributes.", evaluated.type_name()),
                        )))
                    }
                }
            }
            Node::Methods(identifier, methods, _, _) => {
                if !self.classes.contains_key(&identifier.value()) {
                    let (start, end) = identifier.info();
                    return Err(InterpretError::InvalidVariable(error(
                        &self.expression,
                        start,
                        end,
                        format!("class '{}' does not exist.", identifier.value()),
                    )));
                }
                for method in methods {
                    self.evaluate(method)?;
                }
                Ok(Flow::Value(Nothing))
            }
            Node::For(variables, iterable, body, start, end) => {
                let variable_name = variables[0].value();
                let iterable_name = iterable.value();
                let length = self.variables.len() - 1;
                if self.variables.is_empty() {
                    self.variables.push(HashMap::new());
                }
                match self.evaluate(iterable)? {
                    Flow::Value(Value::List(mut list)) => {
                        if variables.len() != 1 {
                            return Err(InterpretError::InvalidCall(error(&self.expression, *start, *end, format!("expected 1 variable, got {}.", variables.len()))))
                        }
                        for (index, value) in enumerate(list.clone()) {
                            let variable_name = variables[0].value();
                            self.variables[length].insert(variable_name.clone(), value.clone());
                            let result = self.evaluate(body)?;
                            let new_value = self.variables[length].remove(&variable_name).unwrap();
                            list[index] = new_value;
                            if result.option_break() {
                                break;
                            }
                            if result.option_continue() {
                                continue;
                            }
                            if result.option_return() {
                                self.variables[length].insert(iterable_name, Value::List(list));
                                return Ok(result);
                            }
                        }
                        self.variables[length].insert(iterable_name, Value::List(list));
                    },
                    Flow::Value(Value::String(string)) => {
                        let mut new_string = String::new();
                        if variables.len() != 1 {
                            let (start, _) = variables[0].info();
                            let (_, end) = variables[variables.len() -1].info();
                            return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("expected 1 variable, got {}.", variables.len()))))
                        }
                        for char in string.chars() {
                            self.variables[length].insert(variable_name.clone(), Value::String(char.to_string()));
                            let result = self.evaluate(body)?;
                            let new_char = match self.variables[length].remove(&variable_name).unwrap() {
                                Value::String(char) => char,
                                value => {
                                    let (start, end) = body.info();
                                    return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("expected string, got {}.", value.type_name()))))
                                }
                            };
                            new_string.push_str(&new_char);
                            if result.option_break() {
                                break;
                            }
                            if result.option_continue() {
                                continue;
                            }
                            if result.option_return() {
                                self.variables[length].insert(iterable_name, Value::String(new_string));
                                return Ok(result);
                            }
                        }
                        self.variables[length].insert(iterable_name, Value::String(new_string));
                    },
                    Flow::Value(Value::Object(id)) => {
                        if variables.len() > 2 {
                            let (start, _) = variables[0].info();
                            let (_, end) = variables[variables.len() -1].info();
                            return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("expected 1 or 2 variable, got {}.", variables.len()))))
                        }
                        let mut object = self.objects.get(&id).unwrap().clone();
                        for (name, attribute) in object.clone() {
                            if variables.len() == 1 {
                                let mut hashmap = HashMap::new();
                                hashmap.insert(Value::String(name.clone()), attribute.clone());
                                self.variables[length].insert(variables[0].value(), Value::Dict(hashmap));
                            }
                            else {
                                self.variables[length].insert(variables[0].value(), Value::String(name.clone()));
                                self.variables[length].insert(variables[1].value(), attribute.clone());
                            }
                            let result = self.evaluate(body)?;
                            if variables.len() == 1 {
                                let value = match self.variables[length].remove(&variables[0].value()).unwrap() {
                                    Value::Dict(hashmap) => hashmap.into_values().next().unwrap(),
                                    _=> unreachable!()
                                };
                                object.insert(name, value);
                            }
                            else {
                                object.insert(name, self.variables[length].remove(&variables[1].value()).unwrap());
                                self.variables[length].remove(&variables[0].value());
                            }
                            if result.option_break() {
                                break;
                            }
                            if result.option_continue() {
                                continue;
                            }
                            if result.option_return() {
                                self.objects.insert(id, object);
                                return Ok(result);
                            }
                        };
                        self.objects.insert(id, object);
                    },
                    Flow::Value(Value::Dict(dict)) => {
                        if variables.len() > 2 {
                            let (start, _) = variables[0].info();
                            let (_, end) = variables[variables.len() -1].info();
                            return Err(InterpretError::InvalidCall(error(&self.expression, start, end, format!("expected 1 or 2 variable, got {}.", variables.len()))))
                        }
                        for (key, value) in dict {
                            if variables.len() == 2 {
                                self.variables[length].insert(variables[0].value(), key.clone());
                                self.variables[length].insert(variables[1].value(), value);
                            }
                            else {
                                let mut hashmap = HashMap::new();
                                hashmap.insert(key.clone(), value);
                                self.variables[length].insert(variables[0].value(), Value::Dict(hashmap));
                            }
                            let result = self.evaluate(body)?;
                            if variables.len() == 2 {
                                let new_value = self.variables[length].remove(&variables[1].value()).unwrap();
                                let dict = match self.variables[length].get_mut(&iterable.value()).unwrap() {
                                    Value::Dict(dict) => dict,
                                    _=> unreachable!()
                                };
                                dict.insert(key, new_value);
                            }
                            else {
                                let value = match self.variables[length].remove(&variables[0].value()).unwrap() {
                                    Value::Dict(hashmap) => hashmap.into_values().next().unwrap(),
                                    _=> unreachable!()
                                };
                                let dict = match self.variables[length].get_mut(&iterable.value()).unwrap() {
                                    Value::Dict(dict) => dict,
                                    _=> unreachable!()
                                };
                                dict.insert(key, value);
                            }
                            if result.option_break() {
                                break;
                            }
                            if result.option_continue() {
                                continue;
                            }
                            if result.option_return() {
                                return Ok(result);
                            }
                        }
                    }
                    _=> unreachable!()
                }
                Ok(Flow::Value(Nothing))
            }
            Node::Not(expression, _, _) => {
                match self.evaluate(expression)? {
                    Flow::Value(Value::Bool(bool)) => Ok(Flow::Value(Value::Bool(!bool))),
                    _=> unreachable!()
                }
            }
        }
    }

    fn builtin_pop(&mut self, arguments: &[Node], identifier: &Node) -> Result<Flow, InterpretError> {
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
    ) -> Result<((Option<Node>, Vec<Node>), String), InterpretError> {
        match &identifier {
            Node::Index(identifier, index, _, _) => {
                indices.push(*index.clone());
                self.recursive_pop(identifier, indices)
            }
            Node::Identifier(string_identifier, _, _) => {
                let original = match self.evaluate(identifier)? {
                    Flow::Value(Value::List(list)) => convert(list),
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

    fn builtin_append(&mut self, arguments: &[Node], identifier: &Node) -> Result<Flow, InterpretError> {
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
                        Flow::Value(Value::List(list)) => convert(list),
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
                    Flow::Value(Value::List(list)) => convert(list),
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

    fn recursive_change(&mut self, identifier: &Node, indices: &mut Vec<Node>, victim: Node) -> Result<(Vec<Node>, String), InterpretError> {
        match &identifier {
            Node::Index(identifier, index, _, _) => {
                indices.push(*index.clone());
                self.recursive_change(identifier, indices, victim)
            }
            Node::Identifier(string_identifier, _, _) => {
                let original = match self.evaluate(identifier)? {
                    Flow::Value(Value::List(list)) => convert(list),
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
                Ok(format_to_usize(number, &self.expression, start, end)?)
            }
            _ => unreachable!(),
        }
    }

    fn resolve_variable(
        &self,
        variable: &str,
        start: usize,
        end: usize,
    ) -> Result<Value, InterpretError> {
        if self.variables.is_empty() {
            return Err(InterpretError::InvalidVariable(error(&self.expression, start, end, format!(
                "variable '{variable}' does not exist."
            ))))
        }
        for scope in self.variables.iter().rev() {
            if let Some(flow) = scope.get(variable) {
                return Ok(flow.clone());
            }
        }
        Err(InterpretError::InvalidVariable(error(&self.expression, start, end, format!(
            "variable '{variable}' does not exist."
        ))))
    }

}

fn format_to_usize(
    victim: f64,
    expression: &str,
    start: &usize,
    end: &usize,
) -> Result<usize, InterpretError> {
    if victim.fract() != 0.0 {
        {
            Err(InterpretError::InvalidVariable(error(
                expression,
                *start,
                *end,
                format!("float indexes like '{victim}' are not allowed."),
            )))
        }
    } else if victim < 0.0 {
        {
            Err(InterpretError::InvalidVariable(error(
                expression,
                *start,
                *end,
                String::from("indexes can not be negative."),
            )))
        }
    } else {
        Ok(victim as usize)
    }
}

fn convert(list: Vec<Value>) -> Vec<Node> {
    let mut converted = Vec::new();
    for value in list {
        match value {
            Value::Number(number) => converted.push(Node::Number(number, 0, 0)),
            Value::Bool(bool) => converted.push(Node::Bool(bool, 0, 0)),
            Value::String(string) => converted.push(Node::String(string, 0, 0)),
            Value::List(list) => converted.push(Node::List(convert(list), 0, 0)),
            Nothing => converted.push(Node::Nothing(0, 0)),
            _ => unreachable!(),
        }
    }
    converted
}