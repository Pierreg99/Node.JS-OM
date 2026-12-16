//! Original OM.JS experimental runtime.
mod lexer;
mod syntax;
mod vm;
pub mod scheduler;
pub const MAX_SOURCE: usize = 65_536;
const MAX_TOKENS: usize = 16_384;
const MAX_DEPTH: usize = 64;
pub fn evaluate(source: &str) -> Result<Vec<String>, String> {
    Ok(evaluate_utf16(source)?.iter().map(|s| String::from_utf16_lossy(s)).collect())
}
/// Lossless JavaScript string output, including isolated UTF-16 surrogate code units.
pub fn evaluate_utf16(source: &str) -> Result<Vec<Vec<u16>>, String> {
    let program = syntax::parse(lexer::lex(source)?)?;
    vm::execute(&vm::compile(program))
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
