//! The status LED on PC15.

use stm32_metapac::{GPIOC, RCC, gpio::vals};

const PIN: usize = 15;

pub struct StatusLed {
    _private: (), // stops other modules from making one without calling `new`
}

impl StatusLed {
    pub fn new() -> Self {
        // A port ignores writes until its clock is on, like every other peripheral.
        RCC.ahb2enr().modify(|w| w.set_gpiocen(true));
        let _ = RCC.ahb2enr().read();

        let led = Self { _private: () };
        led.set(false); // choose the level first, so the LED doesn't flash when it is connected

        // PC13 to PC15 are weak pins: at most 3 mA and 2 MHz, so low speed is the right choice.
        GPIOC.ospeedr().modify(|w| w.set_ospeedr(PIN, vals::Ospeedr::LOW_SPEED));
        GPIOC.otyper().modify(|w| w.set_ot(PIN, vals::Ot::PUSH_PULL));
        GPIOC.moder().modify(|w| w.set_moder(PIN, vals::Moder::OUTPUT));
        led
    }

    /// Assumes the LED lights when the pin is LOW, which is how these weak pins should be wired:
    /// they can sink a little current but must not supply it.
    pub fn set(&self, on: bool) {
        // BSRR sets or clears one pin in a single write. Changing ODR instead would be a read,
        // a change and a write, and an interrupt in the middle could undo someone else's pin.
        GPIOC.bsrr().write(|w| {
            if on {
                w.set_br(PIN, true); // reset: pin low
            } else {
                w.set_bs(PIN, true); // set: pin high
            }
        });
    }
}
