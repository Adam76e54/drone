//! What happens when something goes badly wrong: three quick flashes and a pause, forever.
//!
//! The count is the message, not the speed. A crash can happen at 16 MHz or at 170 MHz,
//! so the flashes may be slow or fast, but there are always three.

use core::panic::PanicInfo;

use cortex_m_rt::{ExceptionFrame, exception};

use crate::drivers::led::StatusLed;

fn flash_forever() -> ! {
    cortex_m::interrupt::disable();
    let led = StatusLed::new();
    const BEAT: u32 = 10_000_000; // CPU cycles: 60 ms at 170 MHz, 0.6 s at 16 MHz
    loop {
        for _ in 0..3 {
            led.set(true);
            cortex_m::asm::delay(BEAT);
            led.set(false);
            cortex_m::asm::delay(BEAT);
        }
        cortex_m::asm::delay(BEAT * 8);
    }
}

/// Rust code gave up: a failed `unwrap`, an index out of range, an overflow in a debug build.
#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    flash_forever()
}

/// The processor gave up: usually a bad address.
#[exception]
unsafe fn HardFault(_: &ExceptionFrame) -> ! {
    flash_forever()
}

/// An interrupt arrived that nobody wrote a handler for.
#[exception]
unsafe fn DefaultHandler(_: i16) {
    flash_forever()
}
