"""Draws the figures for lesson 1. Needs matplotlib, numpy and schemdraw.

Run from this folder: python lesson_01.py
"""
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np
import schemdraw
import schemdraw.elements as e
import schemdraw.logic as logic

OUT = "lesson-01/"
INK, MUTED, GRID, BLUE, ORANGE = "#191919", "#666666", "#e4e4e4", "#257de0", "#f47230"
plt.rcParams.update({
    "font.family": "DejaVu Sans", "font.size": 11, "svg.hashsalt": "lesson-01",
    "axes.edgecolor": MUTED, "axes.labelcolor": MUTED, "text.color": INK,
    "xtick.color": MUTED, "ytick.color": MUTED, "figure.facecolor": "white",
    "axes.spines.top": False, "axes.spines.right": False,
})

# The example crystal used all through the lesson.
LM, CM, RM, C0, CL = 19.8157e-3, 0.02e-12, 30.0, 5e-12, 10e-12
FS = 1 / (2 * np.pi * np.sqrt(LM * CM))
FP = FS * np.sqrt(1 + CM / C0)


def save(fig, name):
    fig.savefig(OUT + name, bbox_inches="tight", metadata={"Date": None})
    plt.close(fig)


def crystal_model():
    with schemdraw.Drawing(file=OUT + "crystal-model.svg", show=False) as d:
        d.config(fontsize=13, color=INK, bgcolor="white", unit=2.6)
        d += e.Dot(open=True).label("A", "left")
        d += e.Line().right().length(0.8)
        d += (left := e.Dot())
        d.push()
        d += e.Line().up().length(1.1)
        d += e.Inductor2().right().label("$L_m$\n19.8 mH")
        d += e.Capacitor().right().label("$C_m$\n0.02 pF")
        d += e.Resistor().right().label("$R_m$\n30 Ω")
        d += e.Line().down().length(1.1)
        d += (right := e.Dot())
        d += e.Line().right().length(0.8)
        d += e.Dot(open=True).label("B", "right")
        d.pop()
        d += e.Line().down().length(1.1)
        d += e.Line().right().length(2.6)
        d += e.Capacitor().right().label("$C_0$\n5 pF", "bottom")
        d += e.Line().right().length(2.6)
        d += e.Line().up().length(1.1)


def pierce():
    with schemdraw.Drawing(file=OUT + "pierce.svg", show=False) as d:
        d.config(fontsize=13, color=INK, bgcolor="white", unit=2.4)
        d += (a := e.Dot().label("OSC_IN", "left"))
        d.push()
        d += e.Line().right().length(3)
        d += e.Crystal().right().label("crystal", "top")
        d += e.Line().right().length(3)
        d += (b := e.Dot().label("OSC_OUT", "right"))
        d += e.Capacitor().down().label("$C_2$", "bottom")
        d += e.Ground()
        d.pop()
        d.push()
        d += e.Capacitor().down().label("$C_1$", "top")
        d += e.Ground()
        d.pop()
        d += e.Line().up().length(2)
        d += (c := e.Dot())
        d.push()
        d += e.Line().right().length(3)
        d += logic.Not().right().label("inverting amplifier", "top", ofst=0.25)
        d += e.Line().right().tox(b.center)
        d += (f := e.Dot())
        d += e.Line().down().toy(b.center)
        d.pop()
        d += e.Line().up().length(1.7)
        d += e.Line().right().length(3)
        d += e.Resistor().right().label("$R_F$, 200 kΩ")
        d += e.Line().right().tox(b.center)
        d += e.Line().down().toy(f.center)


