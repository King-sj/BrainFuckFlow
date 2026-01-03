IN 0        ; Read Age from input
MOV 1, #18  ; Threshold = 18

; Copy Age to TempA (2)
MOV 2, 0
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
