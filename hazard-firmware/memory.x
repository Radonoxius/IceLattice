MEMORY
{
  RAM   : ORIGIN = 0x00200000, LENGTH = 32K
  FLASH : ORIGIN = 0x00000000, LENGTH = 32K
}

SECTIONS {
  .heap_align (NOLOAD) : { . = ALIGN(1024); } > REGION_HEAP
} INSERT AFTER .uninit;

ASSERT(__sheap % 1024 == 0, "heap not 1KiB aligned");

REGION_ALIAS("REGION_TEXT",   FLASH);
REGION_ALIAS("REGION_RODATA", FLASH);
REGION_ALIAS("REGION_DATA",   RAM);
REGION_ALIAS("REGION_BSS",    RAM);
REGION_ALIAS("REGION_HEAP",   RAM);
REGION_ALIAS("REGION_STACK",  RAM);

_stext           = ORIGIN(FLASH);
_heap_size       = 6K;
_max_hart_id     = 0;
_hart_stack_size = 14K;
_stack_start     = ORIGIN(RAM) + LENGTH(RAM);

/* Slots with no #[core_interrupt] IRQ handlers fall back to the default handler */
PROVIDE(_start_MachineSoft_trap  = _start_DefaultHandler_trap);
PROVIDE(_start_MachineTimer_trap = _start_DefaultHandler_trap);
/* Hazard3 external IRQ inputs share standard machine-external cause 11. */

/* Exception slots with no #[exception] handler fall back to the default one */
PROVIDE(InstructionAddressMisaligned = ExceptionHandler);
PROVIDE(InstructionAccessFault       = ExceptionHandler);
PROVIDE(IllegalInstruction           = ExceptionHandler);
PROVIDE(Breakpoint                   = ExceptionHandler);
PROVIDE(LoadAddressMisaligned        = ExceptionHandler);
PROVIDE(LoadAccessFault              = ExceptionHandler);
PROVIDE(StoreAddressMisaligned       = ExceptionHandler);
PROVIDE(StoreAccessFault             = ExceptionHandler);
PROVIDE(MachineEnvironmentCall       = ExceptionHandler);

/* Build-time checks */
ASSERT(_vector_table % 128 == 0, "vector table not 128-byte aligned");