use std::{env, fs::File, io::Read, process::ExitCode};
fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() != 1 { return Err("usage: omjs <script.js> | --version".into()); }
    if args[0] == "--version" { println!("OM.JS {}", env!("CARGO_PKG_VERSION")); return Ok(()); }
    let file = File::open(&args[0]).map_err(|e| e.to_string())?;
    let mut source = String::new();
    file.take((omjs::MAX_SOURCE + 1) as u64).read_to_string(&mut source).map_err(|e| e.to_string())?;
    for line in omjs::evaluate(&source)? { println!("{line}"); }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("omjs: {e}"); ExitCode::FAILURE }
    }
}
