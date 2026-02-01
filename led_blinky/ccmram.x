/* Extra linker script to place data into CCM SRAM */
SECTIONS
{
    .ccmram (NOLOAD) :
    {
        . = ALIGN(4);
        *(.ccmram .ccmram.*)
        . = ALIGN(4);
    } > CCMRAM
} INSERT AFTER .rodata;
