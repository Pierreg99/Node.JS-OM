use crate::{lexer::Token, MAX_DEPTH};
#[derive(Debug)]
pub(crate) enum Op { Add, Sub, Mul, Div, Pos, Neg }
#[derive(Debug)]
pub(crate) enum Node { Number(f64), Text(Vec<u16>), Load(String), Unary(Op, usize), Binary(Op, usize, usize) }
#[derive(Debug)]
pub(crate) enum Statement { Bind(String, usize), Print(usize) }
pub(crate) struct Program { pub nodes: Vec<Node>, pub statements: Vec<Statement> }
struct Parser { tokens: Vec<Token>, pos: usize, program: Program }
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
    fn node(&mut self, n: Node) -> usize {
        let id = self.program.nodes.len();
        self.program.nodes.push(n); id
    }
    fn expr(&mut self, depth: usize, min: u8) -> Result<usize, String> {
        if depth >= MAX_DEPTH { return Err("expression nesting limit exceeded".into()); }
        let mut lhs = match self.take() {
            Token::Num(n) => self.node(Node::Number(n)),
            Token::Text(s) => self.node(Node::Text(s)),
            Token::Id(s) => self.node(Node::Load(s)),
            Token::Minus => { let x = self.expr(depth+1, 3)?; self.node(Node::Unary(Op::Neg,x)) }
            Token::Plus => { let x = self.expr(depth+1, 3)?; self.node(Node::Unary(Op::Pos,x)) }
            Token::LParen => { let x = self.expr(depth+1, 0)?; self.expect(Token::RParen)?; x }
            t => return Err(format!("expected expression, found {t:?}")),
        };
        loop {
            let (prec, op) = match self.peek() {
                Token::Plus => (1, Op::Add), Token::Minus => (1, Op::Sub),
                Token::Star => (2, Op::Mul), Token::Slash => (2, Op::Div),
                _ => break,
            };
            if prec < min { break; }
            self.take();
            let rhs = self.expr(depth+1, prec+1)?;
            lhs = self.node(Node::Binary(op,lhs,rhs));
        }
        Ok(lhs)
    }
    fn run(mut self) -> Result<Program, String> {
        while self.peek() != &Token::Eof {
            let statement = match self.take() {
                Token::Semi => continue,
                Token::Let => {
                    let Token::Id(name) = self.take() else { return Err("expected binding name".into()); };
                    self.expect(Token::Eq)?;
                    Statement::Bind(name, self.expr(0,0)?)
                }
                Token::Console => {
                    self.expect(Token::Dot)?; self.expect(Token::Log)?; self.expect(Token::LParen)?;
                    let root = self.expr(0,0)?; self.expect(Token::RParen)?;
                    Statement::Print(root)
                }
                t => return Err(format!("unsupported statement: {t:?}")),
            };
            self.program.statements.push(statement);
            if self.peek() != &Token::Eof { self.expect(Token::Semi)?; }
        }
        Ok(self.program)
    }
}
pub(crate) fn parse(tokens: Vec<Token>) -> Result<Program, String> {
    Parser { tokens, pos: 0, program: Program { nodes: Vec::new(), statements: Vec::new() } }.run()
}
