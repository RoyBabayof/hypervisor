ENTRY(kernelmain)

SECTIONS {
    . = 0x6a50018;

    .start : { *(.start) }

    .text : { *(.text .text.*) }
    .bss : { *(.bss .bss.*) }
    .rodata : { *(.rodata .rodata.*) }
    .data : { *(.data .data.*) }
    /DISCARD/ : { *(.eh_frame) *(.eh_frame_hdr) }
}
