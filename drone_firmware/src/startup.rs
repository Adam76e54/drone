//! Clears up after the USB bootloader.
//!
//! CubeProgrammer's `--start` makes the bootloader jump to our code with no reset in between.
//! Its USB peripheral is then still running, and its interrupts may be on (or all blocked).

use cortex_m::peripheral::NVIC;
use stm32_metapac::RCC;

/// Puts the chip close to its state after a reset. Run it before anything else.
pub fn clean_slate(nvic: &mut NVIC) {
    cortex_m::interrupt::disable();

    // Put the peripherals back to their reset state. AHB1 is left alone because it includes the
    // flash controller, and we are running from flash.
    RCC.ahb2rstr().write(|w| w.0 = u32::MAX);
    RCC.apb1rstr1().write(|w| w.0 = u32::MAX);
    RCC.apb1rstr2().write(|w| w.0 = u32::MAX);
    RCC.apb2rstr().write(|w| w.0 = u32::MAX);
    RCC.ahb2rstr().write(|w| w.0 = 0);
    RCC.apb1rstr1().write(|w| w.0 = 0);
    RCC.apb1rstr2().write(|w| w.0 = 0);
    RCC.apb2rstr().write(|w| w.0 = 0);

    // Turn off every interrupt and forget any that are waiting.
    // SAFETY: disabling interrupts can't break another piece of code, as nothing else runs yet.
    unsafe {
        for i in 0..nvic.icer.len() {
            nvic.icer[i].write(u32::MAX);
            nvic.icpr[i].write(u32::MAX);
        }
        cortex_m::interrupt::enable();
    }
}
