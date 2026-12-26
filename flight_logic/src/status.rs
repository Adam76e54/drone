//! What the status LED says. With no debugger, this light is our only instrument.

/// Which clock the chip ended up running from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockSource {
    /// The board's 8 MHz crystal, as intended.
    Crystal,
    /// The chip's own 16 MHz oscillator, because the crystal did not start.
    Internal,
}

/// Should the status LED be lit at this moment?
///
/// - `Crystal`: one even blink a second, half a second on and half off.
/// - `Internal`: two short flashes each second.
pub const fn led_is_on(source: ClockSource, now_ms: u32) -> bool {
    let phase = now_ms % 1000;
    match source {
        ClockSource::Crystal => phase < 500,
        ClockSource::Internal => phase < 100 || (phase >= 200 && phase < 300),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Counts how many times the LED switches on during ten seconds.
    fn flashes_in_ten_seconds(source: ClockSource) -> usize {
        (0..10_000u32)
            .filter(|&t| led_is_on(source, t) && (t == 0 || !led_is_on(source, t - 1)))
            .count()
    }

    #[test]
    fn crystal_blinks_once_a_second() {
        assert_eq!(flashes_in_ten_seconds(ClockSource::Crystal), 10);
        assert_eq!((0..1000).filter(|&t| led_is_on(ClockSource::Crystal, t)).count(), 500);
    }

    #[test]
    fn internal_flashes_twice_a_second() {
        assert_eq!(flashes_in_ten_seconds(ClockSource::Internal), 20);
    }
}
