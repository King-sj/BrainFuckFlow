use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum Operand {
    Address(usize),
    Immediate(u8),
}

#[derive(Debug, Clone)]
pub enum Instruction {
    Mov(Operand, Operand),
    Add(Operand, Operand),
    Sub(Operand, Operand),
    Mul(Operand, Operand),
    Div(Operand, Operand),
    Mod(Operand, Operand),
    In(Operand),
    Out(Operand),
    Jmp(String),
    Jz(String),
    Jnz(String),
    Hlt,
    Label(String),
}

pub struct Compiler {
    instructions: Vec<Instruction>,
}

impl Compiler {
    pub fn new() -> Self {
        Compiler {
            instructions: Vec::new(),
        }
    }

    pub fn parse(&mut self, source: &str) -> Result<(), String> {
        for line in source.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with(';') {
                continue;
            }

            // Split by whitespace, but handle commas attached to operands
            let raw_parts: Vec<&str> = line.split_whitespace().collect();
            let mut parts = Vec::new();

            for part in raw_parts {
                if part.starts_with(';') { break; } // Handle inline comments

                // Split by comma if present
                if part.contains(',') {
                    let subparts: Vec<&str> = part.split(',').filter(|s| !s.is_empty()).collect();
                    parts.extend(subparts);
                } else {
                    parts.push(part);
                }
            }

            if parts.is_empty() {
                continue;
            }

            let opcode = parts[0].to_uppercase();

            if opcode.ends_with(':') {
                let label = opcode.trim_end_matches(':').to_string();
                self.instructions.push(Instruction::Label(label));
                continue;
            }

            match opcode.as_str() {
                "MOV" => self.parse_binary_op(Instruction::Mov, &parts)?,
                "ADD" => self.parse_binary_op(Instruction::Add, &parts)?,
                "SUB" => self.parse_binary_op(Instruction::Sub, &parts)?,
                "MUL" => self.parse_binary_op(Instruction::Mul, &parts)?,
                "DIV" => self.parse_binary_op(Instruction::Div, &parts)?,
                "MOD" => self.parse_binary_op(Instruction::Mod, &parts)?,
                "IN" => self.parse_unary_op(Instruction::In, &parts)?,
                "OUT" => self.parse_unary_op(Instruction::Out, &parts)?,
                "JMP" => self.parse_jump(Instruction::Jmp, &parts)?,
                "JZ" => self.parse_jump(Instruction::Jz, &parts)?,
                "JNZ" => self.parse_jump(Instruction::Jnz, &parts)?,
                "HLT" => self.instructions.push(Instruction::Hlt),
                _ => return Err(format!("Unknown opcode: {}", opcode)),
            }
        }
        Ok(())
    }

    fn parse_operand(op: &str) -> Result<Operand, String> {
        if op.starts_with('#') {
            let val = op[1..].parse::<u8>().map_err(|_| "Invalid immediate")?;
            Ok(Operand::Immediate(val))
        } else {
            let addr = op.parse::<usize>().map_err(|_| "Invalid address")?;
            Ok(Operand::Address(addr))
        }
    }

    fn parse_binary_op<F>(&mut self,ctor: F, parts: &[&str]) -> Result<(), String>
    where F: Fn(Operand, Operand) -> Instruction {
        if parts.len() != 3 {
            return Err(format!("Invalid arguments for {}", parts[0]));
        }
        let dest = Self::parse_operand(parts[1].trim_matches(','))?;
        let src = Self::parse_operand(parts[2])?;
        self.instructions.push(ctor(dest, src));
        Ok(())
    }

    fn parse_unary_op<F>(&mut self, ctor: F, parts: &[&str]) -> Result<(), String>
    where F: Fn(Operand) -> Instruction {
        if parts.len() != 2 {
            return Err(format!("Invalid arguments for {}", parts[0]));
        }
        let op = Self::parse_operand(parts[1])?;
        self.instructions.push(ctor(op));
        Ok(())
    }

    fn parse_jump<F>(&mut self, ctor: F, parts: &[&str]) -> Result<(), String>
    where F: Fn(String) -> Instruction {
        if parts.len() != 2 {
            return Err(format!("Invalid arguments for {}", parts[0]));
        }
        self.instructions.push(ctor(parts[1].to_uppercase()));
        Ok(())
    }

    pub fn compile(&mut self) -> String {
        let mut clean_instructions = Vec::new();
        let mut label_map = HashMap::new();
        let mut pc_counter = 0;

        for inst in &self.instructions {
            if let Instruction::Label(name) = inst {
                label_map.insert(name.clone(), pc_counter);
            } else {
                clean_instructions.push(inst.clone());
                pc_counter += 1;
            }
        }

        let mut bf = String::new();

        // Memory layout:
        // 0: Zero (const)
        // 1: Tmp1 (PC Copy)
        // 2: Tmp2 (IsMatch)
        // 3: PC
        // 4: Flag (Executed?)
        // 5: Scratch1
        // 6: Scratch2
        // 7: Scratch3
        // 8+: User Memory

        let user_mem_offset = 12;

        // Helper to move pointer
        let move_to = |current: usize, target: usize| -> String {
            let diff = target as isize - current as isize;
            if diff > 0 {
                ">".repeat(diff as usize)
            } else {
                "<".repeat((-diff) as usize)
            }
        };

        // Helper to clear a cell
        let clear = |cell: usize| -> String {
            "[-]".to_string()
        };

        // Helper to set a cell to a value (destructive to cell)
        let set_val = |cell: usize, val: u8| -> String {
            format!("{}{}", clear(cell), "+".repeat(val as usize))
        };

        // Helper to add src to dest (non-destructive to src using temp)
        // src and dest are absolute cell indices
        // temp is a scratch cell index
        let add_cells = |dest: usize, src: usize, temp: usize| -> String {
            let mut s = String::new();
            // Move src to temp and dest (to preserve src)
            // But wait, we can just copy src to temp, then add temp to dest?
            // Copy src to temp (using dest as second temp? No, dest has value)
            // We need a copy primitive.
            // Copy A to B using C:
            // B[-]; C[-]; A[B+C+A-]; C[A+C-];

            // Let's define copy first.
            // copy(src, dest, temp)
            s
        };

        // We need a robust set of BF primitives.
        // Since we are generating a string, we can just append.

        // Helper to copy src to dest1 and dest2 (clearing them first is assumed done)
        let copy_to_two = |bf: &mut String, src: usize, dest1: usize, dest2: usize| {
            bf.push_str("[");
            bf.push_str(&move_ptr(src, dest1));
            bf.push_str("+");
            bf.push_str(&move_ptr(dest1, dest2));
            bf.push_str("+");
            bf.push_str(&move_ptr(dest2, src));
            bf.push_str("-]");
        };

        // Helper to move src to dest
        let move_val = |bf: &mut String, src: usize, dest: usize| {
            bf.push_str("[");
            bf.push_str(&move_ptr(src, dest));
            bf.push_str("+");
            bf.push_str(&move_ptr(dest, src));
            bf.push_str("-]");
        };

        // Start of program:
        // PC is already 0 (Cell 3).
        // Enter main loop.
        // We use a flag at Cell 4 to indicate if we should continue.
        // Actually, the outer loop is `+[ ... ]` and HLT breaks it.
        // But HLT needs to break the loop.
        // We can use Cell 0 as the loop condition? No, Cell 0 is Zero.
        // Let's use Cell 4 as "Running" flag.
        // Initialize Running = 1.

        bf.push_str(&move_to(0, 4));
        bf.push_str("+"); // Running = 1
        bf.push_str("["); // While Running

        // Current ptr: 4

        // Step 1: Copy PC (3) to Tmp1 (1) using Tmp2 (2) as temp
        // PC is preserved.
        bf.push_str(&move_to(4, 1)); bf.push_str("[-]"); // Clear Tmp1
        bf.push_str(&move_to(1, 2)); bf.push_str("[-]"); // Clear Tmp2
        bf.push_str(&move_to(2, 3)); // Go to PC
        copy_to_two(&mut bf, 3, 1, 2); // PC -> Tmp1, Tmp2
        bf.push_str(&move_to(3, 2)); // Go to Tmp2
        move_val(&mut bf, 2, 3); // Tmp2 -> PC (Restore PC)

        // Step 2: Set Flag (4) = 1 (Not Executed Yet for this cycle? No, we use Flag as Running)
        // We need another flag "ExecutedThisCycle". Let's use Cell 5 (Scratch1).
        // 5: Executed
        bf.push_str(&move_to(2, 5)); bf.push_str("[-]+"); // Executed = 1

        // Current ptr: 5

        for (i, inst) in clean_instructions.iter().enumerate() {
            // Check if Tmp1 (1) == 0
            // We are at 5.
            bf.push_str(&move_to(5, 1));

            // If Tmp1 is 0, we might execute.
            // Logic:
            // Tmp2 (2) = 1
            // Tmp1 [ Tmp2 = 0; Tmp1 [-] ] (Destructive check? No, we need to decrement Tmp1 later if not 0)
            // But we are iterating.
            // If Tmp1 is 0, it means PC == i.
            // If Tmp1 is not 0, it means PC != i (assuming we decremented it for previous steps).

            // Wait, the "decrement Tmp1" strategy relies on Tmp1 starting at PC and being decremented `i` times.
            // So at step `i`, Tmp1 = PC - i.
            // If Tmp1 == 0, then PC == i.

            // Check if Tmp1 is 0.
            // We need a non-destructive check or restore.
            // Copy Tmp1 to Tmp2 (2) using Tmp3 (6).
            bf.push_str(&move_to(1, 2)); bf.push_str("[-]");
            bf.push_str(&move_to(2, 6)); bf.push_str("[-]");
            bf.push_str(&move_to(6, 1));
            copy_to_two(&mut bf, 1, 2, 6); // Tmp1 -> Tmp2, Tmp3
            bf.push_str(&move_to(1, 6)); // Go to Tmp3
            move_val(&mut bf, 6, 1); // Tmp3 -> Tmp1 (Restore)

            // Now Tmp2 has the value. Check if Tmp2 is 0.
            // Result in Tmp3 (6).
            // Tmp3 = 1;
            // Tmp2 [ Tmp3 = 0; Tmp2 [-] ]
            bf.push_str(&move_to(6, 6)); bf.push_str("[-]+"); // Tmp3 = 1
            bf.push_str(&move_to(6, 2));
            bf.push_str("[>>>>[-]<<<<-]"); // If Tmp2 != 0, Tmp3 = 0. Also clear Tmp2.
            // Wait, >>>> from 2 is 6. Correct.

            // Now Tmp3 (6) is 1 if PC == i, else 0.

            // We also need to check if Executed (5) is 1.
            // We want DoExecute = Tmp3 AND Executed.
            // Result in Tmp2 (2).
            bf.push_str(&move_to(2, 2)); bf.push_str("[-]");

            // If Tmp3 (6) { If Executed (5) { Tmp2 = 1 } }
            bf.push_str(&move_to(2, 6));
            bf.push_str("["); // If Tmp3
            bf.push_str("<"); // Go to 5
            bf.push_str("["); // If Executed
            bf.push_str("<<<+>>>"); // Tmp2 (2) = 1
            bf.push_str("[-]"); // Clear Executed (Set to 0, so we don't execute again this cycle)
            bf.push_str("]"); // End If Executed
            bf.push_str(">"); // Back to 6
            bf.push_str("[-]"); // Clear Tmp3
            bf.push_str("]"); // End If Tmp3

            // Now Tmp2 (2) is 1 if we should execute instruction `i`.

            // Generate code for instruction `i` inside `Tmp2 [ ... ]`
            bf.push_str(&move_to(6, 2));
            bf.push_str("[");

            // EXECUTE INSTRUCTION
            // Note: We are inside a loop on Tmp2 (2). Tmp2 is 1.
            // We must ensure Tmp2 is 0 at the end of this block to exit loop.
            // AND we must perform the operation.

            // We need to be careful about pointer location.
            // Inside here, we can move anywhere, but must return to 2.

            match inst {
                Instruction::Hlt => {
                    // Set Running (4) = 0
                    bf.push_str(&move_to(2, 4));
                    bf.push_str("[-]");
                    bf.push_str(&move_to(4, 2));
                },
                Instruction::Jmp(label) => {
                    if let Some(&addr) = label_map.get(label) {
                        // Set PC (3) = addr
                        bf.push_str(&move_to(2, 3));
                        bf.push_str("[-]"); // Clear PC
                        bf.push_str(&"+".repeat(addr)); // Set PC
                        bf.push_str(&move_to(3, 2));
                    }
                },
                Instruction::Jz(label) => {
                    if let Some(&addr) = label_map.get(label) {
                        // Default: PC++
                        bf.push_str(&move_to(2, 3));
                        bf.push_str("+");
                        bf.push_str(&move_to(3, 2));

                        // If ZeroFlag (7) is 1, PC = addr.
                        bf.push_str(&move_to(2, 7));
                        bf.push_str("["); // If ZeroFlag
                        bf.push_str(&move_to(7, 3));
                        bf.push_str("[-]");
                        bf.push_str(&"+".repeat(addr));
                        bf.push_str(&move_to(3, 7));
                        bf.push_str("[-]"); // Clear ZeroFlag
                        bf.push_str("]");
                        bf.push_str(&move_to(7, 2));
                    }
                },
                Instruction::Jnz(label) => {
                    if let Some(&addr) = label_map.get(label) {
                        // Default: PC++
                        bf.push_str(&move_to(2, 3));
                        bf.push_str("+");
                        bf.push_str(&move_to(3, 2));

                        // If ZeroFlag (7) is 0, PC = addr.
                        // Logic:
                        // Temp = 1.
                        // ZeroFlag [ Temp = 0; ZeroFlag [-] ] (Destructive)
                        // If Temp: PC = addr.

                        bf.push_str(&move_to(2, 6));
                        bf.push_str("[-]+"); // Scratch2 = 1
                        bf.push_str(&move_to(6, 7));
                        bf.push_str("["); // If ZeroFlag != 0
                        bf.push_str(&move_to(7, 6));
                        bf.push_str("[-]"); // Scratch2 = 0
                        bf.push_str(&move_to(6, 7));
                        bf.push_str("[-]"); // Clear ZeroFlag
                        bf.push_str("]");

                        // Now Scratch2 is 1 if ZeroFlag was 0.
                        bf.push_str(&move_to(7, 6));
                        bf.push_str("["); // If Scratch2
                        bf.push_str(&move_to(6, 3));
                        bf.push_str("[-]");
                        bf.push_str(&"+".repeat(addr));
                        bf.push_str(&move_to(3, 6));
                        bf.push_str("[-]");
                        bf.push_str("]");
                        bf.push_str(&move_to(6, 2));
                    }
                },
                Instruction::Mov(dest, src) => {
                    let d_idx = resolve_addr(dest, user_mem_offset);
                    match src {
                        Operand::Immediate(val) => {
                            // Set d_idx to val
                            bf.push_str(&move_to(2, d_idx));
                            bf.push_str("[-]");
                            bf.push_str(&"+".repeat(*val as usize));
                            bf.push_str(&move_to(d_idx, 2));
                        }
                        Operand::Address(s_addr) => {
                            let s_idx = user_mem_offset + s_addr;
                            copy_cell(&mut bf, s_idx, d_idx, 6, 2);
                        }
                    }
                },
                Instruction::Add(dest, src) => {
                    let d_idx = resolve_addr(dest, user_mem_offset);
                    match src {
                        Operand::Immediate(val) => {
                            bf.push_str(&move_to(2, d_idx));
                            bf.push_str(&"+".repeat(*val as usize));
                            bf.push_str(&move_to(d_idx, 2));
                        }
                        Operand::Address(s_addr) => {
                            let s_idx = user_mem_offset + s_addr;
                            copy_cell(&mut bf, s_idx, 6, 7, 2);
                            bf.push_str(&move_to(2, 6));
                            bf.push_str("[");
                            bf.push_str(&move_to(6, d_idx));
                            bf.push_str("+");
                            bf.push_str(&move_to(d_idx, 6));
                            bf.push_str("-]");
                            bf.push_str(&move_to(6, 2));
                        }
                    }
                    update_zero_flag(&mut bf, d_idx, 7, 6, 2);
                },
                Instruction::Sub(dest, src) => {
                    let d_idx = resolve_addr(dest, user_mem_offset);
                    match src {
                        Operand::Immediate(val) => {
                            bf.push_str(&move_to(2, d_idx));
                            bf.push_str(&"-".repeat(*val as usize));
                            bf.push_str(&move_to(d_idx, 2));
                        }
                        Operand::Address(s_addr) => {
                            let s_idx = user_mem_offset + s_addr;
                            copy_cell(&mut bf, s_idx, 6, 7, 2);
                            bf.push_str(&move_to(2, 6));
                            bf.push_str("[");
                            bf.push_str(&move_to(6, d_idx));
                            bf.push_str("-");
                            bf.push_str(&move_to(d_idx, 6));
                            bf.push_str("-]");
                            bf.push_str(&move_to(6, 2));
                        }
                    }
                    update_zero_flag(&mut bf, d_idx, 7, 6, 2);
                },
                Instruction::Mul(dest, src) => {
                    let d_idx = resolve_addr(dest, user_mem_offset);
                    // Scratch: 5, 6, 7, 8, 9, 10, 11
                    // Use 5 (S1) for dest copy
                    // Use 6 (S2) for src copy
                    // Use 7 (S3) for temp

                    // Copy dest to S1 (5), clear dest
                    copy_cell(&mut bf, d_idx, 5, 7, 2);
                    bf.push_str(&move_to(2, d_idx));
                    bf.push_str("[-]"); // Clear dest (it will accumulate result)
                    bf.push_str(&move_to(d_idx, 2));

                    // Resolve src to S2 (6)
                    match src {
                        Operand::Immediate(val) => {
                            bf.push_str(&move_to(2, 6));
                            bf.push_str("[-]");
                            bf.push_str(&"+".repeat(*val as usize));
                            bf.push_str(&move_to(6, 2));
                        }
                        Operand::Address(s_addr) => {
                            let s_idx = user_mem_offset + s_addr;
                            copy_cell(&mut bf, s_idx, 6, 7, 2);
                        }
                    }

                    // Loop S1 (5)
                    bf.push_str(&move_to(2, 5));
                    bf.push_str("[");

                    // Add S2 (6) to dest (d_idx) non-destructively using S3 (7)
                    bf.push_str(&move_to(5, 6));
                    bf.push_str("[");
                    bf.push_str(&move_to(6, d_idx));
                    bf.push_str("+");
                    bf.push_str(&move_to(d_idx, 7));
                    bf.push_str("+");
                    bf.push_str(&move_to(7, 6));
                    bf.push_str("-]");
                    // Restore S2 from S3
                    bf.push_str(&move_to(6, 7));
                    bf.push_str("[");
                    bf.push_str(&move_to(7, 6));
                    bf.push_str("+");
                    bf.push_str(&move_to(6, 7));
                    bf.push_str("-]");

                    bf.push_str(&move_to(7, 5));
                    bf.push_str("-]"); // Decrement S1
                    bf.push_str(&move_to(5, 2));

                    // Clear S2 (6)
                    bf.push_str(&move_to(2, 6));
                    bf.push_str("[-]");
                    bf.push_str(&move_to(6, 2));

                    update_zero_flag(&mut bf, d_idx, 7, 6, 2);
                },
                Instruction::Div(dest, src) => {
                    // dest = dest / src
                    let d_idx = resolve_addr(dest, user_mem_offset);
                    // S1(5)=N, S2(6)=Quotient, S3(7)=Counter, S4(8)=Divisor, S5(9)=Temp

                    // Copy dest to S1(5), clear dest
                    copy_cell(&mut bf, d_idx, 5, 7, 2);
                    bf.push_str(&move_to(2, d_idx));
                    bf.push_str("[-]");
                    bf.push_str(&move_to(d_idx, 2));

                    // Resolve src to S4(8)
                    match src {
                        Operand::Immediate(val) => {
                            bf.push_str(&move_to(2, 8));
                            bf.push_str("[-]");
                            bf.push_str(&"+".repeat(*val as usize));
                            bf.push_str(&move_to(8, 2));
                        }
                        Operand::Address(s_addr) => {
                            let s_idx = user_mem_offset + s_addr;
                            copy_cell(&mut bf, s_idx, 8, 7, 2);
                        }
                    }

                    // Copy S4(8) to S3(7) (Counter)
                    copy_cell(&mut bf, 8, 7, 9, 2);

                    // Loop S1(5) (N)
                    bf.push_str(&move_to(2, 5));
                    bf.push_str("[");

                    // Decrement S3(7)
                    bf.push_str(&move_to(5, 7));
                    bf.push_str("-");

                    // Check if S3(7) is 0
                    bf.push_str(&move_to(7, 2));
                    copy_cell(&mut bf, 7, 9, 10, 2);

                    // IsZero (S10) = 1
                    bf.push_str(&move_to(2, 10));
                    bf.push_str("[-]+");

                    // If S9 (copy of S3) != 0, IsZero = 0
                    bf.push_str(&move_to(10, 9));
                    bf.push_str("[");
                    bf.push_str(&move_to(9, 10));
                    bf.push_str("[-]");
                    bf.push_str(&move_to(10, 9));
                    bf.push_str("[-]");
                    bf.push_str("]");

                    // If IsZero (S10)
                    bf.push_str(&move_to(9, 10));
                    bf.push_str("[");
                    // Increment Quotient S2(6)
                    bf.push_str(&move_to(10, 6));
                    bf.push_str("+");
                    // Restore Counter S3(7) from Divisor S4(8)
                    bf.push_str(&move_to(6, 2));
                    copy_cell(&mut bf, 8, 7, 9, 2);

                    bf.push_str(&move_to(2, 10));
                    bf.push_str("[-]"); // Clear IsZero
                    bf.push_str("]");

                    bf.push_str(&move_to(10, 5));
                    bf.push_str("-]"); // Decrement S1
                    bf.push_str(&move_to(5, 2));

                    // Move Quotient S2(6) to dest
                    copy_cell(&mut bf, 6, d_idx, 7, 2);

                    // Clear temps
                    bf.push_str(&move_to(2, 5)); bf.push_str("[-]");
                    bf.push_str(&move_to(5, 6)); bf.push_str("[-]");
                    bf.push_str(&move_to(6, 7)); bf.push_str("[-]");
                    bf.push_str(&move_to(7, 8)); bf.push_str("[-]");
                    bf.push_str(&move_to(8, 2));

                    update_zero_flag(&mut bf, d_idx, 7, 6, 2);
                },
                Instruction::Mod(dest, src) => {
                    // dest = dest % src
                    let d_idx = resolve_addr(dest, user_mem_offset);
                    // S1(5)=N, S2(6)=Quotient, S3(7)=Counter, S4(8)=Divisor, S5(9)=Temp

                    // Copy dest to S1(5), clear dest
                    copy_cell(&mut bf, d_idx, 5, 7, 2);
                    bf.push_str(&move_to(2, d_idx));
                    bf.push_str("[-]");
                    bf.push_str(&move_to(d_idx, 2));

                    // Resolve src to S4(8)
                    match src {
                        Operand::Immediate(val) => {
                            bf.push_str(&move_to(2, 8));
                            bf.push_str("[-]");
                            bf.push_str(&"+".repeat(*val as usize));
                            bf.push_str(&move_to(8, 2));
                        }
                        Operand::Address(s_addr) => {
                            let s_idx = user_mem_offset + s_addr;
                            copy_cell(&mut bf, s_idx, 8, 7, 2);
                        }
                    }

                    // Copy S4(8) to S3(7) (Counter)
                    copy_cell(&mut bf, 8, 7, 9, 2);

                    // Loop S1(5) (N)
                    bf.push_str(&move_to(2, 5));
                    bf.push_str("[");

                    // Decrement S3(7)
                    bf.push_str(&move_to(5, 7));
                    bf.push_str("-");

                    // Check if S3(7) is 0
                    bf.push_str(&move_to(7, 2));
                    copy_cell(&mut bf, 7, 9, 10, 2);

                    // IsZero (S10) = 1
                    bf.push_str(&move_to(2, 10));
                    bf.push_str("[-]+");

                    // If S9 (copy of S3) != 0, IsZero = 0
                    bf.push_str(&move_to(10, 9));
                    bf.push_str("[");
                    bf.push_str(&move_to(9, 10));
                    bf.push_str("[-]");
                    bf.push_str(&move_to(10, 9));
                    bf.push_str("[-]");
                    bf.push_str("]");

                    // If IsZero (S10)
                    bf.push_str(&move_to(9, 10));
                    bf.push_str("[");
                    // Restore Counter S3(7) from Divisor S4(8)
                    bf.push_str(&move_to(10, 2));
                    copy_cell(&mut bf, 8, 7, 9, 2);

                    bf.push_str(&move_to(2, 10));
                    bf.push_str("[-]"); // Clear IsZero
                    bf.push_str("]");

                    bf.push_str(&move_to(10, 5));
                    bf.push_str("-]"); // Decrement S1
                    bf.push_str(&move_to(5, 2));

                    // Remainder = S4(8) - S3(7)
                    // Copy S4 to dest
                    copy_cell(&mut bf, 8, d_idx, 9, 2);
                    // Subtract S3 from dest
                    // Copy S3 to S9
                    copy_cell(&mut bf, 7, 9, 10, 2);
                    // Subtract S9 from dest
                    bf.push_str(&move_to(2, 9));
                    bf.push_str("[");
                    bf.push_str(&move_to(9, d_idx));
                    bf.push_str("-");
                    bf.push_str(&move_to(d_idx, 9));
                    bf.push_str("-]");
                    bf.push_str(&move_to(9, 2));

                    // Clear temps
                    bf.push_str(&move_to(2, 5)); bf.push_str("[-]");
                    bf.push_str(&move_to(5, 6)); bf.push_str("[-]");
                    bf.push_str(&move_to(6, 7)); bf.push_str("[-]");
                    bf.push_str(&move_to(7, 8)); bf.push_str("[-]");
                    bf.push_str(&move_to(8, 2));

                    update_zero_flag(&mut bf, d_idx, 7, 6, 2);
                },
                Instruction::In(dest) => {
                    let d_idx = resolve_unary(dest, user_mem_offset);
                    bf.push_str(&move_to(2, d_idx));
                    bf.push_str(",");
                    bf.push_str(&move_to(d_idx, 2));
                },
                Instruction::Out(src) => {
                    let s_idx = resolve_unary(src, user_mem_offset);
                    bf.push_str(&move_to(2, s_idx));
                    bf.push_str(".");
                    bf.push_str(&move_to(s_idx, 2));
                },
                _ => {} // Implement others as needed
            }

            // If not JMP/JZ/JNZ/HLT, we need to increment PC.
            // But we do that at the end of the loop if Executed is 0?
            // No, if we executed, we set Executed=0.
            // If we executed a JMP, PC is already set.
            // If we executed a normal instruction, we need to increment PC.
            // How do we know if it was a JMP?
            // We can handle PC increment inside the instruction block for normal ops.

            match inst {
                Instruction::Jmp(_) | Instruction::Jz(_) | Instruction::Jnz(_) | Instruction::Hlt => {},
                _ => {
                    // PC++
                    bf.push_str(&move_to(2, 3));
                    bf.push_str("+");
                    bf.push_str(&move_to(3, 2));
                }
            }

            // End of execution block
            bf.push_str("[-]"); // Clear Tmp2 to exit loop
            bf.push_str("]"); // End Tmp2 loop

            // Decrement Tmp1 (1) for next iteration check
            bf.push_str(&move_to(2, 1));
            bf.push_str("-");

            // Move back to 5 for next iteration
            bf.push_str(&move_to(1, 5));
        }

        // End of instruction loop

        // Check Executed (5). If it is still 1, it means no instruction matched PC.
        // This implies PC is out of bounds. We should probably HLT.
        // We are at 5.
        bf.push_str("["); // If Executed == 1
        bf.push_str(&move_to(5, 4));
        bf.push_str("[-]"); // Clear Running (4) -> HLT
        bf.push_str(&move_to(4, 5));
        bf.push_str("[-]"); // Clear Executed
        bf.push_str("]");

        bf.push_str(&move_to(5, 4));
        bf.push_str("]"); // End While Running

        bf
    }
}

