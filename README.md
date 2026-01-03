# BrainFuckFlow (bf_flow)

BrainFuckFlow 是一个基于 Rust 的 BrainFuck 工具链，包含一个高性能解释器和一个能够将类汇编语言 (ASM) 编译为 BrainFuck 代码的编译器。

## 功能特性

- **BrainFuck 解释器**: 支持标准 BrainFuck 语法，优化了 I/O 处理。
- **ASM 编译器**: 支持变量、算术运算、条件跳转等高级特性，自动生成 BrainFuck 代码。
- **测试套件**: 包含完整的集成测试框架，支持 `.bf` 和 `.asm` 文件的自动化测试。

## 快速开始

### 安装

确保你已经安装了 [Rust](https://www.rust-lang.org/)。

```bash
git clone https://github.com/your-username/bf_flow.git
cd bf_flow
cargo build --release
```

### 使用方法

#### 1. 运行 BrainFuck 代码

```bash
cargo run -- run path/to/script.bf
```

#### 2. 编译 ASM 代码

```bash
# 将 ASM 编译为 BF
cargo run -- compile path/to/source.asm > output.bf

# 运行生成的 BF
cargo run -- run output.bf
```

## 文档

- [ASM 语言指南](docs/asm_guide.md): 了解如何编写汇编代码。
- [设计文档](docs/design.md): 了解编译器内部实现原理和内存布局。

## 示例

在 `tests/asm/` 目录下可以找到更多示例。

**循环打印 A, B, C:**

```asm
MOV 0, #3   ; 计数器
MOV 1, #65  ; 'A'
LOOP:
    OUT 1
    ADD 1, #1
    SUB 0, #1
    JNZ LOOP
HLT
```

## 开发与测试

运行所有集成测试：

```bash
cargo test
```

## References
- [BrainFuck 语言介绍](https://esolangs.org/wiki/Brainfuck)
- [BrainFuck Algorithm](https://esolangs.org/wiki/Brainfuck_algorithms#x_=_0)