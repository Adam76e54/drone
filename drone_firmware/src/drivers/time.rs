//! Timekeeping: a millisecond counter driven by SysTick, the timer built into every Cortex-M core.

use core::sync::atomic::{AtomicU32, Ordering};

use cortex_m::peripheral::{SYST, syst::SystClkSource};
use cortex_m_rt::exception;

use super::clock::SYSCLK_HZ;

/// Shared between the interrupt and the main loop. Being atomic is what makes that safe:
/// Rust refuses to compile a plain `static mut` counter without `unsafe`.
static MILLIS: AtomicU32 = AtomicU32::new(0);

/// Starts the counter. Call it after `clock::init`, because it assumes 170 MHz.
///
/// Taking `SYST` by value means it can only be started once: the caller no longer has it.
pub fn init(mut systick: SYST) {
    systick.set_clock_source(SystClkSource::Core);
    systick.set_reload(SYSCLK_HZ / 1000 - 1); // it counts down to 0, and 0 takes a cycle too
    systick.clear_current();
    systick.enable_interrupt();
    systick.enable_counter();
}

/// Milliseconds since `init`. Wraps back to 0 after about 49 days.
pub fn millis() -> u32 {
    MILLIS.load(Ordering::Relaxed)
}

/// The hardware calls this 1000 times a second.
#[exception]
fn SysTick() {
    MILLIS.fetch_add(1, Ordering::Relaxed);
}
