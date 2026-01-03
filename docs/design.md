# 设计文档

## 架构概览

BF Flow 包含两个主要组件：
1. **BrainFuck 解释器 (`src/bf.rs`)**: 一个标准的 BrainFuck 解释器，支持标准指令集。
2. **ASM 编译器 (`src/asm.rs`)**: 将自定义的汇编语言编译为 BrainFuck 代码。

## 编译器设计

由于 BrainFuck 只有简单的内存操作和循环，实现汇编指令（特别是任意跳转）需要构建一个虚拟机器模型。

### 1. 虚拟机器 (Virtual Machine)

BrainFuck 本质上是一个图灵完备的机器，但缺乏随机访问内存 (RAM) 和任意跳转 (GOTO) 的能力。为了支持汇编语言的特性，我们在 BrainFuck 之上构建了一个简单的虚拟机。

#### 内存布局 (Memory Layout)

编译器在 BrainFuck 的纸带上预留了前 32 个单元作为寄存器和临时变量，用户数据从第 32 个单元开始。

| 索引 | 名称 | 用途 |
| :--- | :--- | :--- |
| 0 | Zero | 常量 0，用于清零操作的基准 |
| 1 | Tmp1 | 临时变量，用于指令分发 (PC 倒计数) |
| 2 | Tmp2 | 临时变量，用于逻辑判断和临时存储 |
| 3 | PC | 程序计数器 (Program Counter) |
| 4 | Running | 运行状态标志 (1=Running, 0=Halt) |
| 5 | Executed | 标志当前周期是否已执行指令 |
| 6-15 | Scratch | 通用暂存器 (S1-S10)，用于算术运算的中间结果 |
| 16-31 | Reserved | 保留区域 |
| 32+ | User | 用户内存空间 (对应 ASM 中的地址 0, 1, ...) |

### 2. 运行模型 (Execution Model)

生成的 BrainFuck 代码遵循 "Fetch-Decode-Execute" 循环的变体。由于 BrainFuck 无法直接跳转到动态计算的地址，我们使用**线性扫描 (Linear Scan)** 的方式来模拟跳转。

#### 主循环结构

```
初始化 Running = 1
While Running (Cell 4):
    1. 复制 PC (Cell 3) 到 Tmp1 (Cell 1)
    2. 设置 Executed (Cell 5) = 1
    3. 遍历所有指令 (Instruction Loop):
        对于每条指令 I (索引为 i):
            a. 检查 Tmp1 是否为 0 (即 PC == i)
            b. 检查 Executed 是否为 1
            c. 如果 (Tmp1 == 0 AND Executed == 1):
                - 执行指令 I 的逻辑
                - 设置 Executed = 0 (防止后续指令误执行)
                - 更新 PC (通常 PC++)
            d. Tmp1-- (为下一条指令做准备)
    4. 检查 Executed:
        - 如果 Executed 仍为 1，说明 PC 超出范围，强制 Halt。
```

这种设计的核心在于 `Tmp1`。在第 `i` 次迭代时，`Tmp1` 的值实际上是 `Initial_PC - i`。如果 `Tmp1` 为 0，说明 `Initial_PC == i`，即当前应该执行第 `i` 条指令。

### 3. 翻译方案 (Translation Scheme)

#### 基础操作
- **MOV dest, src**:
  - 清空 `dest`。
  - 将 `src` 的值非破坏性地复制到 `dest` (利用暂存器)。
- **ADD/SUB**:
  - 利用 BrainFuck 的 `+` 和 `-`。
  - 同样需要非破坏性地读取 `src`。
- **IO**:
  - 映射到 `.` 和 `,`。

#### 高级算术运算

由于 BrainFuck 只有加减法，乘除模运算需要通过算法模拟：

- **MUL (乘法)**: 使用重复加法算法。
  - `dest = dest * src` 的过程：
    - 清空一个暂存器 `result`。
    - 使用外层循环遍历 `dest`，对每次迭代：
      - 内层循环将 `src` 加到 `result`。
      - 清空 `src` 并恢复其原始值。
    - 最终 `result` = `dest * src`。
  - 时间复杂度: O(M × N)，其中 M, N 是操作数的大小。

- **DIV (除法)**: 使用试除法 (Trial Division)。
  - `dest = dest / src` 的过程：
    - 维护 `quotient` 和 `counter` 两个暂存器。
    - 外层循环遍历被除数 (dest)。
    - 内层循环比较：`counter < src` 时，`counter++`。
    - 当 `counter == src` 时，`quotient++`，重置 `counter`。
    - 循环结束后，`quotient` 为商。
  - 时间复杂度: O(N)，其中 N 是被除数的大小。

- **MOD (取模)**: 类似除法。
  - 算法与除法相同，但返回 `counter` (即余数) 而不是 `quotient`。
  - 当 `counter == src` 时重置 `counter` 为 0，最后剩余的 `counter` 值即为余数。

#### 控制流

控制流是 BrainFuck 中最难实现的部分。我们不使用 BrainFuck 原生的 `[]` 循环来直接对应 ASM 的循环，而是通过修改 `PC` 寄存器来实现任意跳转。

- **JMP label**:
  - 编译器在第一遍扫描时记录所有 Label 的指令索引。
  - 生成代码时，直接将 PC 设置为目标 Label 的索引。
  - 代码: 清零 PC，加上目标索引的常数值。

- **JZ/JNZ (条件跳转)**:
  - 依赖 **Zero Flag**。
  - 每次算术运算后，编译器会设置 Zero Flag (通过非破坏性检查目标单元是否为 0)。
  - `JZ target`: 如果 Zero Flag == 1（结果为 0），PC = target；否则 PC++。
  - `JNZ target`: 如果 Zero Flag == 0（结果不为 0），PC = target；否则 PC++。

