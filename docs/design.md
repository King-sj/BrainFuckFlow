# 设计文档

## 架构概览

BF Flow 包含两个主要组件：
1. **BrainFuck 解释器 (`src/bf.rs`)**: 一个标准的 BrainFuck 解释器，支持标准指令集。
2. **ASM 编译器 (`src/asm.rs`)**: 将自定义的汇编语言编译为 BrainFuck 代码。

## 编译器设计

由于 BrainFuck 只有简单的内存操作和循环，实现汇编指令（特别是任意跳转）需要构建一个虚拟机器模型。

### 内存布局 (Memory Layout)

编译器在 BrainFuck 的纸带上预留了前 32 个单元作为寄存器和临时变量，用户数据从第 32 个单元开始。

| 索引 | 名称 | 用途 |
| :--- | :--- | :--- |
| 0 | Zero | 常量 0，用于清零操作的基准 |
| 1 | Tmp1 | 临时变量，常用于 PC 比较 |
| 2 | Tmp2 | 临时变量，常用于条件判断结果 |
| 3 | PC | 程序计数器 (Program Counter) |
| 4 | Flag | 运行状态标志 (1=Running, 0=Halt) |
| 5 | Scratch1 | 通用暂存器 1 |
| 6 | Scratch2 | 通用暂存器 2 |
| 7 | Scratch3 | 通用暂存器 3 |
| 8-31 | Reserved | 保留供编译器内部使用 (更多暂存器) |
| 32+ | User | 用户内存空间 (对应 ASM 中的地址 0, 1, ...) |

### 运行模型

生成的 BrainFuck 代码遵循 "Fetch-Decode-Execute" 循环的变体：

1. **初始化**: 设置 `Running` 标志为 1。
2. **主循环**: 只要 `Running` 为 1，就执行循环体。
3. **指令匹配**:
   - 在循环体内，代码会遍历所有编译后的指令。
   - 对于每条指令，计算 `Diff = PC - Instruction_Index`。
   - 如果 `Diff == 0`，则执行该指令对应的 BrainFuck 代码块。
4. **PC 更新**:
   - 大多数指令执行后，PC 自增 1。
   - 跳转指令 (`JMP`, `JZ`, `JNZ`) 会根据条件直接修改 PC 的值。

### 翻译方案 (Translation Scheme)

#### 基础操作
- **MOV dest, src**: 将 `src` 的值复制到 `dest`。如果 `src` 是立即数，直接设置；如果是地址，则进行内存复制。
- **ADD/SUB**: 利用 BrainFuck 的 `+` 和 `-`，配合临时单元实现非破坏性加减。
- **IO**: 映射到 `.` 和 `,`。

#### 控制流
控制流是 BrainFuck 中最难实现的部分。我们不使用 BrainFuck 原生的 `[]` 循环来直接对应 ASM 的循环，而是通过修改 `PC` 寄存器来实现任意跳转。

- **JMP label**: `PC = label_address`
- **JZ label**: 如果最近操作结果（或指定寄存器）为 0，则 `PC = label_address`，否则 `PC++`。
- **JNZ label**: 如果最近操作结果不为 0，则 `PC = label_address`，否则 `PC++`。

*注意：为了支持条件跳转，算术指令通常会更新一个隐含的 Zero Flag (位于 Scratch 区域)。*
