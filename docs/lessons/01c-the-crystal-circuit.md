# Stage 1c: the crystal circuit

This is the first circuit-analysis lesson. Each stage from here gets one: a real circuit to analyse by hand, then simulate.

The question for this one is **why a crystal needs two capacitors**. You already have the tools for it: RLC circuits, impedance and phase.

The datasheet's version of this circuit is Figure 22, page 116. We found no schematic for the drone's board, so the component values here are typical ones, not its actual parts. Its 8 MHz source might even be a ceramic resonator, which works the same way but is less accurate.

## The parts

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

## Analyse it by hand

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

<details><summary>5. Would the stage 1 stopwatch test catch the wrong capacitors?</summary>

No. An error of 444 parts per million is 0.03 seconds in a minute. The internal oscillator's 1% is 10,000 parts per million, which you might just notice.

</details>

## Simulate it

Open [`crystal.cir`](../circuits/crystal.cir) in LTspice, run it, and plot `V(in)/V(out)`. The amplifier is replaced by a perfect source, so you see only what the crystal and capacitors do.

1. Find 8.000 MHz. The gain should be 1 and the phase about −176°. With `Rm` set to almost zero, the phase gets very close to −180°.
2. Change `Cfit` to `22p` and then `0p`. Each time, find where the gain falls through 1 on the high side of the peak, and compare it with your table.

We ran the same circuit in ngspice, and it agreed with the formula to within about 10 Hz in all three cases. We haven't opened the file in LTspice itself.

## Will it start?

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

## The next circuits

| Stage | Circuit | What's new |
| --- | --- | --- |
| 2. USB | Fast signals on a real track, with series and pull-up resistors | Reflections and impedance matching |
| 3. Gyro | Decoupling capacitors on the supply | Why a capacitor stops being one at high frequency |
| 4. Motors | A MOSFET half-bridge driving a motor winding | MOSFETs as switches: gate charge, dead time, flyback, losses |
| 5. Battery | The voltage divider and current sensor feeding the ADC | Source impedance, noise, battery sag |

We stop at the circuits around the chips. Transistor-level design inside them is left out.
