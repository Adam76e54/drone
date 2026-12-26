#![no_std]
#![no_main]

mod drivers;
mod fault;
mod startup;

use cortex_m_rt::entry;
use flight_logic::status;

use drivers::{clock, led::StatusLed, time};

#[entry]
fn main() -> ! {
    // `take` hands over the core peripherals once and returns None ever after.
    let mut core = cortex_m::Peripherals::take().unwrap();

    startup::clean_slate(&mut core.NVIC);
    let source = clock::init();
    time::init(core.SYST);
    let led = StatusLed::new();

    loop {
        led.set(status::led_is_on(source, time::millis()));
        cortex_m::asm::wfi(); // sleep until the next interrupt, at most 1 ms away
    }
}
