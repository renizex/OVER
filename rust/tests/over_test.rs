use over::interpreter::core::interpret;
use over::lexer::lex;
use over::parser::core::parse;

fn run(expression: &str) -> String {
    let tokens = match lex(expression) {
        Ok(tokens) => tokens,
        Err(error) => {
            panic!("ты обосрался: {error}")
        }
    };
    let nodes = match parse(&tokens, expression) {
        Ok(nodes) => nodes,
        Err(error) => {
            panic!("ты обосрался: {error}")
        }
    };
    match interpret(&nodes, expression) {
        Ok((flow, interpreter)) => interpreter.display_flow(&flow),
        Err(error) => {
            panic!("ты обосрался: {error}")
        }
    }
}

#[test]
fn tests() {
    assert_eq!(run("2+2"), "4");
    assert_eq!(run("(2 + 3 * 4) / 7 - 0"), "2");
    assert_eq!(run("x = 2"), "2");
    assert_eq!(run("x = 5 if x > 5 {10} else {20}"), "20");
    assert_eq!(run("x = 0 while x < 1000 {x = x + 1} x"), "1000");
    assert_eq!(run("x = 5 loop{x = x + 1 if x > 99 {break}} x"), "100");
    assert_eq!(
        run(
            "function func(a, b) {if a > b {return func(a - 500, b)} else {return 1000}} func(5, 1)"
        ),
        "1000"
    );
    assert_eq!(
        run("x = \"всем привет ребята\" y = \"всем пока ребята\" if x != y {1000} else {500}"),
        "1000"
    );
    assert_eq!(
        run(
            "x = true y = 100 while x == true {if y > 200 {x = false} else {y = y + 1}} else {12345}"
        ),
        "12345"
    );
    assert_eq!(run("x = [1, 2, 3] x.append(4) x"), "[1, 2, 3, 4]");
    assert_eq!(run("x = [1, \"shit\", false] x.pop() x"), "[1, \"shit\"]");
    assert_eq!(run("x = [1, 2, false] pop(x) pop(x) x"), "[1]");
    assert_eq!(
        run("x = [1, 2, [3, 4, [5, 6]]] x[2][2].append(7) x[2][2].pop() x"),
        "[1, 2, [3, 4, [5, 6]]]"
    );
    assert_eq!(
        run("x = [1, 2, 3] pop(x) pop(x) append(x, 4) pop(x) append(x, 5) x"),
        "[1, 5]"
    );
    assert_eq!(
        run("class Hero{dmg, hp} hero = Hero{20, 100} hero.dmg = hero.dmg + 10 hero.dmg"),
        "30"
    );
    assert_eq!(
        run(
            "class Hero{dmg, hp} hero = Hero{20, 100} function func(hero, amount) {hero.dmg = hero.dmg + amount return hero.dmg} hero.func(10)"
        ),
        "30"
    );
    assert_eq!(
        run(
            "class Hero{dmg, hp} methods for Hero {heal(Hero, amount) {Hero.hp += amount} buff(Hero, amount) {Hero.dmg += amount}} hero = Hero{20, 100} hero.heal(50) hero.buff(20) hero.dmg + hero.hp"
        ),
        "190"
    );
    assert_eq!(
        run(
            "x = [1, 2, [3, 4, [5, 6]]] x[2] = [4, 5, 10, 20] x[2][3] = 67 x[0] + x[1] + x[2][0] + x[2][1] + x[2][2] + x[2][3]"
        ),
        "89"
    );
    assert_eq!(
        run(
            "function factorial(number) {if number <= 1 {return 1} return number * factorial(number - 1)} factorial(5)"
        ),
        "120"
    );
}