### 4. 编译流程 (Compilation Pipeline)

编译过程分为三个阶段：

#### 阶段 1: 解析 (Parsing)
```rust
输入: ASM 源码文本
输出: Vec<Instruction>

步骤:
  1. 按行读取源码
  2. 去除注释和空行
  3. 对每一行：
     a. 识别 LABEL: 并记录索引
     b. 识别指令和操作数
     c. 创建 Instruction 枚举值
     d. 追加到指令列表
```

#### 阶段 2: 标签解析 (Label Resolution)
```
输入: Vec<Instruction>
输出: HashMap<String, usize> (Label -> Instruction Index)

步骤:
  1. 遍历指令列表
  2. 当遇到 Label(name) 时：
     a. 记录 name -> current_index
  3. 删除所有 Label 指令，清理指令列表
```

#### 阶段 3: 代码生成 (Code Generation)
```
输入: Vec<Instruction>, HashMap<String, usize>
输出: String (BrainFuck 代码)

步骤:
  1. 输出初始化代码：
     - 设置 Running (Cell 4) = 1
  2. 生成主循环开始标记：[ (Cell 4)
  3. 初始化指令分发逻辑：
     - 复制 PC 到 Tmp1
     - 设置 Executed = 1
  4. 遍历指令列表，对于每条指令 i：
     a. 生成条件判断：
        - Tmp1 == 0 AND Executed == 1?
     b. 生成指令体代码：
        - 根据指令类型调用相应的代码生成器
        - 注意处理立即数 vs 地址操作数
     c. 更新 PC：
        - JMP/JZ/JNZ: PC 被显式设置
        - 其他指令: PC++
     d. 清零 Tmp1 以维持倒计数
  5. 输出主循环结束标记：]
```

### 5. 代码生成细节

#### 内存操作原语

BrainFuck 只支持单个单元的增减和循环。我们需要实现以下原语：

**CopyCell(src, dest, temp, current)**
```
目的: 非破坏性地将 src 复制到 dest
参数:
  - src: 源单元索引
  - dest: 目标单元索引
  - temp: 临时单元索引
  - current: 当前指针位置

流程:
  1. 移到 dest，清零
  2. 移到 temp，清零
  3. 移到 src
  4. 循环：src 的值减 1，同时 dest 和 temp 各加 1
  5. 恢复 src：temp 的值减 1，同时 src 加 1

结果: src 不变，dest = src，temp = 0
```

**MoveValue(src, dest)**
```
目的: 破坏性地将 src 移到 dest（src 最后为 0）
参数: src, dest

流程:
  1. 移到 src
  2. 循环：src 减 1，dest 加 1

结果: src = 0，dest += original_src
```

**SetCell(cell, value)**
```
目的: 将 cell 设置为常数 value
参数: cell, value

流程:
  1. 移到 cell
  2. 清零 ([-])
  3. 加上 value (+++ ... ++)

结果: cell = value
```

**IsZero(value_cell, result_cell, temp_cell)**
```
目的: 检查 value_cell 是否为 0
参数:
  - value_cell: 要检查的单元
  - result_cell: 存放结果 (1 if zero, 0 if not)
  - temp_cell: 临时单元

流程:
  1. 设置 result_cell = 1
  2. 非破坏性复制 value_cell 到 temp_cell
  3. 如果 temp_cell != 0，result_cell = 0 并清零 temp_cell

结果: result_cell = (value_cell == 0 ? 1 : 0)
```

### 6. 性能考量

- **指令分发开销**: 每执行一条指令，都需要遍历整个程序的所有指令并进行比较。时间复杂度为 O(N)，其中 N 是指令总数。这意味着程序越大，运行越慢。
- **算术运算开销**:
  - 乘法: O(M × N)
  - 除法/取模: O(M)
  - 其中 M, N 是操作数的值（0-255）。

虽然效率不高，但这种设计证明了 BrainFuck 的图灵完备性，并提供了一个可用的汇编抽象层。

### 7. 示例：MOV 指令的编译

以 `MOV 0, #65` 为例（将地址 0 设置为 65）：

```rust
// 源码
MOV 0, #65

// 编译时（假设 user_mem_offset = 32）
// dest_idx = 32 + 0 = 32
// src = Immediate(65)

// 生成的伪代码
move_to(current, 32)     // 移到地址 32
[-]                       // 清零
+++...+++   (共 65 个)   // 加到 65
move_to(32, current)      // 移回当前位置

// 实际 BrainFuck 代码
>>>...>>>  (32 步)  [-]  +++...+++ (65 个)  <<<...<<<  (32 步)
```

### 8. 示例：JNZ 指令的编译

以 `JNZ LOOP` 为例（如果最后运算结果不为 0，跳转到 LOOP）：

```rust
// 假设
// LOOP 的指令索引为 2
// 当前 PC 值为 5（应该跳转）
// Zero Flag = 0（表示结果不为 0）

// 编译生成的代码逻辑
move_to(current, Running)   // 移到 PC (Cell 3)
+                            // PC++ (默认行为)

// 然后检查 Zero Flag
move_to(PC, ZeroFlag)       // 移到 Zero Flag (Cell 7)
[                            // 如果 ZeroFlag != 0
    move_to(ZeroFlag, PC)
    [-]                      // 清零 PC
    ++                       // 设置 PC = 2 (目标)
    move_to(PC, ZeroFlag)
    [-]                      // 清零 ZeroFlag
]
```
