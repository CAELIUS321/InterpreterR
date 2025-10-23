mod tests;

use core::fmt;
use std::vec;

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
        '+' | '-' => (1.0, 1.1),
        '*' | '/' => (2.0, 2.1),
        _ => panic!("Invalid operator {:?}", op),
    }
}
fn main() {
    println!("Hello, world!");
}
