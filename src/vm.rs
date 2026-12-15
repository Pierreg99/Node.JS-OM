use crate::syntax::{Node, Op, Program, Statement};
use std::{collections::HashMap, rc::Rc};
const MAX_TEXT: usize = 65_536;
const MAX_ALLOCATED_TEXT: usize = 1_048_576;
const MAX_STACK: usize = 16_384;
const MAX_STEPS: usize = 32_768;
#[derive(Clone, Debug)]
enum Value { Number(f64), Text(Rc<[u16]>) }
impl Value {
    fn number_display(&self) -> String {
        match self {
            Self::Text(s) => String::from_utf16_lossy(s),
            Self::Number(n) if n.is_nan() => "NaN".into(),
            Self::Number(n) if *n == f64::INFINITY => "Infinity".into(),
            Self::Number(n) if *n == f64::NEG_INFINITY => "-Infinity".into(),
            Self::Number(n) if *n == 0.0 => "0".into(),
            Self::Number(n) => n.to_string(),
        }
    }
    fn units(&self) -> Vec<u16> {
        match self { Self::Text(s) => s.to_vec(), _ => self.number_display().encode_utf16().collect() }
    }
    fn numeric(&self) -> Result<f64,String> {
        match self { Self::Number(n) => Ok(*n), _ => Err("string-to-number coercion not implemented".into()) }
    }
}
#[derive(Debug)]
pub(crate) enum Instruction { Number(f64), Text(Vec<u16>), Load(String), Bind(String), Unary(Op), Binary(Op), Print }
fn copy_op(op: &Op) -> Op { match op { Op::Add=>Op::Add, Op::Sub=>Op::Sub, Op::Mul=>Op::Mul, Op::Div=>Op::Div, Op::Pos=>Op::Pos, Op::Neg=>Op::Neg } }
pub(crate) fn compile(program: Program) -> Vec<Instruction> {
    // Explicit traversal stack: long left-associative expressions cannot overflow the native call stack.
    let mut code = Vec::new();
    for stmt in program.statements {
        let root = match &stmt { Statement::Bind(_, r) | Statement::Print(r) => *r };
        let mut pending = vec![(root,false)];
        while let Some((id,visited)) = pending.pop() {
            match &program.nodes[id] {
                Node::Number(n) => code.push(Instruction::Number(*n)),
                Node::Text(s) => code.push(Instruction::Text(s.clone())),
                Node::Load(s) => code.push(Instruction::Load(s.clone())),
                Node::Unary(op,x) => {
                    if visited { code.push(Instruction::Unary(copy_op(op))); }
                    else { pending.push((id,true)); pending.push((*x,false)); }
                }
                Node::Binary(op,l,r) => {
                    if visited { code.push(Instruction::Binary(copy_op(op))); }
                    else { pending.push((id,true)); pending.push((*r,false)); pending.push((*l,false)); }
                }
            }
        }
        code.push(match stmt { Statement::Bind(name,_) => Instruction::Bind(name), Statement::Print(_) => Instruction::Print });
    }
    code
}
fn pop(stack: &mut Vec<Value>) -> Result<Value,String> { stack.pop().ok_or_else(|| "stack underflow".into()) }
fn charge(total: &mut usize, bytes: usize) -> Result<(),String> {
    if bytes > MAX_TEXT || bytes > MAX_ALLOCATED_TEXT.saturating_sub(*total) { return Err("text budget exceeded".into()); }
    *total += bytes; Ok(())
}
/// Validate linear bytecode before evaluation. No externally loaded instructions yet.
fn verify(code: &[Instruction]) -> Result<(), String> {
    use std::collections::HashSet;
    if code.len() > MAX_STEPS { return Err("instruction budget exceeded".into()); }
    let mut depth = 0usize;
    let mut bindings = HashSet::new();
    for op in code {
        let (take, put) = match op {
            Instruction::Number(_) | Instruction::Text(_) => (0, 1),
            Instruction::Load(name) => {
                if !bindings.contains(name) { return Err(format!("unknown binding: {name}")); }
                (0, 1)
            }
            Instruction::Bind(name) => {
                if !bindings.insert(name) { return Err(format!("duplicate binding: {name}")); }
                (1, 0)
            }
            Instruction::Print => (1, 0),
            Instruction::Unary(Op::Pos | Op::Neg) => (1, 1),
            Instruction::Binary(Op::Add | Op::Sub | Op::Mul | Op::Div) => (2, 1),
            _ => return Err("invalid opcode operand".into()),
        };
        if depth < take { return Err("stack underflow".into()); }
        depth = depth - take + put;
        if depth > MAX_STACK { return Err("stack budget exceeded".into()); }
    }
    if depth != 0 { return Err("unbalanced bytecode stack".into()); }
    Ok(())
}
pub(crate) fn execute(code: &[Instruction]) -> Result<Vec<Vec<u16>>,String> {
    verify(code)?;
    let mut stack = Vec::new();
    let mut vars: HashMap<String,Value> = HashMap::new();
    let mut output = Vec::new();
    let mut total = 0;
    for instruction in code {
        match instruction {
            Instruction::Number(n) => stack.push(Value::Number(*n)),
            Instruction::Text(s) => { charge(&mut total,s.len()*2)?; stack.push(Value::Text(Rc::from(s.as_slice()))); }
            Instruction::Load(s) => stack.push(vars.get(s).cloned().ok_or_else(|| format!("unknown binding: {s}"))?),
            Instruction::Bind(s) => {
                if vars.contains_key(s) { return Err(format!("duplicate binding: {s}")); }
                vars.insert(s.clone(),pop(&mut stack)?);
            }
            Instruction::Unary(op) => {
                let n = pop(&mut stack)?.numeric()?;
                stack.push(Value::Number(match op { Op::Pos => n, Op::Neg => -n, _ => return Err("invalid unary opcode".into()) }));
            }
            Instruction::Binary(op) => {
                let b = pop(&mut stack)?; let a = pop(&mut stack)?;
                if matches!(op,Op::Add) && (matches!(&a,Value::Text(_)) || matches!(&b,Value::Text(_))) {
                    let mut l = a.units(); let r = b.units();
                    charge(&mut total,(l.len()+r.len())*2)?;
                    l.extend(r);
                    stack.push(Value::Text(Rc::from(l)));
                } else {
                    let a = a.numeric()?; let b = b.numeric()?;
                    stack.push(Value::Number(match op { Op::Add=>a+b, Op::Sub=>a-b, Op::Mul=>a*b, Op::Div=>a/b, _=>return Err("invalid binary opcode".into()) }));
                }
            }
            Instruction::Print => { let s = pop(&mut stack)?.units(); charge(&mut total,s.len()*2)?; output.push(s); }
        }
        if stack.len() > MAX_STACK { return Err("stack budget exceeded".into()); }
    }
    if !stack.is_empty() { return Err("unbalanced bytecode stack".into()); }
    Ok(output)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn malformed_stack() { assert!(execute(&[Instruction::Print]).is_err()); }
    #[test] fn unbalanced_stack() { assert!(execute(&[Instruction::Number(1.0)]).is_err()); }
    #[test] fn instruction_budget() {
        let code: Vec<_> = (0..=MAX_STEPS).map(|_| Instruction::Print).collect();
        assert_eq!(execute(&code).unwrap_err(),"instruction budget exceeded");
    }
}

