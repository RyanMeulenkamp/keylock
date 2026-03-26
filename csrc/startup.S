; Provide the .init9 section that calls main().
; The Rust avr-none target doesn't link libattiny85.a which normally
; supplies this.  We call rust_main directly (skipping a C main wrapper).

.section .init9, "ax", @progbits
.global __call_main
__call_main:
    rcall rust_main
    rjmp  __call_main   ; rust_main is noreturn; this is a safety net
