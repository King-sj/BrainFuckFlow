MOV 0, #1   ; Counter i
MOV 1, #21  ; Limit

LOOP:
    ; Check if i == 21
    MOV 2, 0
    SUB 2, 1
    JZ END

    ; Calculate square: i * i
    ; Result in High(10), Low(11)
    MOV 10, #0
    MOV 11, #0

    ; Counter1 = i
    MOV 3, 0

    LOOP_MUL:
        MOV 4, 3
        SUB 4, #0
        JZ END_MUL

        ; Add i to Result
        ; Counter2 = i
        MOV 5, 0
        LOOP_ADD:
            MOV 6, 5
            SUB 6, #0
            JZ END_ADD

            ADD 11, #1 ; Low++
            ; Check overflow: if Low == 0, High++
            MOV 7, 11
            SUB 7, #0
            JNZ NO_OVERFLOW
            ADD 10, #1
            NO_OVERFLOW:

            SUB 5, #1
            JMP LOOP_ADD
        END_ADD:

        SUB 3, #1
        JMP LOOP_MUL
    END_MUL:

    ; --- Print Logic (16-bit) ---
    ; High(10), Low(11)
    ; Hundreds(12)
    MOV 12, #0

    LOOP_HUNDREDS:
        ; Check if Val >= 100
        ; If High > 0, yes.
        MOV 13, 10
        SUB 13, #0
        JNZ IS_GE_100

        ; If High == 0, check Low >= 100
        MOV 13, 11
        DIV 13, #100
        MOV 14, 13
        SUB 14, #0
        JNZ IS_GE_100

        JMP END_HUNDREDS

        IS_GE_100:
        ADD 12, #1 ; Hundreds++

        ; Val -= 100
        ; Check Low >= 100
        MOV 13, 11
        DIV 13, #100
        MOV 14, 13
        SUB 14, #0
        JNZ LOW_GE_100

        ; Else (Low < 100, borrow from High)
        SUB 10, #1
        ADD 11, #156
        JMP LOOP_HUNDREDS

        LOW_GE_100:
        SUB 11, #100
        JMP LOOP_HUNDREDS

    END_HUNDREDS:

    ; Now Val < 100, so High is 0. Low contains remainder.
    ; Calculate Tens and Ones from Low(11)

    ; Tens(13) = Low / 10
    MOV 13, 11
    DIV 13, #10

    ; Ones(14) = Low % 10
    MOV 14, 11
    MOD 14, #10

    ; Print Hundreds(12), Tens(13), Ones(14)

    ; If Hundreds > 0
    MOV 15, 12
    SUB 15, #0
    JZ TRY_TENS

    ADD 12, #48
    OUT 12
    ADD 13, #48
    OUT 13
    ADD 14, #48
    OUT 14
    JMP PRINT_NEWLINE

    TRY_TENS:
    ; If Tens > 0
    MOV 15, 13
    SUB 15, #0
    JZ PRINT_ONES

    ADD 13, #48
    OUT 13
    ADD 14, #48
    OUT 14
    JMP PRINT_NEWLINE

    PRINT_ONES:
    ADD 14, #48
    OUT 14

    PRINT_NEWLINE:
    MOV 15, #10
    OUT 15

    ; Increment i
    ADD 0, #1
    JMP LOOP

END:
    HLT
