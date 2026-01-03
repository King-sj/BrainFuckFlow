use bf_flow::bf;
use bf_flow::asm;

use std::env;
use std::fs;
use std::io::{self, Read};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        print_usage();
        return;
    }

    let command = &args[1];
    let filename = &args[2];

    match command.as_str() {
        "run" => {
            if let Err(e) = run_bf(filename) {
                eprintln!("Error: {}", e);
            }
        }
        "compile" => {
            if let Err(e) = compile_asm(filename) {
                eprintln!("Error: {}", e);
            }
        }
        _ => {
            print_usage();
        }
    }
}

fn print_usage() {
    println!("Usage:");
    println!("  bf_flow run <file.bf>      Run a BrainFuck program");
    println!("  bf_flow compile <file.asm> Compile ASM to BrainFuck");
}

fn run_bf(filename: &str) -> Result<(), String> {
    let mut file = fs::File::open(filename).map_err(|e| e.to_string())?;
    let mut code = String::new();
    file.read_to_string(&mut code).map_err(|e| e.to_string())?;

    // println!("Running BF code: {}", code);

    let mut interpreter = bf::Interpreter::new(30000);
    let mut stdin = io::stdin();
    let mut stdout = io::stdout();
    interpreter.run(&code, &mut stdin, &mut stdout)
}

fn compile_asm(filename: &str) -> Result<(), String> {
    let mut file = fs::File::open(filename).map_err(|e| e.to_string())?;
    let mut source = String::new();
    file.read_to_string(&mut source).map_err(|e| e.to_string())?;

    let mut compiler = asm::Compiler::new();
    compiler.parse(&source)?;
    let bf_code = compiler.compile();
    println!("{}", bf_code);
    Ok(())
}
