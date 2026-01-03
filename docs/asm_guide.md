# ASM 语言指南

BF Flow 定义了一套简单的汇编语言，用于生成 BrainFuck 代码。

## 语法规则

- 指令不区分大小写 (建议使用大写)。
- 注释以 `;` 开头。
- 标签以 `:` 结尾，例如 `LOOP:`。
- 操作数可以是：
  - **立即数**: 以 `#` 开头，例如 `#10`。
  - **内存地址**: 直接写数字，例如 `0`, `1`。

## 指令集

### 数据传送
- `MOV dest, src`: 将 `src` 的值赋给 `dest`。
  - `MOV 0, #65` ; 将地址 0 的值设为 65 ('A')
  - `MOV 1, 0`   ; 将地址 0 的值复制到地址 1

### 算术运算
- `ADD dest, src`: `dest = dest + src`
- `SUB dest, src`: `dest = dest - src`
- `MUL dest, src`: `dest = dest * src` (尚未完全优化)
- `DIV dest, src`: `dest = dest / src` (整数除法)
- `MOD dest, src`: `dest = dest % src`

### 输入输出
- `IN dest`: 从标准输入读取一个字节到 `dest`。
- `OUT src`: 将 `src` 的值作为字符输出到标准输出。

### 控制流
- `LABEL:`: 定义一个标签。
- `JMP label`: 无条件跳转到标签。
- `JZ label`: 如果**零标志位** (Zero Flag) 为真（即上一次运算结果为 0），则跳转。
  - *注意：目前 JZ/JNZ 主要依赖算术指令更新标志位，或者手动检查。*
- `JNZ label`: 如果**零标志位**为假（即上一次运算结果不为 0），则跳转。
- `HLT`: 停止程序。

## 示例

### 打印 "A"
```asm
MOV 0, #65
OUT 0
HLT
```

### 循环打印 A, B, C
```asm
MOV 0, #3   ; 循环计数器
MOV 1, #65  ; 字符 'A'

LOOP:
    OUT 1       ; 打印字符
    ADD 1, #1   ; 字符++
    SUB 0, #1   ; 计数器--
    JNZ LOOP    ; 如果计数器不为 0，继续循环

HLT
```
