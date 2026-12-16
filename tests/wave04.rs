use omjs::{evaluate,evaluate_utf16};
#[test] fn lone_high() { assert_eq!(evaluate_utf16(r#"console.log("\uD800");"#).unwrap(),[vec![0xd800]]); }
#[test] fn braced_surrogate() { assert_eq!(evaluate_utf16(r#"console.log("\u{D800}");"#).unwrap(),[vec![0xd800]]); }
#[test] fn concatenate_surrogates() { assert_eq!(evaluate(r#"let a="\uD83D";console.log(a+"\uDE80");"#).unwrap(),["🚀"]); }
#[test] fn raw_astral() { assert_eq!(evaluate_utf16("console.log('🚀');").unwrap(),[vec![0xd83d,0xde80]]); }
#[test] fn lossy_boundary() { assert_eq!(evaluate(r#"console.log("\uD800");"#).unwrap(),["�"]); }
#[test] fn hex_and_controls() { assert_eq!(evaluate_utf16(r#"console.log("\x41\0\b\f\v");"#).unwrap(),[vec![65,0,8,12,11]]); }
#[test] fn continuation() { assert_eq!(evaluate("console.log('a\\\r\nb');").unwrap(),["ab"]); }
#[test] fn identity_escape() { assert_eq!(evaluate(r#"console.log("\z");"#).unwrap(),["z"]); }
#[test] fn raw_line_separator() { assert_eq!(evaluate_utf16("console.log('\u{2028}');").unwrap(),[vec![0x2028]]); }
#[test] fn malformed_hex() { assert!(evaluate(r#"console.log("\xG0");"#).is_err()); }
#[test] fn numeric_escape_rejected() { assert!(evaluate(r#"console.log("\01");"#).is_err()); }
#[test] fn long_leading_zeros() { assert_eq!(evaluate(r#"console.log("\u{00000000000000000041}");"#).unwrap(),["A"]); }
