# Stage 1b: the circuit behind the clock

Stage 1 set three numbers, `m = 2`, `n = 85` and `r = 2`. This lesson explains the circuit those numbers control, why they are the only ones that work, and how much of the drone's circuitry you can actually look inside.

Page numbers for the reference manual (RM0440 Rev 1) and the datasheet (DS12712 Rev 5) are the ones printed on the pages. Both files are in `drone_firmware/docs/`.

## Why not just use a 170 MHz crystal?

A crystal is a sliver of quartz that vibrates at a fixed frequency, like a tuning fork. It is very accurate, but making one vibrate directly at 170 MHz is difficult and expensive. Ours runs at 8 MHz.

A transistor oscillator on the chip can easily run at hundreds of MHz, but its frequency drifts with temperature and voltage.

The PLL combines them: the fast oscillator does the work, and the crystal keeps correcting it.

## The loop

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

## Why 2, 85 and 2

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

## It's a control system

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

### Work these out

<details><summary>1. The designer leaves out the resistor, so <code>Kp = 0</code>. What does the loop do?</summary>

The damping term disappears, leaving a mass on a spring with no damper. The frequency swings either side of the target forever and never locks. A drone rate loop with only an integral term would do the same.

</details>

<details><summary>2. You double <code>n</code> and change nothing else. What happens to the natural frequency and the damping ratio?</summary>

Both fall by a factor of √2. The natural frequency is `√(K·Ki/n)`, and the damping ratio is `(Kp/2)·√(K/(n·Ki))`.

</details>

<details><summary>3. We use the internal 16 MHz oscillator when the crystal fails. Which numbers change?</summary>

Only `m`, which becomes 4. The reference is 4 MHz again, so the loop behaves exactly as before. Only its accuracy is worse.

</details>

## How much can we see?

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

## Circuits in the later stages

| Stage | Circuit |
| --- | --- |
| 2. USB | Differential pairs, and why two wires beat one |
| 3. Gyro | Vibrating masses, tiny capacitance changes, and the analog-to-digital converter |
| 4. Motors | The three half-bridges that drive a brushless motor |
| 5. Battery | Voltage dividers and current sensing |
