use crate::{MAX_SOURCE, MAX_TOKENS};
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Token {
    Num(f64), Text(String), Id(String), Let, Console, Log, Dot, Eq,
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
fn string(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, quote: char) -> Result<String, String> {
    let mut s = String::new();
    while let Some(c) = chars.next() {
        if c == quote { return Ok(s); }
        if matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}') { return Err("unescaped line terminator".into()); }
        if c != '\\' { s.push(c); continue; }
        let e = chars.next().ok_or("unfinished escape")?;
        match e {
            'n' => s.push('\n'), 'r' => s.push('\r'), 't' => s.push('\t'),
            '\\' | '\'' | '"' => s.push(e),
            'u' => {
                let value = if chars.peek() == Some(&'{') {
                    chars.next();
                    let mut n = 0u32;
                    let mut digits = 0;
                    loop {
                        let c = chars.next().ok_or("unfinished code point escape")?;
                        if c == '}' { break; }
                        digits += 1;
                        if digits > 6 { return Err("code point escape too long".into()); }
                        n = n * 16 + c.to_digit(16).ok_or("invalid code point escape")?;
                    }
                    if digits == 0 { return Err("empty code point escape".into()); }
                    n
                } else {
                    let high = hex4(chars)?;
                    if (0xd800..=0xdbff).contains(&high) {
                        if chars.next() != Some('\\') || chars.next() != Some('u') {
                            return Err("unpaired high surrogate unsupported".into());
                        }
                        let low = hex4(chars)?;
                        if !(0xdc00..=0xdfff).contains(&low) {
                            return Err("invalid surrogate pair".into());
                        }
                        0x10000 + ((high - 0xd800) << 10) + low - 0xdc00
                    } else { high }
                };
                s.push(char::from_u32(value).ok_or("invalid scalar or unpaired surrogate")?);
            }
            _ => return Err(format!("unsupported escape: {e}")),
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