def reactance():
    f = np.linspace(7.990e6, 8.0190e6, 6000)
    w = 2 * np.pi * f
    xs = w * LM - 1 / (w * CM)
    xc0 = -1 / (w * C0)
    x = xs * xc0 / (xs + xc0) / 1000
    x[np.abs(x) > 40] = np.nan
    f_mhz = f / 1e6
    need = 1 / (2 * np.pi * 8e6 * CL) / 1000

    fig, ax = plt.subplots(figsize=(7.6, 4.2))
    ax.axvspan(FS / 1e6, FP / 1e6, color=BLUE, alpha=0.08, lw=0)
    ax.axhline(0, color=MUTED, lw=1)
    ax.axhline(need, color=ORANGE, lw=1.5, ls="--")
    ax.plot(f_mhz, x, color=BLUE, lw=2)
    ax.plot([8.0], [need], "o", color=INK, ms=8, mec="white", mew=2, zorder=5)
    ax.annotate("oscillates here:\n8.000 MHz", (8.0, need), (8.0012, -6.5), color=INK,
                arrowprops=dict(arrowstyle="-", color=MUTED, lw=1))
    ax.text(8.0188, need + 0.6, f"a 10 pF load needs +{need:.2f} kΩ", color=INK, fontsize=10, ha="right")
    ax.text((FS + FP) / 2e6, 14, "acts like an\ninductor", ha="center", color=INK)
    ax.text(7.9902, 14, "acts like a\ncapacitor", color=INK)
    ax.text(8.0188, 14, "acts like a\ncapacitor", ha="right", color=INK)
    ax.set_xticks([7.990, 7.995, 8.000, 8.005, 8.010, 8.015],
                  ["7.990", "7.995", "8.000", "8.005", "8.010", "8.015"])
    ax.text(FS / 1e6, 21, "$f_s$", ha="center", color=INK)
    ax.text(FP / 1e6, 21, "$f_p$", ha="center", color=INK)
    ax.set(ylim=(-20, 20), xlabel="Frequency (MHz)", ylabel="Reactance (kΩ)", xlim=(7.990, 8.019))
    save(fig, "reactance.svg")


def dividers():
    n = 12
    t = np.arange(0, 2 * n + 1) / 2
    vco = np.array([1 - i % 2 for i in range(2 * n + 1)])
    by2 = np.array([1 if (i // 2) % 2 == 0 else 0 for i in range(2 * n + 1)])
    by3 = np.array([1 if (i // 2) % 3 == 0 else 0 for i in range(2 * n + 1)])
    by6 = np.array([1 if (i // 2) % 6 < 3 else 0 for i in range(2 * n + 1)])
    rows = [("VCO", vco, ""), ("÷ 2", by2, "high 1/2"), ("÷ 3", by3, "high 1/3"),
            ("÷ 3, then ÷ 2", by6, "high 1/2")]
    fig, ax = plt.subplots(figsize=(7.6, 3.4))
    for k in range(n + 1):
        ax.axvline(k, color=GRID, lw=1, zorder=0)
    for r, (name, y, duty) in enumerate(rows):
        base = -1.6 * r
        ax.step(t, base + y, where="post", color=ORANGE if "1/3" in duty else BLUE, lw=2)
        ax.text(-0.3, base + 0.5, name, ha="right", va="center", color=INK)
        ax.text(n + 0.3, base + 0.5, duty, va="center", color=INK)
    ax.set(xlim=(0, n), ylim=(-5.1, 1.3), yticks=[], xlabel="Time (VCO cycles)")
    ax.spines["left"].set_visible(False)
    save(fig, "dividers.svg")


def pll_lock():
    target, start, wn = 340.0, 200.0, 2 * np.pi * 60e3
    t = np.linspace(0, 40e-6, 1500)
    fig, axes = plt.subplots(1, 3, figsize=(9.2, 3.1), sharey=True)
    for ax, z in zip(axes, (0.0, 0.2, 0.7)):
        wd = wn * np.sqrt(1 - z * z)
        shape = np.exp(-z * wn * t) * (np.cos(wd * t) - z / np.sqrt(1 - z * z) * np.sin(wd * t))
        ax.axhline(target, color=MUTED, lw=1, ls="--")
        ax.plot(t * 1e6, target - (target - start) * shape, color=BLUE, lw=2)
        ax.set_title(f"ζ = {z:g}", loc="left", fontsize=11, color=INK)
        ax.set(xlabel="Time (µs)", xlim=(0, 40), ylim=(180, 540))
        ax.grid(axis="y", color=GRID, lw=1)
        ax.set_axisbelow(True)
    axes[0].set_ylabel("VCO frequency (MHz)")
    axes[0].text(39.5, 520, "target 340 MHz (dashed)", ha="right", va="center", fontsize=9, color=MUTED)
    fig.tight_layout()
    save(fig, "pll-lock.svg")


if __name__ == "__main__":
    crystal_model()
    pierce()
    reactance()
    dividers()
    pll_lock()
