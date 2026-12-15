use omjs::evaluate;
#[test] fn unicode_identifier() { assert_eq!(evaluate("let Grüße = 42; console.log(Grüße);").unwrap(),["42"]); }
#[test] fn unicode_text() { assert_eq!(evaluate("console.log('你好 Ω');").unwrap(),["你好 Ω"]); }
#[test] fn unicode_escape() { assert_eq!(evaluate(r#"console.log("\u03a9");"#).unwrap(),["Ω"]); }
#[test] fn escaped_quote() { assert_eq!(evaluate(r#"console.log("a\"b");"#).unwrap(),["a\"b"]); }
#[test] fn concatenation() { assert_eq!(evaluate("let x='OM';console.log(x+'.JS '+42);").unwrap(),["OM.JS 42"]); }
#[test] fn block_comment() { assert_eq!(evaluate("console.log(/*x*/ .5 + 2e1);").unwrap(),["20.5"]); }
#[test] fn invalid_escape() { assert!(evaluate(r#"console.log("\uZZZZ");"#).is_err()); }
#[test] fn bad_comment() { assert!(evaluate("/* nope").is_err()); }
#[test] fn missing_quote() { assert!(evaluate("console.log('nope);").is_err()); }
#[test] fn coercion_rejected() { assert!(evaluate("console.log('1'*2);").is_err()); }
#[test] fn long_flat_expression() { assert_eq!(evaluate(&format!("console.log(1{});","+1".repeat(3000))).unwrap(),["3001"]); }
#[test] fn text_budget() {
    let mut s = String::from("let a='0123456789';");
    for i in 0..14 { let prior = if i==0 {"a".to_owned()} else {format!("x{}",i-1)}; s.push_str(&format!("let x{i}={prior}+{prior};")); }
    assert!(evaluate(&s).unwrap_err().contains("budget"));
}
#[test] fn parse_before_execute() { assert!(evaluate("console.log(1); let x=;").is_err()); }
#[test] fn unsupported_keyword() { assert!(evaluate("let while=1;").is_err()); }
