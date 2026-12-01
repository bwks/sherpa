//! The models agents run on: the aliases a task may name instead of a full ID, mapped to the
//! current IDs here and nowhere else.

use anyhow::{Result, ensure};

/// The current ID of each model family.
const OPUS: &str = "claude-opus-5-5";
const SONNET: &str = "claude-sonnet-5-5";
const HAIKU: &str = "claude-haiku-5-5";
const NEON: &str = "gemini-4-neon-high";
const CARBON: &str = "gemini-4-carbon-high";
const HYDROGEN: &str = "gemini-4-hydrogen-high";
/// The model guests run on unless a task or `--model` says otherwise.
pub const DEFAULT_MODEL: &str = OPUS;
/// What a full model ID starts with.
const ID_PREFIXES: &[&str] = &["claude-", "gemini-"];
/// The longest model ID, in characters.
const MAX_ID: usize = 64;

/// The full model ID for `name`: an alias (`opus`, `sonnet`, `haiku`, `neon`, `carbon`,
/// `hydrogen`) becomes its current ID, and a full ID such as `claude-sonnet-5-5` or
/// `gemini-4-neon-high` is kept as it is.
///
/// # Errors
///
/// Fails when `name` is neither an alias nor a full ID: `claude-` or `gemini-` followed by
/// lowercase letters, digits, hyphens and dots, 64 characters at most.
pub fn model_id(name: &str) -> Result<String> {
    let id = match name {
        "opus" => OPUS,
        "sonnet" => SONNET,
        "haiku" => HAIKU,
        "neon" => NEON,
        "carbon" => CARBON,
        "hydrogen" => HYDROGEN,
        _ => name,
    };
    let valid_prefix = ID_PREFIXES
        .iter()
        .any(|prefix| id.starts_with(prefix) && id.len() > prefix.len());
    ensure!(
        valid_prefix
            && id.len() <= MAX_ID
            && id.chars().all(|character| character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == '-'
                || character == '.'),
        "Model '{name}' must be opus, sonnet, haiku, neon, carbon, hydrogen or a full ID such as \
         {SONNET} or {NEON}"
    );
    Ok(id.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_ids_and_aliases_are_accepted() {
        for id in [
            "claude-sonnet-5-5",
            "claude-haiku-5-5",
            "claude-opus-5-5",
            "claude-opus-5-5-high",
            "gemini-4-neon-high",
            "gemini-4-carbon-medium",
            "gemini-4-hydrogen-low",
        ] {
            assert_eq!(model_id(id).unwrap(), id);
        }
        assert_eq!(model_id("opus").unwrap(), OPUS);
        assert_eq!(model_id("sonnet").unwrap(), SONNET);
        assert_eq!(model_id("haiku").unwrap(), HAIKU);
        assert_eq!(model_id("neon").unwrap(), NEON);
        assert_eq!(model_id("carbon").unwrap(), CARBON);
        assert_eq!(model_id("hydrogen").unwrap(), HYDROGEN);
    }

    #[test]
    fn other_names_are_refused() {
        for name in [
            "",
            "Opus",
            "gpt-5",
            "claude-",
            "gemini-",
            "claude-opus 5",
            "--resume",
            "claude-opus-5-5;rm",
            &format!("claude-{}", "a".repeat(64)),
        ] {
            assert!(model_id(name).is_err(), "{name}");
        }
    }
}
