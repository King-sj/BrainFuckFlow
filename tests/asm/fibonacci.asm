; Fibonacci Sequence Generator
; Calculates the first 10 Fibonacci numbers
; Output: 1, 1, 2, 3, 5, 8, 13, 21, 34, 55

MOV 0, #1   ; a = 1
MOV 1, #1   ; b = 1
MOV 2, #10  ; count = 10

LOOP:
    ; Print a
    MOV 3, 0
    ADD 3, #64
    OUT 3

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
