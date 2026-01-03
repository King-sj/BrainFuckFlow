# ASM 语言指南

BF Flow 定义了一套简单的汇编语言，用于生成 BrainFuck 代码。这个指南涵盖了语法、指令集和使用示例。

## 语法规则

- **指令**: 不区分大小写 (建议使用大写)。
- **注释**: 以 `;` 开头，直到行尾。支持行内注释。
- **标签**: 以 `:` 结尾，例如 `LOOP:` 或 `START:`。标签用于标记跳转目标。
- **操作数**: 可以是以下几种形式：
  - **立即数**: 以 `#` 开头，例如 `#10`、`#65`。
  - **内存地址**: 直接写数字，例如 `0`、`1`、`32`。

### 语法示例

```asm
; 这是一个注释
MOV 0, #65          ; 立即数和地址混用
ADD 1, 0            ; 地址之间操作
LOOP:               ; 标签定义
    OUT 0           ; 输出
    JNZ LOOP        ; 条件跳转到标签
HLT                 ; 停止执行
```

## 指令集

### 数据传送指令 (Data Movement)

#### MOV - 数据移动
```
MOV dest, src
  功能: 将 src 的值赋给 dest。src 可以是立即数或地址，dest 必须是地址。
  示例:
    MOV 0, #65      ; 将 dest[0] = 65 ('A')
    MOV 1, 0        ; 将 dest[1] = dest[0]
    MOV 5, #10      ; 将 dest[5] = 10

  内部实现: 清零 dest，然后非破坏性地复制 src 的值到 dest。
```

### 算术运算指令 (Arithmetic Operations)

#### ADD - 加法
```
ADD dest, src
  功能: dest = dest + src
  示例:
    ADD 0, #1       ; dest[0]++
    ADD 0, 1        ; dest[0] += dest[1]
    ADD 2, #100     ; dest[2] += 100

  特性:
    - 非破坏性读取 src（src 的值保持不变）
    - 执行后更新 Zero Flag

  时间复杂度: O(src)
```

#### SUB - 减法
```
SUB dest, src
  功能: dest = dest - src (使用无符号包装减法，可能下溢到 255)
  示例:
    SUB 0, #1       ; dest[0]--
    SUB 3, 2        ; dest[3] -= dest[2]

  特性:
    - 非破坏性读取 src
    - 执行后更新 Zero Flag
    - 当 dest < src 时，结果环绕（255 - (src - dest)）

  时间复杂度: O(src)
```

#### MUL - 乘法
```
MUL dest, src
  功能: dest = dest * src
  示例:
    MOV 0, #3
    MOV 1, #5
    MUL 0, 1        ; dest[0] = 3 * 5 = 15

  特性:
    - 乘积结果为 8 位无符号整数，可能溢出
    - 执行后更新 Zero Flag

  时间复杂度: O(dest * src)

  警告: 对于较大的操作数，执行时间会很长。建议避免直接与大数相乘。
```

#### DIV - 整数除法
```
DIV dest, src
  功能: dest = dest / src (整数除法)
  示例:
    MOV 0, #20
    DIV 0, #3       ; dest[0] = 20 / 3 = 6
    MOV 0, #100
    DIV 0, 1        ; dest[0] /= dest[1]

  特性:
    - 执行后更新 Zero Flag
    - src 为 0 时未定义（应避免）

  时间复杂度: O(dest)

  算法: 使用试除法计算商
```

#### MOD - 取模
```
MOD dest, src
  功能: dest = dest % src (模运算)
  示例:
    MOV 0, #20
    MOD 0, #3       ; dest[0] = 20 % 3 = 2
    MOV 0, #100
    MOD 0, 7        ; dest[0] %= dest[7]

  特性:
    - 执行后更新 Zero Flag
    - src 为 0 时未定义

  时间复杂度: O(dest)

  用途: 检测奇偶性、循环索引等
```

### 输入输出指令 (I/O Operations)

#### IN - 读取输入
```
IN dest
  功能: 从标准输入读取一个字节到 dest
  示例:
    IN 0            ; 读取一个字符到地址 0
    IN 1            ; 读取下一个字节到地址 1

  特性:
    - 如果输入流结束，设置 dest = 0
    - 每次执行读取一个字节（ASCII 值）

  用途: 交互式程序、处理字符输入
```

