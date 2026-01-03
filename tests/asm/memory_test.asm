; Memory Test
; Test accessing memory at different offsets to ensure the new layout works
; User memory starts at physical 32.
; Address 0 -> Physical 32
; Address 10 -> Physical 42

MOV 0, #65  ; 'A'
MOV 10, #66 ; 'B'

OUT 0
OUT 10

HLT
