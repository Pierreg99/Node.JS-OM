use omjs::evaluate;
#[test] fn braced_escape() { assert_eq!(evaluate(r#"console.log("\u{1F680}");"#).unwrap(),["🚀"]); }
#[test] fn surrogate_pair() { assert_eq!(evaluate(r#"console.log("\uD83D\uDE80");"#).unwrap(),["🚀"]); }
#[test] fn rejects_bad_pair() { assert!(evaluate(r#"console.log("\uD83D\u0041");"#).is_err()); }
#[test] fn rejects_low_surrogate() { assert!(evaluate(r#"console.log("\uDE80");"#).is_err()); }
#[test] fn rejects_out_of_range() { assert!(evaluate(r#"console.log("\u{110000}");"#).is_err()); }
#[test] fn rejects_empty_escape() { assert!(evaluate(r#"console.log("\u{}");"#).is_err()); }
#[test] fn rejects_long_escape() { assert!(evaluate(r#"console.log("\u{0000001}");"#).is_err()); }
