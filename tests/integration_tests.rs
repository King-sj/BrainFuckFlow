use bf_flow::bf;
use bf_flow::asm;
use std::fs;
use std::io::Cursor;
use std::path::Path;

#[test]
fn run_all_tests() {
    let mut total = 0;
    let mut passed = 0;
    let mut failed = 0;

    println!("\nRunning BF tests...");
    let bf_dir = Path::new("tests/bf");
    if bf_dir.exists() {
        for entry in fs::read_dir(bf_dir).expect("Failed to read tests/bf") {
            let entry = entry.expect("Failed to read entry");
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("bf") {
                total += 1;
                let test_name = path.file_stem().unwrap().to_string_lossy();
                let ans_path = path.with_extension("ans");

                if !ans_path.exists() {
                    println!("⚠️  {}: Missing .ans file", test_name);
                    failed += 1;
                    continue;
                }

                let code = fs::read_to_string(&path).expect("Failed to read bf file");
                let expected = fs::read_to_string(&ans_path).expect("Failed to read ans file");
                let in_path = path.with_extension("in");
                let input_data = if in_path.exists() {
                    fs::read(&in_path).expect("Failed to read in file")
                } else {
                    Vec::new()
                };

                match run_bf_test(&code, &input_data, &expected) {
                    Ok(_) => {
                        println!("✅ {}: Passed", test_name);
                        passed += 1;
                    },
                    Err(e) => {
                        println!("❌ {}: Failed - {}", test_name, e);
                        failed += 1;
                    }
                }
            }
        }
    }

    println!("\nRunning ASM tests...");
    let asm_dir = Path::new("tests/asm");
    if asm_dir.exists() {
        for entry in fs::read_dir(asm_dir).expect("Failed to read tests/asm") {
            let entry = entry.expect("Failed to read entry");
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("asm") {
                total += 1;
                let test_name = path.file_stem().unwrap().to_string_lossy();
                let ans_path = path.with_extension("ans");

                if !ans_path.exists() {
                    println!("⚠️  {}: Missing .ans file", test_name);
                    failed += 1;
                    continue;
                }

                let code = fs::read_to_string(&path).expect("Failed to read asm file");
                let expected = fs::read_to_string(&ans_path).expect("Failed to read ans file");
                let in_path = path.with_extension("in");
                let input_data = if in_path.exists() {
                    fs::read(&in_path).expect("Failed to read in file")
                } else {
                    Vec::new()
                };

                println!("Running test: {}", test_name);
                match run_asm_test(&code, &input_data, &expected) {
                    Ok(_) => {
                        println!("✅ {}: Passed", test_name);
                        passed += 1;
                    },
                    Err(e) => {
                        println!("❌ {}: Failed - {}", test_name, e);
                        failed += 1;
                    }
                }
            }
        }
    }

    println!("\n---------------------------------------------------");
    println!("Test Summary: Total: {}, Passed: {}, Failed: {}", total, passed, failed);
    println!("---------------------------------------------------");

    assert_eq!(failed, 0, "Some tests failed");
}

fn run_bf_test(code: &str, input_data: &[u8], expected: &str) -> Result<(), String> {
    let mut interpreter = bf::Interpreter::new(30000);
    let mut input = Cursor::new(input_data);
    let mut output = Vec::new();

    interpreter.run(code, &mut input, &mut output)?;

    let output_str = String::from_utf8(output).map_err(|e| e.to_string())?;
    if output_str.trim() != expected.trim() {
        return Err(format!("Expected '{}', got '{}'", expected.trim(), output_str.trim()));
    }
    Ok(())
}

fn run_asm_test(asm_code: &str, input_data: &[u8], expected: &str) -> Result<(), String> {
    let mut compiler = asm::Compiler::new();
    compiler.parse(asm_code)?;
    let bf_code = compiler.compile();
    run_bf_test(&bf_code, input_data, expected)
}
