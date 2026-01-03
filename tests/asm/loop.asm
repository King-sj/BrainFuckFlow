MOV 0, #3
MOV 1, #65
Label:
OUT 1
ADD 1, #1
SUB 0, #1
JNZ Label
HLT