; Prime Number Generator (2-100)
; Uses Trial Division

MOV 0, #2   ; n = 2

OUTER_LOOP:
    ; Check if n == 101
    MOV 2, 0
    SUB 2, #101
    JZ END

    ; is_prime = 1
    MOV 3, #1

    ; d = 2
    MOV 4, #2

INNER_LOOP:
    ; If d >= n, break (is_prime is true)
    ; Check d == n
    MOV 5, 4
    SUB 5, 0
    JZ CHECK_PRIME

    ; Check n % d == 0
    MOV 5, 0
    MOD 5, 4
    JZ NOT_PRIME

    ; d++
    ADD 4, #1
    JMP INNER_LOOP

NOT_PRIME:
    MOV 3, #0

CHECK_PRIME:
    MOV 5, 3
    ADD 5, #0
    JZ NEXT_NUM

    ; Print n
    ; Copy n to temp for printing
    MOV 10, 0
    ; Print logic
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

NEXT_NUM:
    ADD 0, #1
    JMP OUTER_LOOP

END:
    HLT