fn resolve_addr(op: &Operand, offset: usize) -> usize {
    match op {
        Operand::Address(a) => offset + a,
        Operand::Immediate(_) => panic!("Expected address, found immediate"),
    }
}

fn resolve_unary(op: &Operand, offset: usize) -> usize {
    resolve_addr(op, offset)
}

fn copy_cell(bf: &mut String, src: usize, dest: usize, temp: usize, current: usize) {
    // Move to dest, clear it
    bf.push_str(&move_ptr(current, dest));
    bf.push_str("[-]");
    // Move to temp, clear it
    bf.push_str(&move_ptr(dest, temp));
    bf.push_str("[-]");
    // Move to src
    bf.push_str(&move_ptr(temp, src));
    // Copy src to dest and temp
    bf.push_str("[");
    bf.push_str(&move_ptr(src, dest));
    bf.push_str("+");
    bf.push_str(&move_ptr(dest, temp));
    bf.push_str("+");
    bf.push_str(&move_ptr(temp, src));
    bf.push_str("-]");
    // Restore src from temp
    bf.push_str(&move_ptr(src, temp));
    bf.push_str("[");
    bf.push_str(&move_ptr(temp, src));
    bf.push_str("+");
    bf.push_str(&move_ptr(src, temp));
    bf.push_str("-]");
    // Return to current (which was passed as arg, but we are at temp)
    bf.push_str(&move_ptr(temp, current));
}

fn update_zero_flag(bf: &mut String, val_idx: usize, flag_idx: usize, temp_idx: usize, current: usize) {
    // Set Flag = 1 (Assume Zero)
    bf.push_str(&move_ptr(current, flag_idx));
    bf.push_str("[-]+");

    // Copy val_idx to temp_idx (6) using Cell 5 (Executed, which is 0 here) as temp
    copy_cell(bf, val_idx, temp_idx, 5, flag_idx);

    // If temp_idx != 0, set Flag = 0
    bf.push_str(&move_ptr(flag_idx, temp_idx));
    bf.push_str("[");
    bf.push_str(&move_ptr(temp_idx, flag_idx));
    bf.push_str("[-]"); // Flag = 0
    bf.push_str(&move_ptr(flag_idx, temp_idx));
    bf.push_str("[-]"); // Clear temp
    bf.push_str("]");

    bf.push_str(&move_ptr(temp_idx, current));
}

fn move_ptr(from: usize, to: usize) -> String {
    let diff = to as isize - from as isize;
    if diff > 0 {
        ">".repeat(diff as usize)
    } else {
        "<".repeat((-diff) as usize)
    }
}

