//! The arithmetic of the PLL (phase-locked loop), which turns a slow, accurate clock into a fast one.
//!
//! ```text
//! input ──(÷ m)──► reference ──(× n)──► VCO ──(÷ r)──► system clock
//! ```

/// Dividers and multiplier for the main PLL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pll {
    pub input_hz: u32,
    pub m: u32,
    pub n: u32,
    pub r: u32,
}

impl Pll {
    pub const fn reference_hz(&self) -> u32 {
        self.input_hz / self.m
    }

    pub const fn vco_hz(&self) -> u32 {
        self.reference_hz() * self.n
    }

    pub const fn sysclk_hz(&self) -> u32 {
        self.vco_hz() / self.r
    }

    /// Checks the settings against the limits in RM0440 (RCC_PLLCFGR) and datasheet table 46.
    ///
    /// This is a `const fn`, like `constexpr` in C++, so the firmware checks its settings
    /// while compiling. A bad clock setting never reaches the chip.
    pub const fn is_valid(&self) -> bool {
        // Range checks come first, so the divisions below can never divide by zero.
        if self.m < 1 || self.m > 16 || self.n < 8 || self.n > 127 {
            return false;
        }
        if !matches!(self.r, 2 | 4 | 6 | 8) || self.input_hz > 48_000_000 {
            return false;
        }
        // The VCO frequency is worked out in u64: 48 MHz x 127 does not fit in a u32.
        let vco = self.reference_hz() as u64 * self.n as u64;
        self.reference_hz() >= 2_660_000
            && self.reference_hz() <= 8_000_000
            && vco >= 96_000_000
            && vco <= 344_000_000
            && vco / self.r as u64 <= 170_000_000
    }
}

#[cfg(test)]
mod tests {
    use super::Pll;

    const CRYSTAL: Pll = Pll { input_hz: 8_000_000, m: 2, n: 85, r: 2 };

    #[test]
    fn crystal_reaches_170_mhz() {
        assert!(CRYSTAL.is_valid());
        assert_eq!(CRYSTAL.reference_hz(), 4_000_000);
        assert_eq!(CRYSTAL.vco_hz(), 340_000_000);
        assert_eq!(CRYSTAL.sysclk_hz(), 170_000_000);
    }

    #[test]
    fn rejects_settings_outside_the_limits() {
        assert!(!Pll { m: 0, ..CRYSTAL }.is_valid());
        assert!(!Pll { m: 4, ..CRYSTAL }.is_valid(), "2 MHz reference is too slow");
        assert!(!Pll { n: 87, ..CRYSTAL }.is_valid(), "348 MHz VCO is too fast");
        assert!(!Pll { n: 20, ..CRYSTAL }.is_valid(), "80 MHz VCO is too slow");
        assert!(!Pll { r: 3, ..CRYSTAL }.is_valid());
        assert!(!Pll { input_hz: 48_000_000, m: 6, n: 127, r: 2 }.is_valid());
    }
}
