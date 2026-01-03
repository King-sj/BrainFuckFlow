use std::io::{self, Read, Write};
use crate::Cell;

pub struct Interpreter {
    memory: Vec<Cell>,
    pointer: usize,
}

impl Interpreter {
    pub fn new(memory_size: usize) -> Self {
        Interpreter {
            memory: vec![0; memory_size],
            pointer: 0,
        }
    }

    pub fn run<R: Read, W: Write>(&mut self, code: &str, input: &mut R, output: &mut W) -> Result<(), String> {
        let code_chars: Vec<char> = code.chars().collect();
        let mut pc = 0;
        let len = code_chars.len();
        let mut loop_stack = Vec::new();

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
            match code_chars[pc] {
                '>' => {
                    self.pointer = (self.pointer + 1) % self.memory.len();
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
