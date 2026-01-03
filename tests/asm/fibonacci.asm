; Fibonacci Sequence Generator
; Calculates the first 10 Fibonacci numbers
; Output: 1, 1, 2, 3, 5, 8, 13, 21, 34, 55

MOV 0, #1   ; a = 1
MOV 1, #1   ; b = 1
MOV 2, #10  ; count = 10

LOOP:
    ; Print a (stored in 0)
    ; Copy a to 10 for printing
    MOV 10, 0
    
    ; --- Print Logic ---
    ; d1 = val / 100
    MOV 11, 10
    DIV 11, #100
    MOV 12, 11    ; d1

    ; d2 = (val % 100) / 10
    MOV 13, 10
    MOD 13, #100
    DIV 13, #10  ; d2

    ; d3 = val % 10
    MOV 14, 10
    MOD 14, #10  ; d3

    ; If d1 > 0, print d1, d2, d3
    MOV 15, 12
    ADD 15, #0
    JZ TRY_TENS
    ADD 12, #48
    OUT 12
    ADD 13, #48
    OUT 13
    ADD 14, #48
    OUT 14
    JMP PRINT_NEWLINE

TRY_TENS:
    ; If d2 > 0, print d2, d3
    MOV 15, 13
    ADD 15, #0
    JZ PRINT_ONES
    ADD 13, #48
    OUT 13
    ADD 14, #48
    OUT 14
    JMP PRINT_NEWLINE

PRINT_ONES:
    ; Always print d3
    ADD 14, #48
    OUT 14

PRINT_NEWLINE:
    MOV 15, #10
    OUT 15
    ; --- End Print Logic ---

    ; c = a + b
    MOV 3, 0
    ADD 3, 1    ; c = a + b

    ; a = b
    MOV 0, 1

    ; b = c
    MOV 1, 3

    SUB 2, #1
    JNZ LOOP

HLT
