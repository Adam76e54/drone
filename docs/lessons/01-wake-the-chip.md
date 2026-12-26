# Stage 1: wake the chip

By the end of this stage the drone's status LED blinks once a second, at a rate accurate enough to check with a stopwatch. To get there we set the chip's voltage, clocks and timekeeping ourselves, with no library doing it for us.

Page numbers refer to `drone_firmware/docs/stm32g4-series-reference-manual.pdf` (RM0440 Rev 1), using the numbers printed on the pages.

## Before you flash

- **Take the propellers off and unplug the battery.** USB power is enough for this stage.
- **Keep the video antenna fitted.** BETAFPV warns that powering the video transmitter without it can burn it out.
- **Get your way back ready.** Flashing our firmware replaces Betaflight. Download the Betaflight file for your board from [BETAFPV's firmware page](https://support.betafpv.com/hc/en-us/articles/40131112129817-Firmware-for-Matrix-1S-Brushless-Flight-Controller-5IN1). There are two, one for each gyro chip (ICM42688 or BMI270).
- **If Betaflight is still on the drone, save its settings.** In Betaflight Configurator's command line, run `diff all` and save the output. The Setup or CLI screen also tells you which gyro you have.

## The ideas

### A register is a row of switches

The chip's hardware is controlled by writing to fixed memory addresses. Each address is a 32-bit register, and each bit or group of bits is a switch. In C++ you would write through a `volatile` pointer. In Rust it looks like this:

```rust
RCC.cr().modify(|w| w.set_hseon(true));
```

`RCC.cr()` is an address, and `modify` reads it, changes one switch and writes it back.

`stm32-metapac` supplies those names, and it can be wrong. Version 16.0.0 has the boost-mode switch at bit 0, but the manual (page 226) has it at bit 8. We found that by checking what the code writes against the manual, so `clock.rs` sets that bit by hand.

### Everything is off until you clock it

To save power, each part of the chip ignores you until its clock is switched on in the RCC (reset and clock control). This is what caught the old `main.rs`: it switched on TIM1 and then set up TIM20.

### Why 170 MHz takes four steps

| Step | What happens | Why |
| --- | --- | --- |
| 1 | Run from the internal 16 MHz oscillator | A known, safe starting point |
| 2 | Start the 8 MHz crystal | The internal oscillator is only accurate to about 1% |
| 3 | Raise the core voltage and slow the flash reads | Transistors switch faster at a higher voltage, and flash can't keep up with the CPU |
| 4 | Start the PLL and move onto it | It multiplies the crystal's frequency up to 170 MHz |

The PLL (phase-locked loop) is a control system, so it's your third interest hiding inside the first driver. An oscillator, the VCO, runs at a speed set by a voltage. Its output is divided by `n` and compared with a reference clock, and the phase error adjusts the voltage. When the error settles, the VCO runs at exactly `n` times the reference. [Stage 1b](01b-inside-the-pll.md) goes inside that circuit.

### The first bit of concurrency

SysTick is a timer in the processor core. It interrupts the main loop 1,000 times a second to add one to a counter. The interrupt and the main loop both use that counter, so it is an `AtomicU32`. A plain global that both could change would be a data race, and Rust won't compile one without `unsafe`.

The main loop sleeps with `wfi` (wait for interrupt) between ticks.

## Work these out first

Try each one before opening the answer.

<details><summary>1. The PLL divides its input by <code>m</code>, multiplies by <code>n</code>, then divides by <code>r</code>. The reference (after <code>m</code>) must be 2.66 to 8 MHz, the VCO (after <code>n</code>) 96 to 344 MHz, and <code>r</code> is 2, 4, 6 or 8. How do you get from 8 MHz to 170 MHz?</summary>

`m = 2`, `n = 85`, `r = 2`: 8 / 2 = 4 MHz, × 85 = 340 MHz, / 2 = 170 MHz. `m = 1` can't work, because `n` would have to be 42.5.

</details>

<details><summary>2. SysTick counts down to zero from a reload value, then interrupts. What value gives 1,000 interrupts a second at 170 MHz?</summary>

169,999. One millisecond is 170,000 cycles, and the zero counts as one of them.

</details>

<details><summary>3. Suppose the chip silently stayed at 16 MHz. How often would the LED blink?</summary>

About once every 10.6 seconds, because each "millisecond" would still be 170,000 cycles. So the stopwatch really does test the clock.

</details>

<details><summary>4. If the crystal failed and the internal oscillator were 1% slow, how far out would 60 blinks be?</summary>

About 0.6 seconds, which is close to your reaction time. That's why the firmware tells you which clock it is on by blinking differently.

</details>

## Read the code

Read in this order: `main.rs`, `drivers/clock.rs`, `drivers/time.rs`, `drivers/led.rs`, `startup.rs`, `fault.rs`.

Then run `cargo test` in `flight_logic/`. That folder holds everything that needs no hardware, so its tests run on your PC.

## Bench test

1. Put the board into its bootloader, the same way as when you flashed it before. On most boards that means holding the BOOT button while you plug in the USB cable.
2. In `drone_firmware/`, run `./flash.ps1`.
3. Time 60 blinks with a stopwatch. **Pass: 60 seconds, within about half a second.**

| The LED shows | It means |
| --- | --- |
| One even blink a second | Everything works, running from the crystal |
| Two short flashes a second | It works, but the crystal didn't start |
| Three flashes, a pause, repeat | The firmware crashed |
| Nothing, or always on | It didn't start, or the LED isn't on PC15 |

If nothing happens after flashing, unplug the board and plug it back in without the button.

None of this has run on a real board yet. The code was checked by running the finished program in a processor emulator with simulated clock registers, which can't tell us about the real crystal, voltage or LED.

## Your piece: the second LED

`led.rs` only knows about PC15. There should be another LED on PC14. Make `led.rs` handle both, in about 30 lines:

1. Replace `StatusLed` with a `Led` struct that stores its pin number, plus a way to create each of the two LEDs.
2. Make the second one do a heartbeat: two quick beats, then a rest, once a second.
3. Put the heartbeat's timing in `flight_logic/src/status.rs` as a function of the time, next to `led_is_on`, and write a test for it.

A question to think about while you do it: what stops someone from creating the same LED twice, and does it matter?
