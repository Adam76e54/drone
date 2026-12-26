//! Power and clocks: takes the chip from 16 MHz to 170 MHz.
//!
//! Page numbers are for RM0440 Rev 1, the copy in docs/.

use flight_logic::{clock::Pll, status::ClockSource};
use stm32_metapac::{FLASH, PWR, RCC, flash, pwr, rcc::vals};

/// 8 MHz crystal: 8 / 2 = 4 MHz, x 85 = 340 MHz, / 2 = 170 MHz.
const FROM_CRYSTAL: Pll = Pll { input_hz: 8_000_000, m: 2, n: 85, r: 2 };
/// Internal 16 MHz oscillator: only the first divider changes.
const FROM_INTERNAL: Pll = Pll { input_hz: 16_000_000, m: 4, n: 85, r: 2 };

pub const SYSCLK_HZ: u32 = 170_000_000;

// Checked while compiling. Change a number above to a bad one and the build fails.
const _: () = assert!(FROM_CRYSTAL.is_valid() && FROM_CRYSTAL.sysclk_hz() == SYSCLK_HZ);
const _: () = assert!(FROM_INTERNAL.is_valid() && FROM_INTERNAL.sysclk_hz() == SYSCLK_HZ);

/// Sets the system clock to 170 MHz and reports which oscillator it is running from.
pub fn init() -> ClockSource {
    run_from_internal_oscillator();
    let source = start_crystal();
    enter_boost_mode();
    start_pll(source);
    source
}

/// Step 1: get onto a clock we know, so everything else can be changed safely.
///
/// After a normal reset we are already on it. After the USB bootloader we may not be.
fn run_from_internal_oscillator() {
    RCC.cr().modify(|w| w.set_hsion(true));
    while !RCC.cr().read().hsirdy() {}

    RCC.cfgr().modify(|w| w.set_sw(vals::Sw::HSI));
    while RCC.cfgr().read().sws() != vals::Sw::HSI {}

    // The PLL can only be reconfigured while it is off.
    RCC.cr().modify(|w| w.set_pllon(false));
    while RCC.cr().read().pllrdy() {}
}

/// Step 2: start the crystal, which is far more accurate than the internal oscillator.
///
/// A crystal is a mechanical part that has to build up its vibration, and it can fail.
/// We give it about 100 ms and then carry on without it.
fn start_crystal() -> ClockSource {
    RCC.cr().modify(|w| w.set_hseon(true));
    for _ in 0..100 {
        if RCC.cr().read().hserdy() {
            return ClockSource::Crystal;
        }
        cortex_m::asm::delay(16_000); // about 1 ms at 16 MHz
    }
    RCC.cr().modify(|w| w.set_hseon(false));
    ClockSource::Internal
}

/// Step 3: raise the core voltage, because transistors switch faster at a higher voltage.
///
/// Above 150 MHz the chip needs "range 1 boost". The sequence is on pages 190-191.
fn enter_boost_mode() {
    // The power block ignores us until its own clock is on.
    RCC.apb1enr1().modify(|w| w.set_pwren(true));
    let _ = RCC.apb1enr1().read(); // reading it back gives the clock time to arrive

    PWR.cr1().modify(|w| w.set_vos(pwr::vals::Vos::RANGE1));
    while PWR.sr2().read().vosf() {}

    // Halve the bus clock, so the jump to 170 MHz happens in two smaller steps.
    RCC.cfgr().modify(|w| w.set_hpre(vals::Hpre::DIV2));
    // R1MODE is backwards: clearing it turns boost ON. We clear the bit by hand because
    // stm32-metapac 16.0.0 has it at bit 0, while the manual (RM0440, PWR_CR5) has it at bit 8.
    const R1MODE: u32 = 1 << 8;
    PWR.cr5().modify(|w| w.0 &= !R1MODE);

    // Flash can't keep up with 170 MHz, so the CPU waits 4 extra cycles for each read.
    // Rev 1 of the manual says 8. ST re-measured the flash and says 4 from Rev 3 onwards.
    FLASH.acr().modify(|w| {
        w.set_latency(flash::vals::Latency::WS4);
        w.set_prften(true); // fetch the next instructions early, to hide most of that waiting
    });
    while FLASH.acr().read().latency() != flash::vals::Latency::WS4 {}
}

/// Step 4: start the PLL and move the whole chip onto it.
fn start_pll(source: ClockSource) {
    let (input, m) = match source {
        ClockSource::Crystal => (vals::Pllsrc::HSE, vals::Pllm::DIV2),
        ClockSource::Internal => (vals::Pllsrc::HSI, vals::Pllm::DIV4),
    };
    // `write`, not `modify`: it starts from zero, so nothing the bootloader set survives.
    RCC.pllcfgr().write(|w| {
        w.set_pllsrc(input);
        w.set_pllm(m);
        w.set_plln(vals::Plln::MUL85);
        w.set_pllr(vals::Pllr::DIV2);
        w.set_pllren(true);
    });

    RCC.cr().modify(|w| w.set_pllon(true));
    while !RCC.cr().read().pllrdy() {}

    RCC.cfgr().modify(|w| {
        w.set_ppre1(vals::Ppre::DIV1);
        w.set_ppre2(vals::Ppre::DIV1);
        w.set_sw(vals::Sw::PLL1_R);
    });
    while RCC.cfgr().read().sws() != vals::Sw::PLL1_R {}

    // Hold at half speed for at least 1 us, then go to full speed.
    cortex_m::asm::delay(200);
    RCC.cfgr().modify(|w| w.set_hpre(vals::Hpre::DIV1));
}
