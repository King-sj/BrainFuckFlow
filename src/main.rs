use bf_flow::bf::{self, DebugRequest};
use bf_flow::asm;

use std::env;
use std::fs;
use std::io::{self, Read};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use tiny_http::{Server, Response, Header};
use serde::Serialize;

#[derive(Serialize)]
struct DebugResponseJson {
    memory_pointer: usize,
    bf_pc: usize,
    vm_pc: usize,
    reserved_memory: Vec<u8>,
    asm_instruction: Option<String>,
}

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
            // Check for optional ASM file
            let asm_file = if args.len() > 3 { Some(args[3].clone()) } else {
                // Try to find .asm with same name
                let path = std::path::Path::new(filename);
                let asm_path = path.with_extension("asm");
                if asm_path.exists() {
                    Some(asm_path.to_string_lossy().into_owned())
                } else {
                    None
                }
            };

            if let Err(e) = run_bf(filename, asm_file) {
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
    println!("  bf_flow run <file.bf> [file.asm]  Run a BrainFuck program (optional ASM for debug)");
    println!("  bf_flow compile <file.asm>        Compile ASM to BrainFuck");
}

fn run_bf(filename: &str, asm_filename: Option<String>) -> Result<(), String> {
    let mut file = fs::File::open(filename).map_err(|e| e.to_string())?;
    let mut code = String::new();
    file.read_to_string(&mut code).map_err(|e| e.to_string())?;

    // Load ASM instructions if available
    let asm_instructions = if let Some(asm_file) = asm_filename {
        if let Ok(mut f) = fs::File::open(&asm_file) {
            let mut s = String::new();
            if f.read_to_string(&mut s).is_ok() {
                // Simple filter to match compiler's instruction counting
                Some(s.lines()
                    .map(|l| l.trim())
                    .filter(|l| !l.is_empty() && !l.starts_with(';') && !l.ends_with(':'))
                    .map(|l| l.to_string())
                    .collect::<Vec<_>>())
            } else { None }
        } else { None }
    } else { None };

    // Setup Debug Channels
    let (req_tx, req_rx) = mpsc::channel();
    let (res_tx, res_rx) = mpsc::channel::<bf::DebugState>();

    // Start Web Server
    thread::spawn(move || {
        let server = match Server::http("0.0.0.0:8000") {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Failed to start debug server: {}", e);
                return;
            }
        };
        println!("Debug server running at http://localhost:8000/debug");

        for request in server.incoming_requests() {
            if request.url() == "/debug" {
                // Request state from interpreter
                if req_tx.send(DebugRequest::GetState).is_err() {
                    let _ = request.respond(Response::from_string("Interpreter exited").with_status_code(500));
                    continue;
                }

                // Wait for response
                if let Ok(state) = res_rx.recv_timeout(Duration::from_millis(500)) {
                    let vm_pc = if state.memory_snapshot.len() > 3 { state.memory_snapshot[3] as usize } else { 0 };

                    let asm_instr = if let Some(instrs) = &asm_instructions {
                        if vm_pc < instrs.len() {
                            Some(instrs[vm_pc].clone())
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                    let response_data = DebugResponseJson {
                        memory_pointer: state.pointer,
                        bf_pc: state.pc,
                        vm_pc,
                        reserved_memory: state.memory_snapshot,
                        asm_instruction: asm_instr,
                    };

                    let json = serde_json::to_string(&response_data).unwrap_or_default();
                    let response = Response::from_string(json)
                        .with_header(Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap())
                        .with_header(Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap());
                    let _ = request.respond(response);
                } else {
                    let _ = request.respond(Response::from_string("{\"error\": \"Timeout\"}").with_status_code(500));
                }
            } else {
                let _ = request.respond(Response::from_string("Not Found").with_status_code(404));
            }
        }
    });

    let mut interpreter = bf::Interpreter::new(30000)
        .with_debug(req_rx, res_tx);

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