#### OUT - 输出
```
OUT src
  功能: 将 src 的值作为 ASCII 字符输出
  示例:
    MOV 0, #65
    OUT 0           ; 输出 'A'（ASCII 65）
    OUT 1           ; 输出地址 1 的值对应的字符

  特性:
    - 仅输出单个字符（指定地址的值作为 ASCII 码）
    - 非破坏性读取 src

  用途: 打印输出、调试
```

### 控制流指令 (Control Flow)

#### LABEL - 标签定义
```
LABEL_NAME:
  功能: 定义一个跳转目标
  示例:
    LOOP:
        ; 循环体代码
        JNZ LOOP
    END:
        HLT

  特性:
    - 标签必须以冒号结尾
    - 标签名称不区分大小写
    - 标签在编译时被解析为指令索引
```

#### JMP - 无条件跳转
```
JMP label
  功能: 无条件跳转到指定标签
  示例:
    MOV 0, #1
    JMP SKIP
    OUT 0           ; 这行不会执行
    SKIP:
    OUT 0           ; 这行会执行

  特性:
    - PC 被设置为目标标签的指令索引
    - 与 BrainFuck 的 [] 不同，这是真正的跳转
```

#### JZ - 条件跳转（如果零）
```
JZ label
  功能: 如果最近操作的结果为 0（Zero Flag = 1），跳转到 label；否则继续执行下一条指令
  示例:
    MOV 0, #0
    ADD 0, #0       ; 检查结果是否为 0
    JZ ZERO_CASE    ; 如果为 0 跳转
    OUT 0
    JMP END
    ZERO_CASE:
    MOV 0, #48      ; '0'
    OUT 0
    END:
    HLT

  特性:
    - 依赖 Zero Flag，由算术指令和某些操作自动更新
    - 在 JZ 前，通常需要一条算术指令来设置 Zero Flag
```

#### JNZ - 条件跳转（如果非零）
```
JNZ label
  功能: 如果最近操作的结果不为 0（Zero Flag = 0），跳转到 label；否则继续执行
  示例:
    MOV 0, #5
    LOOP:
        OUT 0
        ADD 0, #0   ; 检查是否为 0
        JNZ LOOP    ; 如果不为 0 继续循环
    HLT

  特性:
    - 常用于循环实现
    - 在 JNZ 前需要一条算术指令来更新 Zero Flag
```

#### HLT - 停止执行
```
HLT
  功能: 停止程序执行
  示例:
    HLT             ; 程序终止

  特性:
    - 设置 Running 标志为 0，退出主循环
    - 这是程序的正常结束方式
```

## 使用示例

### 示例 1：打印字符 "A"

```asm
MOV 0, #65  ; 将地址 0 设置为 65 ('A' 的 ASCII 码)
OUT 0       ; 输出地址 0 的值（'A'）
HLT         ; 停止程序
```

**输出**: `A`

### 示例 2：循环打印 A, B, C

```asm
MOV 0, #3   ; 计数器 = 3
MOV 1, #65  ; 字符 = 'A' (ASCII 65)

LOOP:
    OUT 1       ; 打印当前字符
    ADD 1, #1   ; 字符++（从 65 -> 66 -> 67）
    SUB 0, #1   ; 计数器--
    JNZ LOOP    ; 如果计数器 != 0，继续循环

HLT
```

**输出**: `ABC`

**执行流程**:
```
1. dest[0] = 3, dest[1] = 65
2. 循环 1：OUT 65 ('A'), dest[1] = 66, dest[0] = 2, 2 != 0 跳转回 LOOP
3. 循环 2：OUT 66 ('B'), dest[1] = 67, dest[0] = 1, 1 != 0 跳转回 LOOP
4. 循环 3：OUT 67 ('C'), dest[1] = 68, dest[0] = 0, 0 == 0 不跳转，继续
5. HLT
```

### 示例 3：计算阶乘

```asm
; 计算 5! = 120
MOV 0, #5   ; n = 5
MOV 1, #1   ; result = 1

LOOP:
    MUL 1, 0    ; result *= n
    SUB 0, #1   ; n--
    JNZ LOOP    ; 如果 n != 0 继续

OUT 1       ; 输出结果（但 120 超过 ASCII 范围，输出为 8 位溢出值）
HLT
```

**结果**: result = 5 * 4 * 3 * 2 * 1 = 120

### 示例 4：判断奇偶

