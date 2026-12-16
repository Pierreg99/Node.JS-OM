use crate::{MAX_SOURCE, MAX_TOKENS};
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Token {
    Num(f64), Text(Vec<u16>), Id(String), Let, Console, Log, Dot, Eq,
    Plus, Minus, Star, Slash, LParen, RParen, Semi, Eof,
}
fn start(c: char) -> bool { c.is_alphabetic() || c == '_' || c == '$' }
fn part(c: char) -> bool { start(c) || c.is_alphanumeric() || c == '\u{200c}' || c == '\u{200d}' }
fn hex4(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Result<u32, String> {
    let mut n = 0;
    for _ in 0..4 {
        n = n * 16 + chars.next().and_then(|x| x.to_digit(16)).ok_or("invalid Unicode escape")?;
    }
    Ok(n)
}
fn append_scalar(s: &mut Vec<u16>, c: char) {
    let mut buf = [0u16; 2];
    s.extend_from_slice(c.encode_utf16(&mut buf));
}
fn string(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, quote: char) -> Result<Vec<u16>, String> {
    let mut s = Vec::new();
    while let Some(c) = chars.next() {
        if c == quote { return Ok(s); }
        if matches!(c, '\n' | '\r') { return Err("unescaped line terminator".into()); }
        if c != '\\' { append_scalar(&mut s,c); continue; }
        let e = chars.next().ok_or("unfinished escape")?;
        match e {
            'n' => s.push(10), 'r' => s.push(13), 't' => s.push(9),
            'b' => s.push(8), 'f' => s.push(12), 'v' => s.push(11),
            '0' if !chars.peek().is_some_and(|x| x.is_ascii_digit()) => s.push(0),
            '\n' | '\u{2028}' | '\u{2029}' => {},
            '\r' => { if chars.peek() == Some(&'\n') { chars.next(); } },
            'x' => {
                let mut n = 0;
                for _ in 0..2 {
                    n = n * 16 + chars.next().and_then(|x| x.to_digit(16)).ok_or("invalid hex escape")?;
                }
                s.push(n as u16);
            }
            'u' => {
                let value = if chars.peek() == Some(&'{') {
                    chars.next();
                    let mut n = 0u32;
                    let mut any = false;
                    loop {
                        let c = chars.next().ok_or("unfinished code point escape")?;
                        if c == '}' { break; }
                        any = true;
                        n = n * 16 + c.to_digit(16).ok_or("invalid code point escape")?;
                        if n > 0x10ffff { return Err("code point out of range".into()); }
                    }
                    if !any { return Err("empty code point escape".into()); }
                    n
                } else { hex4(chars)? };
                if value <= 0xffff { s.push(value as u16); }
                else { append_scalar(&mut s,char::from_u32(value).ok_or("invalid code point")?); }
            }
            '0'..='9' => return Err("legacy numeric escape unsupported".into()),
            _ => append_scalar(&mut s,e),
        }
    }
    Err("unterminated string".into())
}
pub(crate) fn lex(source: &str) -> Result<Vec<Token>, String> {
    if source.len() > MAX_SOURCE { return Err("source limit exceeded".into()); }
    let mut chars = source.chars().peekable();
    let mut out = Vec::new();
    while let Some(c) = chars.next() {
        let t = match c {
            c if c.is_whitespace() || c == '\u{feff}' => continue,
            c if c.is_ascii_digit() || (c == '.' && chars.peek().is_some_and(|x| x.is_ascii_digit())) => {
                let mut s = c.to_string();
                while chars.peek().is_some_and(|x| x.is_ascii_digit()) { s.push(chars.next().unwrap()); }
                if c != '.' && chars.peek() == Some(&'.') {
                    s.push(chars.next().unwrap());
                    while chars.peek().is_some_and(|x| x.is_ascii_digit()) { s.push(chars.next().unwrap()); }
                }
                if matches!(chars.peek(), Some('e' | 'E')) {
                    s.push(chars.next().unwrap());
                    if matches!(chars.peek(), Some('+' | '-')) { s.push(chars.next().unwrap()); }
                    while chars.peek().is_some_and(|x| x.is_ascii_digit()) { s.push(chars.next().unwrap()); }
                }
                Token::Num(s.parse().map_err(|_| "invalid number")?)
            }
            c if start(c) => {
                let mut s = c.to_string();
                while chars.peek().is_some_and(|x| part(*x)) { s.push(chars.next().unwrap()); }
                match s.as_str() {
                    "let" => Token::Let, "console" => Token::Console, "log" => Token::Log,
                    "const" | "var" | "if" | "else" | "for" | "while" | "return" | "function" | "class" | "import" | "export" | "true" | "false" | "null" | "new" | "this" | "throw" | "try" | "catch" | "switch" | "break" | "continue" | "default" | "delete" | "do" | "in" | "instanceof" | "typeof" | "void" | "with" | "yield" | "await" | "debugger" | "extends" | "super" | "case" | "finally" | "enum" => return Err(format!("unsupported keyword: {s}")),
                    _ => Token::Id(s),
                }
            }
            '"' | '\'' => Token::Text(string(&mut chars, c)?),
            '+' => Token::Plus, '-' => Token::Minus, '*' => Token::Star,
            '/' if chars.peek() == Some(&'/') => {
                chars.next();
                while chars.peek().is_some_and(|x| !matches!(*x, '\n' | '\r' | '\u{2028}' | '\u{2029}')) { chars.next(); }
                continue;
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut closed = false;
                while let Some(x) = chars.next() {
                    if x == '*' && chars.peek() == Some(&'/') { chars.next(); closed = true; break; }
                }
                if !closed { return Err("unterminated block comment".into()); }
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
