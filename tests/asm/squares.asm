MOV 0, #1   ; Counter i
MOV 1, #11  ; Limit

LOOP:
    ; Check if i == 11
    MOV 2, 0
    SUB 2, 1
    JZ END

    ; Calculate square: i * i
    MOV 3, 0
    MUL 3, 0

    ; --- Print Logic ---
    ; d1 = val / 100
    MOV 4, 3
    DIV 4, #100
    MOV 5, 4    ; d1

    ; d2 = (val % 100) / 10
    MOV 6, 3
    MOD 6, #100
    DIV 6, #10  ; d2

    ; d3 = val % 10
    MOV 7, 3
    MOD 7, #10  ; d3

    ; If d1 > 0, print d1, d2, d3
    MOV 8, 5
    ADD 8, #0
    JZ TRY_TENS
    ADD 5, #48
    OUT 5
    ADD 6, #48
    OUT 6
    ADD 7, #48
    OUT 7
    JMP PRINT_NEWLINE

TRY_TENS:
    ; If d2 > 0, print d2, d3
    MOV 8, 6
    ADD 8, #0
    JZ PRINT_ONES
    ADD 6, #48
    OUT 6
    ADD 7, #48
    OUT 7
    JMP PRINT_NEWLINE

PRINT_ONES:
    ; Always print d3
    ADD 7, #48
    OUT 7

PRINT_NEWLINE:
    MOV 8, #10
    OUT 8

    ; Increment i
    ADD 0, #1
    JMP LOOP

END:
    HLT