```asm
IN 0            ; 读取一个数字（例如输入 5）

MOV 1, 0        ; 复制到 dest[1]
MOD 1, #2       ; dest[1] %= 2 (如果是奇数，结果为 1；偶数为 0)

MOV 1, 0        ; 检查结果
ADD 1, #0       ; 更新 Zero Flag
JZ EVEN

; 奇数情况
MOV 0, #79      ; 'O'
OUT 0           ; 输出 "O"
MOV 0, #100     ; 'd'
OUT 0           ; 输出 "d"
JMP END

EVEN:
MOV 0, #69      ; 'E'
OUT 0           ; 输出 "E"
MOV 0, #118     ; 'v'
OUT 0           ; 输出 "v"
MOV 0, #101     ; 'e'
OUT 0           ; 输出 "e"
MOV 0, #110     ; 'n'
OUT 0           ; 输出 "n"

END:
HLT
```

**输入**: `5` **输出**: `Od`

### 示例 5：计算前 N 个自然数的平方

```asm
MOV 0, #1       ; counter i = 1
MOV 1, #11      ; limit = 11 (计算到 10)

LOOP:
    MOV 2, 0    ; 复制 i 到 dest[2]
    SUB 2, 1    ; dest[2] = i - 11
    JZ END      ; 如果 i == 11 停止

    MOV 3, 0    ; result = i
    MUL 3, 0    ; result *= i (即 i^2)

    ; 这里 dest[3] 包含 i^2
    ; （省略打印逻辑）

    ADD 0, #1   ; i++
    JMP LOOP

END:
    HLT
```

## 提示与技巧

1. **Zero Flag 很重要**：在进行条件跳转前，确保通过算术指令（如 `ADD reg, #0`）来更新 Zero Flag。

2. **内存限制**：ASM 可以访问的内存地址没有硬性限制，但实际内存大小由 BF 虚拟机的初始化决定（通常 30000 单元）。

3. **性能**：
   - 避免大数乘法，因为时间复杂度是 O(M × N)。
   - 除法和取模是 O(N)，对大数仍有合理的性能。

4. **循环实现**：使用 `MOV counter, #N`，然后 `SUB counter, #1`，最后 `JNZ LOOP` 来创建固定次数的循环。

5. **多位数打印**：如果需要打印超过 9 的数字，需要手动分解成十位和个位，分别加 48（ASCII '0' 的码）后输出。参见 [tests/asm/fibonacci.asm](../tests/asm/fibonacci.asm) 的完整实现。

## 调试技巧

### 使用调试服务器

编译并运行 ASM 程序时，可以实时监控程序状态：

```bash
# 编译
bf_flow compile myprogram.asm > myprogram.bf

# 运行（提供 .asm 文件以启用指令级调试）
bf_flow run myprogram.bf myprogram.asm
```

在另一个终端查询当前状态：
```bash
curl http://localhost:8000/debug
```

你会看到类似以下的输出：
```json
{
  "vm_pc": 5,
  "asm_instruction": "ADD 0, #1",
  "reserved_memory": [0, 0, 0, 5, 1, 0, ...]
}
```

通过 `reserved_memory` 可以查看虚拟机寄存器状态：
- `[0]`: Zero (总是 0)
- `[1]`: Tmp1
- `[2]`: Tmp2
- `[3]`: PC (程序计数器)
- `[4]`: Running (运行标志)
- `[5]`: Executed
- `[6-15]`: Scratch 寄存器
- `[32+]`: 用户内存

### 常见调试场景

1. **检查循环是否正确终止**：
   - 查看 `vm_pc` 是否在预期范围内循环
   - 检查循环计数器的值（在用户内存区）

2. **验证算术运算结果**：
   - 通过 `reserved_memory[32+]` 查看用户内存值
   - 对比预期结果

3. **跟踪程序执行流程**：
   - 连续查询 `asm_instruction` 字段
   - 观察 PC 的变化

## 错误处理

- **未定义的标签**：如果 JMP/JZ/JNZ 引用不存在的标签，编译时会发生 panic。
- **非法操作数**：如果操作数格式不正确，解析会失败。
- **PC 超范围**：如果 PC 跳转到超过指令数的位置，虚拟机会自动 Halt。
- **内存溢出**：如果程序尝试访问超过最大内存限制（1GB）的空间，运行时会报错。
