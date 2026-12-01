//! What the host's API responses cost at list rates, with no I/O.
//!
//! Host transcripts carry tokens but no cost, so the host prices them here. Claude rates are
//! fitted to Claude Code's per-model `costUSD` (five token kinds, with the 5-minute cache write at
//! 1.25 times the input rate); Gemini 4 rates are the standard API tier per million tokens
//! (implicit caching, no separate cache write charge). Reasoning-effort suffixes (`-low`,
//! `-medium`, `-high`, `-xhigh`, `-max`) are stripped before lookup so Antigravity slugs map to
//! their base model's rates.
//!
//! A model missing from `RATES` is not priced: its rows keep their tokens and a null cost until
//! a rate is added and `host import --reprice` fills them. So is a response not at the
//! standard speed (fast mode). Adding a model is one line in `RATES` and one in its test.

/// The speed of a response priced at `RATES`.
pub const STANDARD_SPEED: &str = "standard";
/// Thousandths of a dollar per million tokens, times the tokens, per dollar.
const NANODOLLARS: f64 = 1e9;
/// 2^32, to put the high half of a count back in place.
const TWO_TO_THE_32: f64 = 4_294_967_296.0;
/// Reasoning effort suffixes appended to model IDs by Antigravity.
const EFFORT_SUFFIXES: &[&str] = &["-low", "-medium", "-high", "-xhigh", "-max"];

/// The rates by canonical model ID.
const RATES: &[(&str, Rates)] = &[
    ("claude-opus-5-5", rates(4_000, 20_000, 200, 8_000)),
    ("claude-sonnet-5-5", rates(2_000, 10_000, 100, 4_000)),
    ("claude-haiku-5-5", rates(100, 500, 10, 200)),
    ("claude-fable-5-2", rates(8_000, 40_000, 200, 16_000)),
    ("gemini-4-hydrogen", gemini_rates(1_500, 7_500, 75)),
    ("gemini-4-neon", gemini_rates(3_000, 15_000, 150)),
    ("gemini-4-carbon", gemini_rates(4_000, 20_000, 200)),
];

/// The rates of one model, in thousandths of a US dollar per million tokens, so every rate and
/// every cost is a whole number until the last division.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rates {
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write_5m: u64,
    cache_write_1h: u64,
}

/// The tokens of one API response, by kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tokens {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write_5m: u64,
    pub cache_write_1h: u64,
}

/// A Claude model's rates from its input, output, cache read and one-hour cache write rates; the
/// 5-minute write is 1.25 times input.
const fn rates(input: u64, output: u64, cache_read: u64, cache_write_1h: u64) -> Rates {
    Rates {
        input,
        output,
        cache_read,
        cache_write_5m: input * 5 / 4,
        cache_write_1h,
    }
}

/// A Gemini model's rates: input, output (thinking tokens included) and cached input, with no
/// separate cache write charge.
const fn gemini_rates(input: u64, output: u64, cache_read: u64) -> Rates {
    Rates {
        input,
        output,
        cache_read,
        cache_write_5m: 0,
        cache_write_1h: 0,
    }
}

/// `model` with any trailing reasoning-effort suffix removed.
fn canonical(model: &str) -> &str {
    EFFORT_SUFFIXES
        .iter()
        .find_map(|suffix| model.strip_suffix(suffix))
        .unwrap_or(model)
}

/// What `tokens` cost on `model` at `speed`, in US dollars; `None` when the model has no rate
/// or the speed is not standard.
pub fn cost(model: &str, speed: &str, tokens: &Tokens) -> Option<f64> {
    if speed != STANDARD_SPEED {
        return None;
    }
    let normalized = canonical(model);
    let (_, rates) = RATES
        .iter()
        .find(|(id, _)| *id == model || *id == normalized)?;
    let nanodollars = [
        (tokens.input, rates.input),
        (tokens.output, rates.output),
        (tokens.cache_read, rates.cache_read),
        (tokens.cache_write_5m, rates.cache_write_5m),
        (tokens.cache_write_1h, rates.cache_write_1h),
    ]
    .iter()
    .try_fold(0_u128, |sum, (count, rate)| {
        sum.checked_add(u128::from(*count) * u128::from(*rate))
    })?;
    // Whole numbers up to 2^53 (about nine million dollars) are exact in an f64; u64 has no
    // lossless conversion, so it goes in two 32-bit halves.
    let nanodollars = u64::try_from(nanodollars).ok()?;
    let high = u32::try_from(nanodollars >> 32).ok()?;
    let low = u32::try_from(nanodollars & u64::from(u32::MAX)).ok()?;
    Some((f64::from(high) * TWO_TO_THE_32 + f64::from(low)) / NANODOLLARS)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(input: u64, output: u64, cache_read: u64, five_minute: u64, one_hour: u64) -> Tokens {
        Tokens {
            input,
            output,
            cache_read,
            cache_write_5m: five_minute,
            cache_write_1h: one_hour,
        }
    }

    #[test]
    fn the_measured_opus_figure_is_reproduced() {
        let used = tokens(56, 18_340, 1_476_182, 0, 85_432);
        assert_eq!(
            cost("claude-opus-5-5", STANDARD_SPEED, &used),
            Some(1.345_716_4)
        );
        assert_eq!(
            cost("claude-opus-5-5-high", STANDARD_SPEED, &used),
            Some(1.345_716_4)
        );
    }

    #[test]
    fn gemini_four_models_are_priced_with_or_without_effort_suffixes() {
        let used = tokens(1_000_000, 100_000, 1_000_000, 0, 0);
        // Hydrogen: $1.50 + $0.75 + $0.075 = $2.325
        assert_eq!(
            cost("gemini-4-hydrogen-low", STANDARD_SPEED, &used),
            Some(2.325)
        );
        // Neon: $3.00 + $1.50 + $0.15 = $4.65
        assert_eq!(
            cost("gemini-4-neon-high", STANDARD_SPEED, &used),
            Some(4.65)
        );
        assert_eq!(
            cost("gemini-4-neon-xhigh", STANDARD_SPEED, &used),
            Some(4.65)
        );
        // Carbon: $4.00 + $2.00 + $0.20 = $6.20
        assert_eq!(
            cost("gemini-4-carbon-medium", STANDARD_SPEED, &used),
            Some(6.2)
        );
        assert_eq!(cost("gemini-4-carbon", STANDARD_SPEED, &used), Some(6.2));
    }

    #[test]
    fn an_unknown_model_and_fast_mode_are_not_priced() {
        let used = tokens(1, 1, 1, 1, 1);
        assert_eq!(cost("claude-opus-9-9", STANDARD_SPEED, &used), None);
        assert_eq!(cost("gemini-4-argon-high", STANDARD_SPEED, &used), None);
        assert_eq!(cost("claude-opus-5-5", "fast", &used), None);
        assert!(cost("claude-opus-5-5", STANDARD_SPEED, &used).is_some());
    }
}
