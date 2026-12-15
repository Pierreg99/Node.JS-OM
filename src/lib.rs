//! Experimental original interpreter for a deliberately small JavaScript subset.
use std::collections::HashMap;

pub const MAX_SOURCE: usize = 65_536;
const MAX_TOKENS: usize = 16_384;
const MAX_DEPTH: usize = 64;

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(f64), Id(String), Let, Console, Log, Dot, Eq,
    Plus, Minus, Star, Slash, LParen, RParen, Semi, Eof,
}

fn lex(source: &str) -> Result<Vec<Token>, String> {
    if source.len() > MAX_SOURCE { return Err("source limit exceeded".into()); }
    let mut chars = source.chars().peekable();
    let mut out = Vec::new();
    while let Some(c) = chars.next() {
        let t = match c {
            c if c.is_ascii_whitespace() => continue,
            c if c.is_ascii_digit() => {
                let mut s = c.to_string();
                while chars.peek().is_some_and(|x| x.is_ascii_digit()) {
                    s.push(chars.next().unwrap());
                }
                if chars.peek() == Some(&'.') {
                    s.push(chars.next().unwrap());
                    while chars.peek().is_some_and(|x| x.is_ascii_digit()) {
                        s.push(chars.next().unwrap());
                    }
                }
                Token::Num(s.parse().map_err(|_| "invalid number")?)
            }
            c if c.is_ascii_alphabetic() || c == '_' || c == '$' => {
                let mut s = c.to_string();
                while chars.peek().is_some_and(|x| x.is_ascii_alphanumeric() || *x == '_' || *x == '$') {
                    s.push(chars.next().unwrap());
                }
                match s.as_str() {
                    "let" => Token::Let, "console" => Token::Console, "log" => Token::Log,
                    _ => Token::Id(s),
                }
            }
            '+' => Token::Plus, '-' => Token::Minus, '*' => Token::Star,
            '/' if chars.peek() == Some(&'/') => {
                chars.next();
                while chars.peek().is_some_and(|x| *x != '\n' && *x != '\r') { chars.next(); }
                continue;
            }
            '/' => Token::Slash, '.' => Token::Dot, '=' => Token::Eq,
            '(' => Token::LParen, ')' => Token::RParen, ';' => Token::Semi,
            _ => return Err(format!("unsupported character: {c:?}")),
        };
        out.push(t);
        if out.len() > MAX_TOKENS { return Err("token limit exceeded".into()); }
    }
    out.push(Token::Eof);
    Ok(out)
}

struct Parser {
    tokens: Vec<Token>, pos: usize, vars: HashMap<String, f64>, output: Vec<String>,
}
impl Parser {
    fn peek(&self) -> &Token { &self.tokens[self.pos] }
    fn take(&mut self) -> Token {
        let t = self.peek().clone();
        if t != Token::Eof { self.pos += 1; }
        t
    }
    fn expect(&mut self, expected: Token) -> Result<(), String> {
        let actual = self.take();
        if actual == expected { Ok(()) } else { Err(format!("expected {expected:?}, found {actual:?}")) }
    }
    fn expr(&mut self, depth: usize) -> Result<f64, String> {
        let mut v = self.term(depth)?;
        loop {
            match self.peek() {
                Token::Plus => { self.take(); v += self.term(depth)?; }
                Token::Minus => { self.take(); v -= self.term(depth)?; }
                _ => return Ok(v),
            }
        }
    }
    fn term(&mut self, depth: usize) -> Result<f64, String> {
        let mut v = self.atom(depth)?;
        loop {
            match self.peek() {
                Token::Star => { self.take(); v *= self.atom(depth)?; }
                Token::Slash => { self.take(); v /= self.atom(depth)?; }
                _ => return Ok(v),
            }
        }
    }
    fn atom(&mut self, depth: usize) -> Result<f64, String> {
        if depth >= MAX_DEPTH { return Err("expression nesting limit exceeded".into()); }
        match self.take() {
            Token::Num(v) => Ok(v),
            Token::Id(s) => self.vars.get(&s).copied().ok_or_else(|| format!("unknown binding: {s}")),
            Token::Minus => Ok(-self.atom(depth + 1)?),
            Token::Plus => self.atom(depth + 1),
            Token::LParen => { let v = self.expr(depth + 1)?; self.expect(Token::RParen)?; Ok(v) }
            t => Err(format!("expected numeric expression, found {t:?}")),
        }
    }
    fn run(mut self) -> Result<Vec<String>, String> {
        while self.peek() != &Token::Eof {
            match self.take() {
                Token::Semi => continue,
                Token::Let => {
                    let Token::Id(name) = self.take() else { return Err("expected binding name".into()); };
                    if self.vars.contains_key(&name) { return Err(format!("duplicate binding: {name}")); }
                    self.expect(Token::Eq)?;
                    let value = self.expr(0)?;
                    self.vars.insert(name, value);
                }
                Token::Console => {
                    self.expect(Token::Dot)?;
                    self.expect(Token::Log)?;
                    self.expect(Token::LParen)?;
                    let value = self.expr(0)?;
                    self.expect(Token::RParen)?;
                    self.output.push(if value.is_nan() { "NaN".into() } else if value == f64::INFINITY { "Infinity".into() } else if value == f64::NEG_INFINITY { "-Infinity".into() } else if value == 0.0 { "0".into() } else { value.to_string() });
                }
                t => return Err(format!("unsupported statement: {t:?}")),
            }
            if self.peek() != &Token::Eof { self.expect(Token::Semi)?; }
        }
        Ok(self.output)
    }
}

/// Evaluate only numeric declarations and console.log expressions. No host capabilities.
pub fn evaluate(source: &str) -> Result<Vec<String>, String> {
    Parser { tokens: lex(source)?, pos: 0, vars: HashMap::new(), output: Vec::new() }.run()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn precedence() { assert_eq!(evaluate("console.log(2+3*4);").unwrap(), ["14"]); }
    #[test] fn bindings() { assert_eq!(evaluate("let x=7; console.log((x+1)*2);").unwrap(), ["16"]); }
    #[test] fn comments() { assert_eq!(evaluate("// hi\nconsole.log(-2.5);").unwrap(), ["-2.5"]); }
    #[test] fn arithmetic_edges() { assert_eq!(evaluate("console.log(1/0);console.log(0/0);console.log(-0)").unwrap(), ["Infinity","NaN","0"]); }
    #[test] fn unknown_binding() { assert!(evaluate("console.log(x);").is_err()); }
    #[test] fn duplicate_binding() { assert!(evaluate("let x=1;let x=2;").is_err()); }
    #[test] fn unsupported_syntax() { assert!(evaluate("require('fs');").is_err()); }
    #[test] fn syntax_error() { assert!(evaluate("console.log(1+);").is_err()); }
    #[test] fn depth_bound() { assert!(evaluate(&format!("console.log({}1{});", "(".repeat(80), ")".repeat(80))).is_err()); }
    #[test] fn source_bound() { assert!(evaluate(&" ".repeat(MAX_SOURCE+1)).is_err()); }
    #[test] fn token_bound() { assert!(evaluate(&";".repeat(MAX_TOKENS+1)).is_err()); }
    #[test] fn empty_program() { assert!(evaluate("").unwrap().is_empty()); }
}
