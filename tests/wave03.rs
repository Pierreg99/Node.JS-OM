use omjs::{evaluate,evaluate_utf16};
#[test] fn braced_escape() { assert_eq!(evaluate(r#"console.log("\u{1F680}");"#).unwrap(),["🚀"]); }
#[test] fn surrogate_pair() { assert_eq!(evaluate(r#"console.log("\uD83D\uDE80");"#).unwrap(),["🚀"]); }
#[test] fn preserves_high_then_ascii() { assert_eq!(evaluate_utf16(r#"console.log("\uD83D\u0041");"#).unwrap(),[vec![0xd83d,0x41]]); }
#[test] fn preserves_low_surrogate() { assert_eq!(evaluate_utf16(r#"console.log("\uDE80");"#).unwrap(),[vec![0xde80]]); }
#[test] fn rejects_out_of_range() { assert!(evaluate(r#"console.log("\u{110000}");"#).is_err()); }
#[test] fn rejects_empty_escape() { assert!(evaluate(r#"console.log("\u{}");"#).is_err()); }
#[test] fn accepts_leading_zero_escape() { assert_eq!(evaluate_utf16(r#"console.log("\u{0000001}");"#).unwrap(),[vec![1]]); }
