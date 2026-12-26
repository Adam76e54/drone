# Stage 1: wake the chip

By the end of this stage the drone's status LED blinks once a second, at a rate accurate enough to check with a stopwatch. To get there we set the chip's voltage, clocks and timekeeping ourselves, with no library doing it for us.

The lesson has three parts. Only Part 1 needs the drone.

1. [Get it running](#part-1-get-it-running): the drivers, the bench test and your piece of code.
2. [Inside the PLL](#part-2-inside-the-pll): why the clock settings are what they are, and how the PLL works as a control system.
3. [The crystal circuit](#part-3-the-crystal-circuit): a circuit to analyse by hand and simulate.

Page numbers are the ones printed on the pages. The manual is `drone_firmware/docs/stm32g4-series-reference-manual.pdf` (RM0440 Rev 1), and the datasheet is `drone_firmware/docs/stm32g473ce.pdf` (DS12712 Rev 5).

## Part 1: get it running

### Before you flash

- **Take the propellers off and unplug the battery.** USB power is enough for this stage.
- **Keep the video antenna fitted.** BETAFPV warns that powering the video transmitter without it can burn it out.
- **Get your way back ready.** Flashing our firmware replaces Betaflight. Download the Betaflight file for your board from [BETAFPV's firmware page](https://support.betafpv.com/hc/en-us/articles/40131112129817-Firmware-for-Matrix-1S-Brushless-Flight-Controller-5IN1). There are two, one for each gyro chip (ICM42688 or BMI270).
- **If Betaflight is still on the drone, save its settings.** In Betaflight Configurator's command line, run `diff all` and save the output. The Setup or CLI screen also tells you which gyro you have.

### The ideas

#### A register is a row of switches

The chip's hardware is controlled by writing to fixed memory addresses. Each address is a 32-bit register, and each bit or group of bits is a switch. In C++ you would write through a `volatile` pointer. In Rust it looks like this:

```rust
RCC.cr().modify(|w| w.set_hseon(true));
```

`RCC.cr()` is an address, and `modify` reads it, changes one switch and writes it back.

`stm32-metapac` supplies those names, and it can be wrong. Version 16.0.0 has the boost-mode switch at bit 0, but the manual (page 226) has it at bit 8. We found that by checking what the code writes against the manual, so `clock.rs` sets that bit by hand.

#### Everything is off until you clock it

To save power, each part of the chip ignores you until its clock is switched on in the RCC (reset and clock control). This is what caught the old `main.rs`: it switched on TIM1 and then set up TIM20.

#### Why 170 MHz takes four steps

| Step | What happens | Why |
| --- | --- | --- |
| 1 | Run from the internal 16 MHz oscillator | A known, safe starting point |
| 2 | Start the 8 MHz crystal | The internal oscillator is only accurate to about 1% |
| 3 | Raise the core voltage and slow the flash reads | Transistors switch faster at a higher voltage, and flash can't keep up with the CPU |
| 4 | Start the PLL and move onto it | It multiplies the crystal's frequency up to 170 MHz |

The PLL (phase-locked loop) is a control system, so it's your third interest hiding inside the first driver. An oscillator, the VCO, runs at a speed set by a voltage. Its output is divided by `n` and compared with a reference clock, and the phase error adjusts the voltage. When the error settles, the VCO runs at exactly `n` times the reference. [Part 2](#part-2-inside-the-pll) goes inside that circuit.

#### The first bit of concurrency

SysTick is a timer in the processor core. It interrupts the main loop 1,000 times a second to add one to a counter. The interrupt and the main loop both use that counter, so it is an `AtomicU32`. A plain global that both could change would be a data race, and Rust won't compile one without `unsafe`.

The main loop sleeps with `wfi` (wait for interrupt) between ticks.

### Work these out first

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

### Read the code

Read in this order: `main.rs`, `drivers/clock.rs`, `drivers/time.rs`, `drivers/led.rs`, `startup.rs`, `fault.rs`.

Then run `cargo test` in `flight_logic/`. That folder holds everything that needs no hardware, so its tests run on your PC.

### Bench test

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

### Your piece: the second LED

`led.rs` only knows about PC15. There should be another LED on PC14. Make `led.rs` handle both, in about 30 lines:

1. Replace `StatusLed` with a `Led` struct that stores its pin number, plus a way to create each of the two LEDs.
2. Make the second one do a heartbeat: two quick beats, then a rest, once a second.
3. Put the heartbeat's timing in `flight_logic/src/status.rs` as a function of the time, next to `led_is_on`, and write a test for it.

A question to think about while you do it: what stops someone from creating the same LED twice, and does it matter?

## Part 2: inside the PLL

Part 1 set three numbers, `m = 2`, `n = 85` and `r = 2`. This part explains the circuit those numbers control, why they are the only ones that work, and how much of the drone's circuitry you can actually look inside.

### Why not just use a 170 MHz crystal?

A crystal is a sliver of quartz that vibrates at a fixed frequency, like a tuning fork. It is very accurate, but making one vibrate directly at 170 MHz is difficult and expensive. Ours runs at 8 MHz.

A transistor oscillator on the chip can easily run at hundreds of MHz, but its frequency drifts with temperature and voltage.

The PLL combines them: the fast oscillator does the work, and the crystal keeps correcting it.

### The loop

```mermaid
flowchart LR
    X["Crystal<br/>8 MHz"] --> M["÷ m<br/>(÷ 2)"]
    M -->|"4 MHz"| D["Phase detector"]
    D -->|"error"| F["Charge pump<br/>and filter"]
    F -->|"voltage"| V["VCO<br/>340 MHz"]
    V --> R["÷ r<br/>(÷ 2)"]
    R --> C["System clock<br/>170 MHz"]
    V --> N["÷ n<br/>(÷ 85)"]
    N -->|"4 MHz"| D
```

| Block | What it is | Its job |
| --- | --- | --- |
| Dividers | Digital counters | Pass on one pulse for every `m`, `n` or `r` they receive |
| Phase detector | A little logic | Sees which 4 MHz edge arrived first, and by how much |
| Charge pump | Two switched current sources | Pushes charge in or out while there is an error |
| Loop filter | Capacitors and a resistor | Turns those pushes into a smooth voltage |
| VCO (voltage-controlled oscillator) | Often a ring of inverters | Runs faster when the voltage rises |

This is the textbook design. ST gives the dividers and the limits, but doesn't publish the circuit of its own detector, filter or VCO.

### Why 2, 85 and 2

We need `8 MHz ÷ m × n ÷ r = 170 MHz`, and the datasheet (table 46, page 121) and manual (page 250) set these limits:

| Quantity | Allowed | Ours |
| --- | --- | --- |
| Reference, after `÷ m` | 2.66 to 8 MHz | 4 MHz |
| VCO, after `× n` | 96 to 344 MHz | 340 MHz |
| Output, after `÷ r` | up to 170 MHz | 170 MHz |

The manual contradicts itself on the reference: page 237 gives a different range from page 250. Our 4 MHz is allowed by both.

**`r` must be 2.** The choices are 2, 4, 6 and 8. With `r = 4` the VCO would need to run at 680 MHz, about twice its limit.

**So the VCO must run at 340 MHz**, close to its top speed of 344 MHz.

**`m` must be 2.** That leaves three reference frequencies to try:

| `m` | Reference | `n` needed for 340 MHz |
| --- | --- | --- |
| 1 | 8 MHz | 42.5, not a whole number |
| **2** | **4 MHz** | **85** |
| 3 | 2.667 MHz | 127.5, not a whole number |

Trying every possible combination by computer gives the same single answer.

There is also a benefit to running the VCO at double speed. Dividing by two gives a clock that is high for exactly half of each cycle, whatever the shape of the VCO's own wave.

### It's a control system

This is a feedback loop like the one that will fly the drone. The match is close:

| | PLL | Drone rate loop (stage 6) |
| --- | --- | --- |
| Target | Crystal phase | Turn rate from the sticks |
| Sensor | Phase detector | Gyro |
| Controller | Charge pump and filter, acting as a PI controller | PID in our code |
| Actuator | VCO | Motors |
| What integrates | Frequency adds up into phase | Torque adds up into turn rate |

In the filter, the capacitor stores up past error, which is the integral term. The resistor reacts to the present error, which is the proportional term.

Call the phase error `e`, the VCO's sensitivity `K`, and the controller gains `Kp` and `Ki`. The loop then behaves like a mass on a spring with a damper:

```text
e'' + (K·Kp / n)·e' + (K·Ki / n)·e = 0
       └─ damping ┘    └ stiffness ┘
```

Two things follow from that equation:

- **`n` weakens the feedback.** A larger `n` makes the loop slower and less damped. It also multiplies the reference's phase noise, so designers prefer a small `n`.
- **The loop can only react as fast as it measures.** The detector gets new information 4 million times a second. Designers usually keep the loop at least ten times slower than that. Our control loop will face the same limit, set by the gyro's sample rate.

The datasheet gives a lock time of 15 µs typically, and 40 µs at most. At 4 MHz that is about 60 to 160 corrections. In `clock.rs`, this is the line that waits for it:

```rust
while !RCC.cr().read().pllrdy() {}
```

#### Work these out

<details><summary>1. The designer leaves out the resistor, so <code>Kp = 0</code>. What does the loop do?</summary>

The damping term disappears, leaving a mass on a spring with no damper. The frequency swings either side of the target forever and never locks. A drone rate loop with only an integral term would do the same.

</details>

<details><summary>2. You double <code>n</code> and change nothing else. What happens to the natural frequency and the damping ratio?</summary>

Both fall by a factor of √2. The natural frequency is `√(K·Ki/n)`, and the damping ratio is `(Kp/2)·√(K/(n·Ki))`.

</details>

<details><summary>3. We use the internal 16 MHz oscillator when the crystal fails. Which numbers change?</summary>

Only `m`, which becomes 4. The reference is 4 MHz again, so the loop behaves exactly as before. Only its accuracy is worse.

</details>

### How much can we see?

The insides of the chips are mostly closed, but how they behave is well documented. The firmware around them is largely open.

| Part | Published | Not published |
| --- | --- | --- |
| STM32G473 | Registers, block diagrams, electrical limits | Transistor-level circuits and layout |
| ICM-42688-P gyro | Block diagram, registers, noise figures | Mechanical design, analog circuits |
| Matrix 1S board | Pin map, through Betaflight's config | We found no published schematic |
| Motor controllers (ESCs) | [Bluejay firmware source](https://github.com/mathiasvr/bluejay) | The board's circuit |
| Betaflight | All of its source code | |

That is enough for us, because the textbook circuit and the measured limits explain the behaviour we depend on.

These pages are worth opening now:

- **The clock tree**, manual page 234. Find the path from the crystal to the processor.
- **The crystal circuit**, datasheet page 116. It shows the two small capacitors and the amplifier that keep the crystal vibrating.
- **Inside a pin**, manual page 308. The two output transistors are what `led.rs` switches.

To see a complete PLL down to the silicon layout, look at [avsdpll_1v8](https://github.com/lakshmi-sathi/avsdpll_1v8), an open design that multiplies by 8. It has the same blocks as the diagram above.

## Part 3: the crystal circuit

Each stage has one real circuit to analyse by hand and then simulate. This one asks **why a crystal needs two capacitors**. You already have the tools for it: RLC circuits, impedance and phase.

The datasheet's version of this circuit is Figure 22, page 116. We found no schematic for the drone's board, so the component values here are typical ones, not its actual parts. Its 8 MHz source might even be a ceramic resonator, which works the same way but is less accurate.

### The parts

```text
                 inverting amplifier (inside the chip)
             ┌────────────────|>o────────────────┐
             │                                   │
  OSC_IN ────┼──────────────┤ ▯ ├────────────────┼──── OSC_OUT
             │            crystal                │
            ═╪═ C1                              ═╪═ C2
             │                                   │
            GND                                 GND
```

Quartz is piezoelectric: a voltage bends it, and bending it makes a voltage. So the vibration looks like an ordinary circuit from outside, a series RLC with one extra capacitor across it:

| Symbol | What it represents | Our example |
| --- | --- | --- |
| `Lm` | The quartz's mass | 19.8157 mH |
| `Cm` | Its springiness | 0.02 pF |
| `Rm` | Energy lost on each swing | 30 Ω |
| `C0` | The metal plates on either side, a real capacitor | 5 pF |

It's a mass, a spring and a damper again, written as a circuit.

### Analyse it by hand

Do these on paper first.

<details><summary>1. What are the series resonant frequency and the Q of <code>Lm</code>, <code>Cm</code> and <code>Rm</code>? How does that Q compare with an RLC circuit you've built?</summary>

`fs = 1 / (2π√(Lm·Cm))` = 7.9947 MHz.

`Q = 2π·fs·Lm / Rm` ≈ 33,000. A circuit made from ordinary inductors rarely gets much past 100. That sharpness is what makes a crystal a good clock.

</details>

<details><summary>2. An oscillator needs a total phase shift of 360° around its loop. The amplifier inverts, which gives 180°. Where does the other 180° come from?</summary>

From the crystal and the two capacitors. Just above `fs` the crystal behaves like an inductor. An inductor between two capacitors to ground is a pi network, and at the right frequency it shifts the phase by 180°.

Without the capacitors the inductor has nothing to work against, so that shift never happens. In practice the pins and tracks always add a few pF, so there is some capacitance even if you fit none.

</details>

<details><summary>3. Seen from the crystal, <code>C1</code> and <code>C2</code> are in series. If each end has 12 pF fitted and about 8 pF from the pin and board, what load does the crystal see?</summary>

Each end has 20 pF to ground, and two 20 pF capacitors in series make `CL` = 10 pF.

</details>

<details><summary>4. The circuit oscillates at about <code>f = fs·(1 + Cm / (2·(C0 + CL)))</code>. What is that for our load? What if you fit 22 pF by mistake, or nothing?</summary>

| Fitted at each end | `CL` | Frequency | Error |
| --- | --- | --- | --- |
| Nothing | 4 pF | 8.00355 MHz | +444 parts per million |
| **12 pF** | **10 pF** | **8.00000 MHz** | **about 0** |
| 22 pF | 15 pF | 7.99867 MHz | −167 parts per million |

So the capacitors do two jobs. They complete the phase shift, and they tune the crystal to the frequency printed on it. A crystal is sold for one particular `CL`.

</details>

<details><summary>5. Would the Part 1 stopwatch test catch the wrong capacitors?</summary>

No. An error of 444 parts per million is 0.03 seconds in a minute. The internal oscillator's 1% is 10,000 parts per million, which you might just notice.

</details>

### Simulate it

Open [`crystal.cir`](../circuits/crystal.cir) in LTspice, run it, and plot `V(in)/V(out)`. The amplifier is replaced by a perfect source, so you see only what the crystal and capacitors do.

1. Find 8.000 MHz. The gain should be 1 and the phase about −176°. With `Rm` set to almost zero, the phase gets very close to −180°.
2. Change `Cfit` to `22p` and then `0p`. Each time, find where the gain falls through 1 on the high side of the peak, and compare it with your table.

We ran the same circuit in ngspice, and it agreed with the formula to within about 10 Hz in all three cases. We haven't opened the file in LTspice itself.

### Will it start?

The losses in `Rm` take energy out on every swing, and the amplifier has to put more back in. ST's oscillator guide, [AN2867](https://www.st.com/resource/en/application_note/an2867-oscillator-design-guide-for-stm32-microcontrollers-stmicroelectronics.pdf), section 3.4, gives the amplifier strength (transconductance) that only just keeps it going:

```text
gm_crit = 4 · ESR · (2πf)² · (C0 + CL)²       where ESR = Rm · (1 + C0/CL)²
```

<details><summary>6. Is our example safe? The datasheet (table 41, page 115) allows up to 1.5 mA/V.</summary>

ESR = 30 × (1 + 5/10)² = 67.5 Ω, so `gm_crit` ≈ 0.15 mA/V. That is about ten times below the limit, so it starts reliably.

The capacitance is squared, so oversized load capacitors make starting harder as well as shifting the frequency.

</details>

<details><summary>7. A resonator's vibration builds up or dies away with a time constant of about <code>2·Lm/Rm</code>. What is it here, and where does that show up in our firmware?</summary>

About 1.3 ms, which is thousands of times slower than a transistor. The datasheet gives a typical start-up time of 2 ms.

That is why `start_crystal` in `clock.rs` waits and keeps checking, and why it allows 100 ms before giving up.

</details>

### The next circuits

| Stage | Circuit | What's new |
| --- | --- | --- |
| 2. USB | Fast signals on a real track, with series and pull-up resistors | Reflections and impedance matching |
| 3. Gyro | Decoupling capacitors on the supply | Why a capacitor stops being one at high frequency |
| 4. Motors | A MOSFET half-bridge driving a motor winding | MOSFETs as switches: gate charge, dead time, flyback, losses |
| 5. Battery | The voltage divider and current sensor feeding the ADC | Source impedance, noise, battery sag |

We stop at the circuits around the chips. Transistor-level design inside them is left out.