#[cfg(test)]
mod verifier_tests {
    use super::*;
    #[test] fn rejects_invalid_unary() { assert!(verify(&[Instruction::Number(1.0),Instruction::Unary(Op::Add),Instruction::Print]).is_err()); }
    #[test] fn rejects_invalid_binary() { assert!(verify(&[Instruction::Number(1.0),Instruction::Number(2.0),Instruction::Binary(Op::Neg),Instruction::Print]).is_err()); }
    #[test] fn rejects_forward_load() { assert!(verify(&[Instruction::Load("x".into()),Instruction::Print]).is_err()); }
    #[test] fn accepts_balanced_binding() { assert!(verify(&[Instruction::Number(1.0),Instruction::Bind("x".into()),Instruction::Load("x".into()),Instruction::Print]).is_ok()); }
    #[test] fn rejects_duplicate_binding() { assert!(verify(&[Instruction::Number(1.0),Instruction::Bind("x".into()),Instruction::Number(2.0),Instruction::Bind("x".into())]).is_err()); }
    #[test] fn rejects_stack_overflow() {
        let code: Vec<_> = (0..=MAX_STACK).map(|_| Instruction::Number(0.0)).collect();
        assert_eq!(verify(&code).unwrap_err(),"stack budget exceeded");
    }
}
