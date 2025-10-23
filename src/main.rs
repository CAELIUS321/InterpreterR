mod tests;
use core::fmt;
use std::{
    collections::HashMap,
    io::{self, Write},
    vec,
};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Token {
    Atom(char),
    Op(char),
    Eof,
}

struct Lexer {
    tokens: Vec<Token>,
}

impl Lexer {
    fn new(input: &str) -> Lexer {
        let mut tokens = input
            .chars()
            .filter(|it| !it.is_ascii_whitespace())
            .map(|c| match c {
                '0'..='9' | 'a'..='z' | 'A'..='Z' => Token::Atom(c),
                _ => Token::Op(c),
            })
            .collect::<Vec<_>>();
        tokens.reverse();
        return Lexer { tokens };
    }
    fn next(&mut self) -> Token {
        self.tokens.pop().unwrap_or(Token::Eof)
    }
    fn peek(&mut self) -> Token {
        self.tokens.last().copied().unwrap_or(Token::Eof)
    }
}
#[allow(dead_code)]
enum Expr {
    Atom(char),
    Operation(char, Vec<Expr>),
}
impl Expr {
    fn from_string(input: &str) -> Expr {
        let mut lexer = Lexer::new(input);
        parse_expr(&mut lexer, 0.0f32)
    }
    fn is_asign(&self) -> Option<(char, &Expr)> {
        match self {
            Expr::Atom(_) => return None,
            Expr::Operation(op, rest) => {
                if *op == '=' {
                    let var_name = match rest.first().unwrap() {
                        Expr::Atom(c) => {
                            if *c >= 'a' && *c <= 'z' || *c >= 'A' && *c <= 'Z' {
                                *c
                            } else {
                                panic!("Invalid variable name")
                            }
                        }
                        _ => unreachable!(),
                    };
                    return Some((var_name, rest.last().unwrap()));
                }
                return None;
            }
        }
    }
    fn eval(&self, variables: &HashMap<char, f32>) -> f32 {
        match self {
            Expr::Atom(c) => match c {
                '0'..='9' => return c.to_digit(10).unwrap() as f32,
                'a'..='z' | 'A'..='Z' => *variables
                    .get(c)
                    .expect(&format!("Undifined variable {}", c)),
                _ => unreachable!(),
            },
            Expr::Operation(op, rest) => {
                let lhs = rest.first().unwrap().eval(variables);
                let rhs = rest.last().unwrap().eval(variables);
                match op {
                    '+' => lhs + rhs,
                    '-' => lhs - rhs,
                    '*' => lhs * rhs,
                    '/' => lhs / rhs,
                    op => panic!("Invalid operator {:?}", op),
                }
            }
        }
    }
}
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Atom(it) => write!(f, "{}", it),
            Expr::Operation(head, rest) => {
                write!(f, "({}", head)?;
                for s in rest {
                    write!(f, " {}", s)?
                }
                write!(f, ")")
            }
        }
    }
}
fn parse_expr(lexer: &mut Lexer, min_bp: f32) -> Expr {
    let mut lhs = match lexer.next() {
        Token::Atom(it) => Expr::Atom(it),
        Token::Op('(') => {
            let lhs = parse_expr(lexer, 0.0f32);
            assert_eq!(lexer.next(), Token::Op(')'));
            lhs
        }
        t => panic!("Invalid token {:?}", t),
    };
    loop {
        let op = match lexer.peek() {
            Token::Eof => break,
            Token::Op(')') => break,
            Token::Op(op) => op,
            t => panic!("Invalid token {:?}", t),
        };
        lexer.next();
        let (lbp, rbp) = index_binding_power(op);
        if lbp < min_bp {
            break;
        }
        let rhs = parse_expr(lexer, rbp);
        lhs = Expr::Operation(op, vec![lhs, rhs]);
    }
    lhs
}
fn index_binding_power(op: char) -> (f32, f32) {
    match op {
        '=' => (0.2, 0.1),
        '+' | '-' => (1.0, 1.1),
        '*' | '/' => (2.0, 2.1),
        _ => panic!("Invalid operator {:?}", op),
    }
}
fn main() {
    let mut variabels = HashMap::new();
    loop {
        print!(">>>");
        io::stdout().flush().unwrap();
        let input = {
            let mut buffer = String::new();
            std::io::stdin().read_line(&mut buffer).unwrap();
            buffer
        };
        if input.trim() == "exit" {
            break;
        }
        let e = Expr::from_string(&input);
        if let Some((var_name, lhs)) = e.is_asign() {
            let val = lhs.eval(&variabels);
            variabels.insert(var_name, val);
            continue;
        }
        println!("{}", e.eval(&variabels));
    }
}
