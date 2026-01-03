use std::io::{self, Read, Write};
use std::sync::mpsc::{Receiver, Sender};
use crate::Cell;

#[derive(Debug)]
pub enum DebugRequest {
    GetState,
}

#[derive(Debug)]
pub struct DebugState {
    pub memory_snapshot: Vec<Cell>,
    pub pointer: usize,
    pub pc: usize,
}

pub struct Interpreter {
    memory: Vec<Cell>,
    pointer: usize,
    max_memory: usize,
    debug_rx: Option<Receiver<DebugRequest>>,
    debug_tx: Option<Sender<DebugState>>,
}

impl Interpreter {
    pub fn new(initial_memory_size: usize) -> Self {
        Interpreter {
            memory: vec![0; initial_memory_size],
            pointer: 0,
            max_memory: 1024 * 1024 * 1024, // 1GB default
            debug_rx: None,
            debug_tx: None,
        }
    }

    pub fn with_debug(mut self, rx: Receiver<DebugRequest>, tx: Sender<DebugState>) -> Self {
        self.debug_rx = Some(rx);
        self.debug_tx = Some(tx);
        self
    }

    pub fn set_max_memory(&mut self, size: usize) {
        self.max_memory = size;
    }

    pub fn run<R: Read, W: Write>(&mut self, code: &str, input: &mut R, output: &mut W) -> Result<(), String> {
        let code_chars: Vec<char> = code.chars().collect();
        let mut pc = 0;
        let len = code_chars.len();
        let mut loop_stack = Vec::new();
        let mut ops_count = 0;

        // Precompute loop jumps
        let mut jumps = vec![0; len];
        for (i, &c) in code_chars.iter().enumerate() {
            if c == '[' {
                loop_stack.push(i);
            } else if c == ']' {
                if let Some(start) = loop_stack.pop() {
                    jumps[start] = i;
                    jumps[i] = start;
                } else {
                    return Err(format!("Unmatched ']' at position {}", i));
                }
            }
        }
        if !loop_stack.is_empty() {
            return Err(format!("Unmatched '[' at position {}", loop_stack[0]));
        }

        while pc < len {
            // Debug check
            if self.debug_rx.is_some() {
                ops_count += 1;
                if ops_count % 100 == 0 { // Check every 100 ops
                    if let Some(rx) = &self.debug_rx {
                        if let Ok(DebugRequest::GetState) = rx.try_recv() {
                            // Send snapshot (first 256 bytes)
                            let snapshot_len = self.memory.len().min(256);
                            let snapshot = self.memory[..snapshot_len].to_vec();
                            let state = DebugState {
                                memory_snapshot: snapshot,
                                pointer: self.pointer,
                                pc,
                            };
                            if let Some(tx) = &self.debug_tx {
                                let _ = tx.send(state);
                            }
                        }
                    }
                }
            }

            match code_chars[pc] {
                '>' => {
                    self.pointer += 1;
                    if self.pointer >= self.memory.len() {
                        if self.pointer >= self.max_memory {
                            return Err(format!("Max memory limit ({} bytes) exceeded", self.max_memory));
                        }
                        // Expand memory
                        let new_len = (self.memory.len() * 2).min(self.max_memory).max(self.pointer + 1);
                        self.memory.resize(new_len, 0);
                    }
                }
                '<' => {
                    if self.pointer == 0 {
                        self.pointer = self.memory.len() - 1;
                    } else {
                        self.pointer -= 1;
                    }
                }
                '+' => {
                    self.memory[self.pointer] = self.memory[self.pointer].wrapping_add(1);
                }
                '-' => {
                    self.memory[self.pointer] = self.memory[self.pointer].wrapping_sub(1);
                }
                '.' => {
                    write!(output, "{}", (self.memory[self.pointer] as u8) as char).map_err(|e| e.to_string())?;
                    output.flush().map_err(|e| e.to_string())?;
                }
                ',' => {
                    let mut buffer = [0; 1];
                    if input.read(&mut buffer).map_err(|e| e.to_string())? > 0 {
                        self.memory[self.pointer] = buffer[0] as Cell;
                    } else {
                        self.memory[self.pointer] = 0;
                    }
                }
                '[' => {
                    if self.memory[self.pointer] == 0 {
                        pc = jumps[pc];
                    }
                }
                ']' => {
                    if self.memory[self.pointer] != 0 {
                        pc = jumps[pc];
                    }
                }
                _ => {}
            }
            pc += 1;
        }
        Ok(())
    }
}
