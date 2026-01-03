; Age Check with Integer Parsing

MOV 10, #0   ; Result Age
MOV 11, #10  ; Const 10
MOV 12, #48  ; Const 48 ('0')

PARSE_LOOP:
    IN 0        ; Read char

    ; Check EOF
    MOV 2, 0
    ADD 2, #0
    JZ START_CHECK

    ; Check Newline (10)
    MOV 2, 0
    SUB 2, #10
    JZ START_CHECK

    ; Convert ASCII to Digit
    SUB 0, 12   ; Char - 48

    ; Result = Result * 10
    MUL 10, 11

    ; Result = Result + Digit
    ADD 10, 0

    JMP PARSE_LOOP

START_CHECK:
    ; Age is in 10
    ; Threshold is 18
    MOV 1, #18

    ; Copy Age to TempA (2)
    MOV 2, 10
    ; Copy Threshold to TempB (3)
    MOV 3, 1

CHECK_LOOP:
    ; Check if TempB (Threshold) == 0
    MOV 4, 3
    ADD 4, #0
    JZ IS_ADULT

    ; Check if TempA (Age) == 0
    MOV 4, 2
    ADD 4, #0
    JZ IS_MINOR

    ; Decrement both
    SUB 2, #1
    SUB 3, #1
    JMP CHECK_LOOP

IS_ADULT:
    MOV 5, #89 ; 'Y'
    OUT 5
    HLT

IS_MINOR:
    MOV 5, #78 ; 'N'
    OUT 5
    HLT
