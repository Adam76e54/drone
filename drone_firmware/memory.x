/* STM32G473CE: 512 KB of flash and 128 KB of RAM.
   RAM here is SRAM1 (80 KB) and SRAM2 (16 KB), which sit next to each other.
   The other 32 KB is CCM SRAM at 0x10000000, kept for fast code later. */
MEMORY
{
  FLASH : ORIGIN = 0x08000000, LENGTH = 512K
  RAM   : ORIGIN = 0x20000000, LENGTH = 96K
}
