# Lesson 1: Clocks and timing

Every digital system, from a wristwatch to a flight controller, needs something that ticks. This lesson is about where that tick comes from, how it is made both fast and accurate, and how software uses it to measure time.

We build it up from the bottom. We start with a piece of quartz, put it in a circuit that makes it vibrate, multiply its frequency with a feedback loop, and count the result. The code comes last, because by then each line of it corresponds to something you have already met.

| Section | Question it answers |
| --- | --- |
| [1. Why computers need a clock](#1-why-computers-need-a-clock) | What does the clock do, and how good must it be? |
| [2. The crystal](#2-the-crystal) | What is a crystal, electrically? |
| [3. The oscillator](#3-the-oscillator) | How do we keep it vibrating, at the right frequency? |
| [4. The phase-locked loop](#4-the-phase-locked-loop) | How do we turn 8 MHz into 170 MHz? |
| [5. Choosing the settings](#5-choosing-the-settings) | Which numbers do we give it, and why those? |
| [6. Running a chip fast](#6-running-a-chip-fast) | What else must change at high speed? |
| [7. Counting time](#7-counting-time) | How do clock ticks become milliseconds? |
| [8. The code](#8-the-code) | How does all of that look in Rust? |
| [9. On the bench](#9-on-the-bench) | Does it work on the real drone? |

Each calculation is worked through in the text before you are asked to try one. The [exercises](#exercises) at the end all have full solutions.

**What you need to know already:** RLC circuits, impedance, second-order systems, and enough programming to read simple code.

**Page references:** "manual" means `drone_firmware/docs/stm32g4-series-reference-manual.pdf` (RM0440 Rev 1), and "datasheet" means `drone_firmware/docs/stm32g473ce.pdf` (DS12712 Rev 5). The page numbers are the ones printed on the pages.

---

## 1. Why computers need a clock

*This section explains what a clock is for, how we describe its quality, and the conflict that the rest of the lesson resolves.*

### Keeping everything in step

A processor is built from two kinds of circuit. **Logic** works things out, such as the sum of two numbers. **Registers** remember the results.

Logic takes time to settle. When its inputs change, its output may flicker through several wrong values before reaching the right one, because some paths through the transistors are longer than others. If a register stored the output too early, it would store a wrong answer.

The clock solves this. It is a square wave that goes to every register, and each register stores its input only at the moment the clock rises. Between one rise and the next, the logic is free to flicker, provided it has settled by the time the next edge arrives.

This sets the speed limit of a chip. If the slowest path takes 5 ns to settle, the clock edges must be at least 5 ns apart, so the clock can run at no more than 1 / 5 ns = 200 MHz. Our processor is rated for 170 MHz, which leaves 5.9 ns per cycle. Light travels less than two metres in that time.

### Speed and accuracy are different things

A clock's **frequency** says how much work the chip can do each second. Its **accuracy** says how closely that frequency matches what we think it is.

Accuracy matters whenever the chip deals with the outside world. A gyro reports how fast the drone is turning, and we find the angle by multiplying by time. If our idea of a second is wrong, so is the angle. Two devices talking over a serial cable must also agree on how long each bit lasts.

Accuracy is usually given in **parts per million (ppm)**. An error of 1 ppm is one part in 10⁶, and 1% is 10,000 ppm.

> **Worked example 1.1.** A clock runs 100 ppm fast. How far out is it after one day?
>
> A day has 24 × 60 × 60 = 86,400 seconds. The error is 86,400 × 100 × 10⁻⁶ = **8.6 seconds**.

### The conflict

There are two easy ways to make a clock, and each gives us only half of what we want.

- **A resistor and capacitor on the chip.** Charge a capacitor through a resistor, discharge it when it reaches a threshold, and repeat. This is cheap and can be fast. But the frequency depends on the values of `R` and `C`, which vary from chip to chip and with temperature. The STM32 has one of these running at 16 MHz, and ST trims it at the factory to about 1% (manual page 236).
- **A quartz crystal.** This is accurate to tens of ppm, hundreds of times better. But crystals are practical only up to some tens of MHz, because a faster crystal has to be thinner, and eventually it becomes too fragile to make.

We want 170 MHz *and* crystal accuracy. The next two sections build the accurate clock. Section 4 then makes it fast.

---

## 2. The crystal

*Here we find out what a crystal is, turn it into a circuit we can analyse, and see how it behaves around its resonant frequency.*

### A mechanical part in an electronic circuit

Quartz is **piezoelectric**. Squeeze it and a voltage appears across it. Apply a voltage and it changes shape. The two effects are the same coupling seen from either side.

Cut a thin slice of quartz, put a metal plate on each face, and it can be made to vibrate electrically. Like any elastic object it has a natural frequency, set by its dimensions and stiffness. Quartz makes an unusually good vibrator because it loses very little energy on each cycle, and because, cut at the right angle, its stiffness hardly changes with temperature.

You already know the equation for a vibrating object with mass $m$, damping $c$ and stiffness $k$, and the equation for charge $q$ in a series RLC circuit:

```math
m\ddot{x} + c\dot{x} + kx = F
\qquad\qquad
L\ddot{q} + R\dot{q} + \frac{1}{C}q = V
```

They have the same form. Because the quartz turns force into voltage and motion into current, its mechanical vibration looks, from the outside, exactly like a series RLC circuit.

### The equivalent circuit

![A series inductor, capacitor and resistor, with another capacitor in parallel with all three](../figures/lesson-01/crystal-model.svg)

*Figure 1. The crystal's equivalent circuit. The top branch is the vibration. The bottom branch is the metal plates.*

| Part | Mechanical meaning |
| --- | --- |
| $L_m$, motional inductance | The mass of the quartz |
| $C_m$, motional capacitance | Its springiness, 1/k |
| $R_m$, motional resistance | The energy lost on each cycle |
| $C_0$, shunt capacitance | Not mechanical: the two plates form an ordinary capacitor |

The values in the figure are typical of an 8 MHz crystal, and we use them throughout the lesson. We don't know the exact part on the drone, because no schematic of the board seems to have been published. The board might even use a ceramic resonator, which works the same way but is less accurate.

The top branch resonates where its inductive and capacitive reactances cancel. This is the **series resonant frequency**:

```math
f_s = \frac{1}{2\pi\sqrt{L_m C_m}}
```

The **quality factor** $Q$ compares the energy stored with the energy lost in each cycle. A high $Q$ means a sharp resonance:

```math
Q = \frac{2\pi f_s L_m}{R_m}
```

> **Worked example 2.1.** Find $f_s$ and $Q$ for the crystal in Figure 1, using the more precise value $L_m$ = 19.8157 mH.
>
> First multiply the inductance and capacitance: 19.8157 × 10⁻³ × 0.02 × 10⁻¹² = 3.9631 × 10⁻¹⁶.
>
> Its square root is 1.99076 × 10⁻⁸, so $f_s$ = 1 / (2π × 1.99076 × 10⁻⁸) = **7.9947 MHz**.
>
> Then $Q$ = 2π × 7.9947 × 10⁶ × 19.8157 × 10⁻³ / 30 ≈ **33,000**.

For comparison, a resonant circuit made with ordinary inductors rarely does much better than 100. This enormous $Q$ is why a crystal is a good clock. Whatever the surrounding circuit does, it can pull the frequency only very slightly away from the natural one.

Notice that the answer is 7.9947 MHz, not 8. That isn't a mistake. The missing 0.07% comes from the circuit around the crystal, as section 3 shows.

### How the crystal behaves near resonance

To design a circuit around the crystal, we need its reactance at each frequency. Recall that positive reactance behaves like an inductor and negative reactance like a capacitor.

- **Below $f_s$**, the top branch is capacitive, because $C_m$ dominates.
- **Just above $f_s$**, $L_m$ dominates and the top branch is inductive.
- **Slightly higher still**, the inductive top branch resonates with $C_0$ in parallel. This is the **parallel resonant frequency** $f_p$. The reactance shoots up, changes sign, and above it the crystal is capacitive again.

![Reactance of the crystal between 7.990 and 8.019 MHz, inductive only between two closely spaced frequencies](../figures/lesson-01/reactance.svg)

*Figure 2. Reactance of the example crystal, ignoring its small resistance. The orange line and the marked point are explained in section 3.*

The crystal acts as an inductor only in the shaded band, which is just 0.2% wide. The whole of the next section depends on that fact. If we build a circuit that can oscillate only when it is given an inductor, the crystal will force it to run inside that narrow band.

---

## 3. The oscillator

*A crystal left alone soon stops vibrating. This section adds the circuit that keeps it going, and answers a question that puzzles many people: why are there two small capacitors next to every crystal?*

### What it takes to oscillate

An oscillator is an amplifier whose output is fed back to its own input. For a signal to keep itself going around that loop, two things must be true:

1. **Phase:** after one trip around the loop, the signal must arrive back in step with itself. The total phase shift must be 360°, or a multiple of it.
2. **Gain:** the signal must come back at least as large as it started, so the amplifier must make up for all the losses.

These are called the **Barkhausen conditions**. You may have met them as a warning, since they describe a feedback amplifier going unstable. Here instability is what we want.

### The circuit

Almost every microcontroller uses the arrangement in Figure 3, called a **Pierce oscillator**. The amplifier and the resistor are inside the chip. The crystal and the two capacitors are outside it, connected to the pins `OSC_IN` and `OSC_OUT`. The datasheet's own drawing is Figure 22 on page 116.

![An inverting amplifier with a feedback resistor and a crystal both connected from its output to its input, and a capacitor to ground from each side](../figures/lesson-01/pierce.svg)

*Figure 3. The Pierce oscillator.*

The resistor $R_F$ has a supporting role. It holds the amplifier's input and output at the same middle voltage, where it amplifies best. At 200 kΩ it is too large to affect the oscillation, so we can ignore it from here on.

The amplifier **inverts**: when its input goes up, its output goes down. That is a phase shift of 180°, so the crystal and capacitors must provide the other 180°.

### Where the other 180° comes from

Look at the lower half of Figure 3 and follow the loop from ground, up through $C_1$, across the crystal, down through $C_2$, and back to ground. It is an inductor (the crystal, in its inductive band) in series with two capacitors: a resonant circuit.

At resonance a large current circulates around that loop. At any instant it flows *up* through one capacitor and *down* through the other. So while one capacitor's voltage is rising, the other's is falling. The voltages at the two ends of the crystal are therefore opposite in sign, which is exactly the 180° shift we need.

This explains why the capacitors must be there. Without them there is no path for the circulating current, so there is no inversion and no oscillation. In practice the pins and circuit-board tracks always add a few pF, so a board with the capacitors missing may still work, but at the wrong frequency.

### The capacitors set the frequency

The circuit oscillates where the crystal's inductive reactance cancels the reactance of the capacitors connected across it. Seen from the crystal, $C_1$ and $C_2$ are in series, and the combination is called the **load capacitance**:

```math
C_L = \frac{C_1 C_2}{C_1 + C_2}
```

When the two are equal, $C_L$ is half of either one. Remember that $C_1$ and $C_2$ include the capacitance of the pins and tracks as well as the parts you solder on.

In Figure 2 the orange line is the reactance needed to cancel a 10 pF load. It crosses the crystal's curve at one point inside the inductive band, and that is where the circuit runs.

We can also find that point with algebra. Close to resonance, the reactance of the top branch in Figure 1 is approximately

```math
X = 2\pi f L_m - \frac{1}{2\pi f C_m} \approx 4\pi L_m (f - f_s)
```

It has to cancel everything connected across it, which is $C_0$ and $C_L$ in parallel. Setting $X = 1 / (2\pi f_s (C_0 + C_L))$ and using $4\pi^2 f_s^2 L_m = 1/C_m$ to remove $L_m$ gives

```math
f = f_s\left(1 + \frac{C_m}{2(C_0 + C_L)}\right)
```

> **Worked example 3.1.** Each side of our crystal has a 12 pF capacitor fitted, and the pin and track add about 8 pF. What frequency does the circuit run at?
>
> Each side has 12 + 8 = 20 pF to ground, so $C_L$ = 20 / 2 = 10 pF.
>
> The correction is 0.02 / (2 × (5 + 10)) = 6.667 × 10⁻⁴.
>
> So $f$ = 7.99467 × (1 + 0.0006667) = **8.0000 MHz**.

So that is where the missing 0.07% went. A crystal's manufacturer cuts it to give the frequency printed on the case *when it is connected to a particular load capacitance*, and states that value in its datasheet. Fitting the wrong capacitors shifts the clock:

| Fitted on each side | $C_L$ | Frequency | Error |
| --- | --- | --- | --- |
| Nothing | 4 pF | 8.00355 MHz | +444 ppm |
| **12 pF** | **10 pF** | **8.00000 MHz** | **0** |
| 22 pF | 15 pF | 7.99867 MHz | −167 ppm |

### Will it start?

The second Barkhausen condition was about gain. The crystal's resistance takes energy out on every cycle, and the amplifier must put back more than that.

The amplifier's strength is measured by its **transconductance** $g_m$: the change in output current for a given change in input voltage. ST's oscillator guide, [AN2867](https://www.st.com/resource/en/application_note/an2867-oscillator-design-guide-for-stm32-microcontrollers-stmicroelectronics.pdf) (section 3.4), gives the value at which the energy put in just balances the losses:

```math
g_{m,crit} = 4 \cdot ESR \cdot (2\pi f)^2 (C_0 + C_L)^2
\qquad
ESR = R_m\left(1 + \frac{C_0}{C_L}\right)^2
```

$ESR$, the effective series resistance, is $R_m$ adjusted for the current that leaks through $C_0$.

> **Worked example 3.2.** The datasheet (table 41, page 115) allows a crystal that needs up to 1.5 mA/V. Will ours start?
>
> $ESR$ = 30 × (1 + 5/10)² = 30 × 2.25 = 67.5 Ω.
>
> (2πf)² = (5.027 × 10⁷)² = 2.527 × 10¹⁵, and ($C_0 + C_L$)² = (15 × 10⁻¹²)² = 2.25 × 10⁻²².
>
> $g_{m,crit}$ = 4 × 67.5 × 2.527 × 10¹⁵ × 2.25 × 10⁻²² = 1.5 × 10⁻⁴ A/V = **0.15 mA/V**.
>
> That is ten times less than the limit, so it will start reliably.

The capacitance is squared in that formula. Oversized load capacitors therefore make a crystal harder to start, as well as shifting its frequency.

### How long does it take?

A vibration in a resonant circuit grows or dies away with a time constant of about $2L_m/R_m$. For our crystal that is 2 × 0.0198 / 30 = 1.3 ms.

This is a long time for a processor, which gets through tens of thousands of instructions while it waits. The datasheet gives a typical start-up time of 2 ms. So a program can't simply switch the crystal on and use it. It must switch it on and *wait*, and it should also have a plan in case the crystal never starts. Both will appear in the code.

### Try it in a simulator

The file [`crystal.cir`](../circuits/crystal.cir) contains the crystal and its capacitors. A perfect voltage source stands in for the amplifier, so you see only what the crystal circuit does.

1. Open it in LTspice, run it, and plot `V(in)/V(out)`.
2. Look at 8.000 MHz. The gain is 1 and the phase is about −176°. The missing few degrees are caused by $R_m$. Reduce it to 0.5 Ω and the phase becomes −179.9°.
3. Change `Cfit` to `22p`, then `0p`. Each time, find where the gain falls through 1 on the high side of the peak, and compare that frequency with the table above.

We checked the circuit in ngspice, a similar program, and it agreed with the formula to within about 10 Hz. We haven't opened the file in LTspice itself.

---

## 4. The phase-locked loop

*We now have an accurate 8 MHz clock. This section shows how a feedback loop turns it into a fast clock without losing the accuracy, and analyses that loop as a control system.*

### The idea

Section 1 gave us two imperfect clocks: a fast one that drifts, and an accurate one that is slow. The **phase-locked loop (PLL)** combines them. It lets the fast oscillator run, continually compares it with the crystal, and corrects it.

Two signals of such different speeds can't be compared directly, so we first divide the fast one down. If we divide it by 85 and find that the result matches a 4 MHz reference exactly, the fast oscillator must be running at exactly 85 × 4 = 340 MHz. **Dividing inside the feedback path multiplies the output.** The same trick sets the gain of an op-amp circuit, where feeding back a tenth of the output gives a gain of ten.

### The blocks

```mermaid
flowchart LR
    X["Crystal<br/>8 MHz"] --> M["÷ m"]
    M -->|"reference"| D["Phase detector"]
    D -->|"error"| F["Charge pump<br/>and loop filter"]
    F -->|"voltage"| V["VCO"]
    V --> R["÷ r"]
    R --> C["System clock"]
    V --> N["÷ n"]
    N -->|"feedback"| D
```

*Figure 4. The phase-locked loop. The names m, n and r are the ones used in the STM32 manual.*

Follow the signal around the loop:

1. **Input divider, ÷ m.** Divides the crystal's frequency to make the **reference**.
2. **Phase detector.** Compares the reference with the divided-down feedback, and reports which edge came first and by how long.
3. **Charge pump and loop filter.** Two switched current sources push charge into a capacitor if the oscillator is late, or pull it out if it is early. The result is a smooth control voltage.
4. **VCO, the voltage-controlled oscillator.** Produces a frequency that rises with the control voltage. On a chip it is often a ring of inverters, which switch faster when given more voltage or current.
5. **Feedback divider, ÷ n.** Divides the VCO's output before it is compared, which sets the multiplication.
6. **Output divider, ÷ r.** Sits outside the loop, and brings the VCO's frequency down to the one we want.

Putting the dividers together gives the formula that we use in section 5:

```math
f_{out} = \frac{f_{in}}{m} \times n \times \frac{1}{r}
```

This is the textbook design. ST publishes the dividers and their limits, but not the circuit of its own detector, filter or VCO. For a design you can follow down to the silicon layout, see the open-source [avsdpll_1v8](https://github.com/lakshmi-sathi/avsdpll_1v8), which multiplies by 8.

### The loop as a control system

Let's find out how the loop behaves when it is switched on. We'll track the **phase error** $e$, the difference in phase between the reference and the feedback.

**The controller.** The filter's capacitor accumulates charge, so its voltage depends on the *past* error: that is integral action. A resistor in series with it adds a voltage that depends on the *present* error: that is proportional action. Together they are a PI controller with gains $K_p$ and $K_i$:

```math
v = K_p\,e + K_i \int e \, dt
```

**The plant.** The VCO's frequency is $Kv$, where $K$ is its sensitivity to voltage. But the detector measures phase, and phase is the integral of frequency. So the plant is an integrator. After the feedback divider, the phase grows at a rate of $Kv/n$.

**Closing the loop.** The error changes at the difference between the two rates: $\dot{e} = \omega_{ref} - Kv/n$. Differentiating once more, and substituting for $v$, gives

```math
\ddot{e} + \frac{K K_p}{n}\,\dot{e} + \frac{K K_i}{n}\,e = 0
```

This is the mass, spring and damper again. Comparing it with the standard form $\ddot{e} + 2\zeta\omega_n\dot{e} + \omega_n^2 e = 0$ gives the natural frequency and the damping ratio:

```math
\omega_n = \sqrt{\frac{K K_i}{n}}
\qquad\qquad
\zeta = \frac{K_p}{2}\sqrt{\frac{K}{n K_i}}
```

### What the equation tells us

![Three plots of VCO frequency against time. With zero damping it swings forever, with 0.2 it rings, and with 0.7 it settles in about 15 microseconds](../figures/lesson-01/pll-lock.svg)

*Figure 5. The loop starting from 200 MHz, for three damping ratios. The natural frequency of 60 kHz is chosen for illustration. ST doesn't publish the real one.*

**Integral action alone never settles.** With $K_p = 0$ the damping term vanishes, and the frequency swings around the target forever. That is why the filter needs its resistor.

**Integral action removes the steady error.** The loop comes to rest only when $e$ stops changing and is zero. At that point the feedback matches the reference exactly, so the output has the *same percentage accuracy as the crystal*. This is how we get accuracy and speed together.

**A large $n$ weakens the loop.** Both $\omega_n$ and $\zeta$ contain $1/\sqrt{n}$, so a large $n$ makes the loop slower and less damped. It also multiplies the small timing errors in the reference. Designers therefore prefer a small $n$ when they have the choice.

**The loop can't react faster than it measures.** The detector gets new information once per reference cycle. Designers usually make the loop at least ten times slower than that, so that the smooth equations above remain a good description. This limit applies to every digital control system.

The datasheet (table 46, page 121) says the real PLL locks in 15 µs typically and 40 µs at most. With a 4 MHz reference, that is about 60 to 160 comparisons.

### The same loop, elsewhere

The structure you have just analysed is everywhere: an integrating plant, a PI controller, and a measurement fed back. In the drone, torque from the motors adds up into turn rate, the gyro measures it, and a controller corrects it. The equation will be the same, with different letters. PLLs themselves also tune radios, recover data from cables and discs, and track the rotor's position in some motor drives.

---

## 5. Choosing the settings

*We know what m, n and r do. Now we work out their values, starting with the limits and the reasons for them.*

### The limits

Not every combination works, because each block has a range it was designed for. These come from the datasheet (table 46, page 121) and the manual (pages 250 and 251):

| Quantity | Limit | Why there is a limit |
| --- | --- | --- |
| $m$ | 1 to 16 | Size of the divider |
| Reference, $f_{in}/m$ | 2.66 to 8 MHz | Too slow, and corrections come too rarely. Too fast, and the detector can't keep up |
| $n$ | 8 to 127 | Size of the divider |
| VCO, reference × $n$ | 96 to 344 MHz | The range the oscillator can cover |
| $r$ | 2, 4, 6 or 8 | See below |
| Output | up to 170 MHz | The processor's own limit |

The numbers are ST's. ST doesn't give its reasons, so the last column is the usual engineering explanation.

### Why r must be even

A digital divider is a counter: it counts input edges, and changes its output when it reaches a certain number. The simplest one is a single flip-flop that toggles on every rising edge of the input. Its output is high for one whole input cycle and then low for one, which divides the frequency by 2.

![Timing diagram. Dividing by 2 gives a wave that is high half the time, dividing by 3 gives one third, and dividing by 3 then 2 gives half again](../figures/lesson-01/dividers.svg)

*Figure 6. Dividing a clock by an even and an odd number.*

Dividing by 3 is awkward. The output can change only on a rising edge of the input, so it must be high for one cycle and low for two, or the reverse. It can't be high for one and a half. The fraction of time that a clock is high is its **duty cycle**, and here it is 1/3 rather than 1/2.

Chips prefer a duty cycle of 1/2. Some circuits use the falling edge as well as the rising one, and memories often have a minimum time for each half of the cycle. An uneven clock shortens one of the halves, and so lowers the top speed.

The cure is to finish with a divide-by-2. Any division is allowed first, and the toggling flip-flop then evens it out, as the last row of Figure 6 shows. That gives 2 × 1, 2 × 2, 2 × 3 and 2 × 4, which are the values 2, 4, 6 and 8 that $r$ can take.

ST doesn't state this as its reason, but the manual supports it. Another of the PLL's outputs, called P, can divide by odd numbers (page 250), so odd division is possible on this chip. And for a different divider, the manual warns that "for odd clock division factors, CLK's duty cycle is not 50%" (page 548).

### Working out the values

> **Worked example 5.1.** Find $m$, $n$ and $r$ to turn 8 MHz into 170 MHz.
>
> **Start at the output**, because that is where we have the least freedom. The VCO must run at 170 × $r$:
>
> | $r$ | VCO needed | Allowed (96 to 344 MHz)? |
> | --- | --- | --- |
> | **2** | **340 MHz** | **Yes** |
> | 4 | 680 MHz | No |
> | 6 | 1,020 MHz | No |
> | 8 | 1,360 MHz | No |
>
> So **$r$ = 2**, and the VCO runs at 340 MHz.
>
> **Next, the reference.** It is 8 MHz divided by $m$, and must be between 2.66 and 8 MHz. That allows $m$ = 1, 2 or 3. For each one, $n$ must be 340 divided by the reference, and must be a whole number:
>
> | $m$ | Reference | $n$ = 340 ÷ reference | Whole number? |
> | --- | --- | --- | --- |
> | 1 | 8 MHz | 42.5 | No |
> | **2** | **4 MHz** | **85** | **Yes** |
> | 3 | 2.667 MHz | 127.5 | No |
>
> So **$m$ = 2** and **$n$ = 85**.
>
> **Check:** 8 ÷ 2 = 4 MHz, × 85 = 340 MHz, ÷ 2 = 170 MHz.

This is the only solution. The method works for any PLL: list the output dividers that keep the VCO in range, then the input dividers that keep the reference in range, and look for a whole-number $n$. If several work, prefer the smallest $n$, for the reasons in section 4.

If the crystal doesn't start, we can use the chip's 16 MHz oscillator instead. Setting $m$ = 4 gives the same 4 MHz reference, so nothing after it has to change.

---

## 6. Running a chip fast

*Changing the clock isn't enough by itself. Two other parts of the chip have to be prepared before it can run at 170 MHz, and there is a switch for every peripheral.*

### Voltage

A transistor switches by charging and discharging tiny capacitances. A higher supply voltage drives more current, so the switching is faster. The price is power, because a digital circuit uses roughly

```math
P \approx \alpha\, C V^2 f
```

where $C$ is the capacitance being switched, $f$ is the clock frequency and $\alpha$ is the fraction of the circuit that switches on each cycle. The voltage is squared, so chips use the lowest voltage that is fast enough.

The STM32 lets us choose. Up to 150 MHz it can use its normal core voltage. Above that, the manual requires **boost mode**, which raises the voltage to 1.28 V (page 190). Page 191 gives the sequence. It includes running the processor at half speed for at least a microsecond, so that the current it draws rises in two steps rather than one.

### Memory

The program is stored in **flash memory**, which is slower than the processor. If the processor asked for an instruction on every cycle at 170 MHz, flash couldn't deliver it in time. So we tell the processor to wait a few extra cycles, called **wait states**, on each read.

> **Worked example 6.1.** In boost mode the flash can be read at up to 34 MHz with no wait states. How many are needed at 170 MHz?
>
> A read takes 1 / 34 MHz = 29.4 ns.
>
> One cycle at 170 MHz takes 5.88 ns, so a read needs 29.4 / 5.88 = 5 cycles.
>
> The first cycle is the normal one, so we need **4 wait states**.

Our copy of the manual says 8, because it is an early edition. ST later [re-measured the flash](https://community.st.com/t5/stm32-mcus-products/stm32g474-flash-wait-states-at-170mhz-cpu-clock/td-p/236710) and reduced the figure to 4. Waiting on every read would be slow, so the chip also fetches the next instructions early (**prefetching**) and keeps recently used ones in a small, fast memory (a **cache**).

### Distribution

The clock then has to reach every part of the chip. It fans out through a **clock tree**, drawn on page 234 of the manual. It is worth finding the crystal (`HSE OSC`) on that page and tracing the route through `/M`, the PLL and `/R` to the processor (`HCLK`).

The formula for power also explains a detail that catches everyone out. A part that receives no clock doesn't switch, so it uses almost no power. For that reason nearly every peripheral's clock is **off** after a reset, and you must turn on the ones you want. A peripheral with no clock ignores everything you write to it, and gives no error.

---

## 7. Counting time

*The processor now has a fast, accurate tick. This short section turns it into something a program can use: milliseconds.*

A **timer** is a counter that changes by one on every clock cycle. If we know the clock's frequency, the count tells us the time.

The processor contains a simple timer called **SysTick**. It counts *down* from a number we choose. When it reaches zero it does two things: it reloads that number, and it triggers an **interrupt**. An interrupt makes the processor pause whatever it is doing, run a short function, and then carry on where it left off.

If that function adds one to a variable, and we arrange for it to run 1,000 times a second, the variable counts milliseconds.

> **Worked example 7.1.** What number should SysTick count down from to give 1,000 interrupts a second at 170 MHz?
>
> One millisecond is 170,000,000 / 1,000 = 170,000 cycles.
>
> The counter visits every value from the starting number down to 0. Counting from 3 visits 3, 2, 1 and 0, which is four values. So we start from one less than the number of cycles we want: **169,999**.

This is the last link in a chain. The accuracy of a millisecond in our program is the accuracy of the quartz, carried up through the oscillator, the PLL and the counter. In the drone, that millisecond will become the time step of the control loop.

---

## 8. The code

*Everything the chip has to do is now settled, so the code is mostly a matter of saying it in the right order. We look first at how a program controls hardware, then go through the files.*

### Registers: how software touches hardware

Each piece of hardware on the chip is controlled through **registers**, which are 32-bit locations at fixed memory addresses. Each bit, or small group of bits, acts as a switch or an indicator light. Writing a 1 to a particular bit of the register called `RCC_CR` starts the crystal oscillator. Reading another bit tells you whether it is ready.

(These are not the same registers as in section 1, though the word is shared. Those are inside the processor. These are how the processor sees the hardware around it.)

In Rust, switching on the crystal looks like this:

```rust
RCC.cr().modify(|w| w.set_hseon(true));
```

- `RCC` is the *reset and clock control* block, and `cr()` is its control register.
- `modify` reads the register, lets us change it, and writes it back, so the other 31 bits keep their values.
- `|w| ...` is a **closure**, a small unnamed function, like a lambda in C++. `w` is the value being changed.
- `HSE` is ST's name for the crystal oscillator: *high-speed external*.

The names come from a library, `stm32-metapac`, which holds the addresses and bit positions and does nothing else.

### Setting the clock: `drivers/clock.rs`

The function `init` has four steps, and you have met the reason for each one.

```rust
pub fn init() -> ClockSource {
    run_from_internal_oscillator(); // a known, safe starting point
    let source = start_crystal();   // section 3
    enter_boost_mode();             // section 6
    start_pll(source);              // sections 4 and 5
    source
}
```

**Step 1** switches to the internal 16 MHz oscillator. We can't reconfigure the PLL while the processor is running from it, just as you can't change a car's engine while driving.

**Step 2** starts the crystal, and waits as section 3 said it must:

```rust
RCC.cr().modify(|w| w.set_hseon(true));
for _ in 0..100 {
    if RCC.cr().read().hserdy() {
        return ClockSource::Crystal;
    }
    cortex_m::asm::delay(16_000); // about 1 ms at 16 MHz
}
RCC.cr().modify(|w| w.set_hseon(false));
ClockSource::Internal
```

A healthy crystal is ready in a couple of milliseconds. We allow about 100 before giving up and using the internal oscillator. The function returns which of the two we ended up with, as a value of the `enum` type `ClockSource`.

**Step 3** turns on boost mode and sets the 4 wait states. One line looks odd:

```rust
const R1MODE: u32 = 1 << 8;
PWR.cr5().modify(|w| w.0 &= !R1MODE);
```

The bit is called R1MODE, and *clearing* it turns boost on. We change it by hand because version 16.0.0 of `stm32-metapac` has it at bit 0, while the manual (page 226) has it at bit 8. Libraries make mistakes too, and the manual is where you check.

**Step 4** loads $m$, $n$ and $r$, starts the PLL, and waits for it to lock:

```rust
RCC.cr().modify(|w| w.set_pllon(true));
while !RCC.cr().read().pllrdy() {}
```

That second line is Figure 5 happening in hardware. Once the loop has settled, the processor switches over to it, runs at half speed for a moment, and then goes to full speed.

The settings themselves are written as constants near the top of the file:

```rust
const FROM_CRYSTAL: Pll = Pll { input_hz: 8_000_000, m: 2, n: 85, r: 2 };
const _: () = assert!(FROM_CRYSTAL.is_valid() && FROM_CRYSTAL.sysclk_hz() == SYSCLK_HZ);
```

`is_valid` checks the limits from section 5. Because this is a constant, the check runs *while the program is being compiled*. Change `n` to 90 and the program won't build, so a setting that breaks the limits never reaches the chip.

### Keeping time: `drivers/time.rs`

This is section 7 in code. The reload value is the one from worked example 7.1:

```rust
systick.set_reload(SYSCLK_HZ / 1000 - 1);
```

And this is the function that the interrupt runs:

```rust
static MILLIS: AtomicU32 = AtomicU32::new(0);

#[exception]
fn SysTick() {
    MILLIS.fetch_add(1, Ordering::Relaxed);
}
```

Why not use an ordinary variable? Because two pieces of code share it: the interrupt changes it, and the main program reads it. An interrupt can arrive at any moment, including halfway through an operation on that variable. An **atomic** type guarantees that each operation happens completely or not at all.

In C++ it is easy to forget this, and the bug may show up only once in a million times. Rust treats sharing a changeable variable this way as an error, and won't compile it unless you use a safe type such as this one or explicitly write `unsafe`. This is our first taste of **concurrency**, which later lessons take further.

### Blinking: `drivers/led.rs` and `main.rs`

The LED driver turns on the clock for the LED's pin (section 6 explained why), makes the pin an output, and offers one function, `set`. Inside the pin are two transistors, one connecting it to the supply and one to ground, and `set` chooses which is on. The manual draws them on page 308.

`main.rs` brings everything together:

```rust
loop {
    led.set(status::led_is_on(source, time::millis()));
    cortex_m::asm::wfi(); // sleep until the next interrupt, at most 1 ms away
}
```

The decision about *when* the LED is lit is in a separate package, `flight_logic`, which contains no hardware code. That lets us test it on a PC. Run `cargo test` in the `flight_logic` folder to see it.

Two smaller files complete the program. `startup.rs` tidies up after the USB bootloader, which starts our program without resetting the chip first. `fault.rs` flashes the LED three times, over and over, if the program crashes.

---

## 9. On the bench

*Finally, a measurement. The LED should blink once a second, and a stopwatch can tell us whether the whole chain works.*

### Is a stopwatch good enough?

Suppose the PLL had failed and the processor were running at 16 MHz. SysTick would still count 170,000 cycles, but they would take 10.6 ms instead of 1. The LED would blink about once every 10.6 seconds. A stopwatch would certainly catch that.

It can't measure the crystal's accuracy. An error of 444 ppm, from our table in section 3, adds up to only 0.03 seconds in a minute. Your reaction time is several times larger. Even the internal oscillator's 1% is only 0.6 seconds in a minute, so the firmware tells you which clock it is using by blinking differently.

This is worth doing before any experiment. Ask which faults the measurement could reveal, and which would go unnoticed.

### Before you flash

- **Take the propellers off and unplug the battery.** USB power is enough.
- **Keep the video antenna fitted.** BETAFPV warns that powering the video transmitter without it can burn it out.
- **Get your way back ready.** Our firmware replaces Betaflight. Download the Betaflight file for your board from [BETAFPV's firmware page](https://support.betafpv.com/hc/en-us/articles/40131112129817-Firmware-for-Matrix-1S-Brushless-Flight-Controller-5IN1). There are two, one for each gyro chip (ICM42688 or BMI270).
- **If Betaflight is still on the drone, save its settings.** In Betaflight Configurator's command line, run `diff all` and save the output. Betaflight can also tell you which gyro you have.

### The test

1. Put the board into its bootloader, the same way as when you flashed it before. On most boards that means holding the BOOT button while you plug in the USB cable.
2. In the `drone_firmware` folder, run `./flash.ps1`.
3. Time 60 blinks. **It passes if they take 60 seconds, within about half a second.**

| The LED shows | It means |
| --- | --- |
| One even blink a second | Everything works, running from the crystal |
| Two short flashes a second | It works, but the crystal didn't start |
| Three flashes, a pause, repeat | The firmware crashed |
| Nothing, or always on | It didn't start, or the LED isn't on pin PC15 |

If nothing happens after flashing, unplug the board and plug it back in without the button.

This code hasn't been run on a real board yet. We have run it only in a processor emulator with simulated clock registers, which can't tell us about the real crystal, voltage or LED. Yours will be the first real test.

---

## Summary

- A clock keeps a chip's registers in step. Its frequency limits how much work is done, and its accuracy limits how well the chip can measure time.
- A crystal is a mechanical resonator that behaves like an RLC circuit with an enormous $Q$. It is inductive only in a very narrow band.
- A Pierce oscillator needs that inductance to complete its 360° phase shift, so it can run only inside the band. The load capacitors make the circulating current possible, and set the exact frequency.
- A PLL is a feedback loop that locks a fast oscillator to a slow reference. Dividing by $n$ in the feedback path multiplies the frequency by $n$.
- To choose PLL settings, work back from the output: $r$ from the VCO's range, then $m$ and $n$ from the reference's range.
- Running faster needs a higher core voltage and more wait states for the flash memory.
- A timer counts clock cycles, and an interrupt turns that count into milliseconds.

---

## Exercises

These use only what the lesson has covered. Each has a full solution, so try it first and then compare your method as well as your answer.

**1. (Section 1)** A cheap digital watch uses a crystal that is accurate to 20 ppm. How far out could it be after 30 days?

<details><summary>Solution</summary>

30 days is 30 × 86,400 = 2,592,000 seconds.

The error is 2,592,000 × 20 × 10⁻⁶ = **52 seconds**, fast or slow.

</details>

**2. (Section 2)** Another 8 MHz crystal has $L_m$ = 14.7 mH, $C_m$ = 0.027 pF and $R_m$ = 8 Ω. Find $f_s$ and $Q$. Would it be a better or worse clock than our example?

<details><summary>Solution</summary>

$L_m C_m$ = 14.7 × 10⁻³ × 0.027 × 10⁻¹² = 3.969 × 10⁻¹⁶, and its square root is 1.99224 × 10⁻⁸.

$f_s$ = 1 / (2π × 1.99224 × 10⁻⁸) = **7.989 MHz**.

$Q$ = 2π × 7.989 × 10⁶ × 14.7 × 10⁻³ / 8 ≈ **92,000**.

Its $Q$ is almost three times higher, because it loses less energy on each cycle. But $C_m$ is larger too, so the load capacitors have more influence: the shift in section 3 is proportional to $C_m$. The higher $Q$ is an advantage, but this crystal needs more care with its capacitors.

</details>

**3. (Section 3)** A crystal is specified for a load capacitance of 12.5 pF. The pins and tracks add about 6 pF on each side. What capacitors should you fit?

<details><summary>Solution</summary>

Equal capacitors in series give half of either one, so each side needs 2 × 12.5 = 25 pF in total.

The pin and track already provide 6 pF, which leaves 25 − 6 = **19 pF**. The nearest standard value is **18 pF**.

With 18 pF fitted, each side has 24 pF and $C_L$ is 12 pF. That is close enough to 12.5: for a crystal like our example, the formula in section 3 gives a shift of only about 17 ppm.

</details>

**4. (Section 4)** What would the loop do if its designer left out the filter's resistor? Which control-system term is missing?

<details><summary>Solution</summary>

The resistor provides the proportional term, so $K_p = 0$. The equation becomes

```math
\ddot{e} + \frac{K K_i}{n}\,e = 0
```

There is no $\dot{e}$ term, so there is no damping: it is a mass on a spring. The frequency swings either side of the target forever, as in the first plot of Figure 5, and the PLL never locks.

</details>

**5. (Section 4)** You double $n$ and change nothing else. What happens to $\omega_n$ and $\zeta$? If the damping ratio was 0.7, what is it now?

<details><summary>Solution</summary>

Both are proportional to $1/\sqrt{n}$, so both fall by a factor of √2 = 1.41.

The new damping ratio is 0.7 / 1.41 = **0.49**. The loop is slower and overshoots more. If you wanted the old behaviour back, you would double $K$. Both formulas contain $K/n$, so that cancels the change exactly.

</details>

**6. (Section 5)** Another board has a 25 MHz crystal, and you want 150 MHz from the same PLL. Find every valid combination, and choose the best.

<details><summary>Solution</summary>

**Output first.** The VCO must run at 150 × $r$. With $r$ = 2 that is 300 MHz, which is in range. With $r$ = 4 it is 600 MHz, which is too fast. So $r$ = 2.

**Then the reference.** 25 / $m$ must be between 2.66 and 8 MHz, so $m$ can be 4 to 9. Then $n$ = 300 ÷ (25 / $m$) = 12 × $m$, which is always a whole number:

| $m$ | Reference | $n$ |
| --- | --- | --- |
| **4** | **6.25 MHz** | **48** |
| 5 | 5 MHz | 60 |
| 6 | 4.17 MHz | 72 |
| 7 | 3.57 MHz | 84 |
| 8 | 3.13 MHz | 96 |
| 9 | 2.78 MHz | 108 |

All six work. The best is **$m$ = 4, $n$ = 48, $r$ = 2**, because it has the smallest $n$ and the fastest reference.

</details>

**7. (Section 5)** Suppose $r$ could be any whole number. Would $r$ = 3 give us another way to make 170 MHz? What would the output look like?

<details><summary>Solution</summary>

No. The VCO would have to run at 170 × 3 = 510 MHz, and its limit is 344 MHz.

At a lower output frequency, $r$ = 3 could work. For example, a 300 MHz VCO would give 100 MHz. The output would be high for one VCO cycle and low for two, a duty cycle of 1/3. Each high period would last 3.3 ns instead of the 5 ns of an even 100 MHz clock. Any circuit needing at least, say, 4 ns in each half would fail.

</details>

**8. (Section 7)** You want an interrupt 10,000 times a second at 170 MHz. What is the reload value? SysTick's counter has 24 bits, so what is the slowest interrupt it can produce?

<details><summary>Solution</summary>

Each interval is 170,000,000 / 10,000 = 17,000 cycles, so the reload value is **16,999**.

A 24-bit counter can hold values up to 2²⁴ − 1 = 16,777,215, which gives 16,777,216 cycles. At 170 MHz that takes 16,777,216 / 170,000,000 = **98.7 ms**, or about 10 interrupts a second. For anything slower, count several interrupts, as our millisecond counter does.

</details>

---

## Project: the second LED

This is your piece of the firmware, about 30 lines. `led.rs` controls only the LED on pin PC15. There should be another on PC14.

1. In `led.rs`, replace `StatusLed` with a `Led` struct that remembers its pin number, and give it a way to create each of the two LEDs.
2. In `flight_logic/src/status.rs`, next to `led_is_on`, write a function that takes the time and says whether a heartbeat LED should be lit. Make it two quick beats, then a rest, once a second. Write a test for it.
3. Use both in `main.rs`. The compiler will also point out that `fault.rs` needs a small change.

A good way in is to read `led.rs` and `status.rs` as they are, and copy their pattern.

<details><summary>Worked solution</summary>

**`drone_firmware/src/drivers/led.rs`**. The pin number moves from a constant into the struct:

```rust
//! The two LEDs, on PC15 and PC14.

use stm32_metapac::{GPIOC, RCC, gpio::vals};

pub struct Led {
    pin: usize, // private, so other modules can't make an Led on some other pin
}

impl Led {
    pub fn status() -> Self {
        Self::new(15)
    }

    pub fn heartbeat() -> Self {
        Self::new(14)
    }

    fn new(pin: usize) -> Self {
        RCC.ahb2enr().modify(|w| w.set_gpiocen(true));
        let _ = RCC.ahb2enr().read();

        let led = Self { pin };
        led.set(false);
        GPIOC.ospeedr().modify(|w| w.set_ospeedr(pin, vals::Ospeedr::LOW_SPEED));
        GPIOC.otyper().modify(|w| w.set_ot(pin, vals::Ot::PUSH_PULL));
        GPIOC.moder().modify(|w| w.set_moder(pin, vals::Moder::OUTPUT));
        led
    }

    pub fn set(&self, on: bool) {
        GPIOC.bsrr().write(|w| {
            if on {
                w.set_br(self.pin, true);
            } else {
                w.set_bs(self.pin, true);
            }
        });
    }
}
```

**`flight_logic/src/status.rs`**. Add the function, and add the test inside the existing `mod tests`:

```rust
/// Two quick beats and a rest, once a second.
pub const fn heartbeat_is_on(now_ms: u32) -> bool {
    let phase = now_ms % 1000;
    phase < 80 || (phase >= 160 && phase < 240)
}
```

```rust
#[test]
fn heartbeat_beats_twice_then_rests() {
    assert!(heartbeat_is_on(0));
    assert!(!heartbeat_is_on(100));
    assert!(heartbeat_is_on(200));
    assert!((240..1000).all(|t| !heartbeat_is_on(t)));
    assert!(heartbeat_is_on(1000), "it repeats every second");
}
```

**`drone_firmware/src/main.rs`**. Import `led::Led` instead of `led::StatusLed`, then:

```rust
let status_led = Led::status();
let heartbeat_led = Led::heartbeat();

loop {
    let now = time::millis();
    status_led.set(status::led_is_on(source, now));
    heartbeat_led.set(status::heartbeat_is_on(now));
    cortex_m::asm::wfi();
}
```

**`drone_firmware/src/fault.rs`**. Import `Led` and use `Led::status()` in place of `StatusLed::new()`.

**What stops someone from creating the same LED twice?** Nothing does. Here it is harmless, because each write changes only its own pin, in a single step. For hardware that two owners could really confuse, such as a data transfer in progress, we'll use Rust's ownership rules to make a second copy impossible.

</details>

---

## Further reading

- *Feedback Systems*, Åström and Murray: second-order systems and PI control, in much more depth than section 4.
- *The Art of Electronics*, Horowitz and Hill: oscillators and phase-locked loops from a circuit designer's point of view.
- *Mastering STM32*, Noviello: the clock tree and timers on this family of chips, in C.
- [AN2867](https://www.st.com/resource/en/application_note/an2867-oscillator-design-guide-for-stm32-microcontrollers-stmicroelectronics.pdf), ST: how to design the crystal circuit in full.
