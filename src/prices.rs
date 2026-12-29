//! The price table: every provider and model the calculator knows, in USD per 1M tokens.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Model {
    /// The provider's real API id. Long-context prices are separate entries, listed right after
    /// their base model, with the threshold as a suffix: `gpt-5.5-272k` for prompts over 272,000.
    pub id: &'static str,
    pub input: f64,
    pub output: f64,
}

const fn model(id: &'static str, input: f64, output: f64) -> Model {
    Model { id, input, output }
}

/// Provider keys with their models, newest or flagship first.
const PRICES: &[(&str, &[Model])] = &[
    ("openai", OPENAI),
    ("google", GOOGLE),
    ("perplexity", PERPLEXITY),
    ("groq", GROQ),
    ("anthropic", ANTHROPIC),
];

const OPENAI: &[Model] = &[
    model("gpt-6.3-astra", 8.0, 40.0),
    model("gpt-6.3-astra-272k", 16.0, 60.0),
    model("gpt-6.2-astra", 8.0, 40.0),
    model("gpt-6.2-astra-272k", 16.0, 60.0),
    model("gpt-6.2-sol", 2.0, 10.0),
    model("gpt-6.2-sol-272k", 4.0, 15.0),
    model("gpt-6-astra", 10.0, 50.0),
    model("gpt-6-astra-272k", 20.0, 75.0),
    model("gpt-6.1-sol", 2.0, 10.0),
    model("gpt-6.1-sol-272k", 4.0, 15.0),
    model("gpt-6.1-terra", 1.0, 5.0),
    model("gpt-6.1-terra-272k", 2.0, 7.5),
    model("gpt-6-sol", 2.0, 10.0),
    model("gpt-6-sol-272k", 4.0, 15.0),
    model("gpt-6-luna", 0.1, 0.5),
    model("gpt-6-luna-272k", 0.2, 0.75),
    model("gpt-5.6-sol", 5.0, 30.0),
    model("gpt-5.6-sol-272k", 10.0, 45.0),
    model("gpt-5.6-terra", 2.0, 12.0),
    model("gpt-5.6-terra-272k", 4.0, 18.0),
    model("gpt-5.6-luna", 0.2, 1.2),
    model("gpt-5.6-luna-272k", 0.4, 1.8),
    model("gpt-5.5", 5.0, 30.0),
    model("gpt-5.5-272k", 10.0, 45.0),
    model("gpt-5.5-pro", 30.0, 180.0),
    model("gpt-5.5-pro-272k", 60.0, 270.0),
    model("gpt-5.4", 2.5, 15.0),
    model("gpt-5.4-272k", 5.0, 22.5),
    model("gpt-5.4-pro", 30.0, 180.0),
    model("gpt-5.4-pro-272k", 60.0, 270.0),
    model("gpt-5.4-mini", 0.75, 4.5),
    model("gpt-5.4-nano", 0.2, 1.25),
    model("gpt-5.3-codex", 1.75, 14.0),
    model("gpt-5.2", 1.75, 14.0),
    model("gpt-5.2-pro", 21.0, 168.0),
    model("gpt-5.1", 1.25, 10.0),
    model("gpt-4.1", 2.0, 8.0),
    model("gpt-4.1-mini", 0.4, 1.6),
    model("gpt-4o", 2.5, 10.0),
    model("gpt-4o-mini", 0.15, 0.6),
];

const GOOGLE: &[Model] = &[
    model("gemini-4-carbon", 4.0, 20.0),
    model("gemini-4-neon", 3.0, 15.0),
    model("gemini-helium", 1.5, 7.5),
    model("gemini-4-hydrogen", 1.5, 7.5),
    model("gemini-3.8-flash", 0.75, 3.75),
    model("gemini-3.6-flash", 0.75, 3.75),
    model("gemini-3.5-flash-lite", 0.3, 2.5),
    model("gemini-3.1-pro-preview", 2.0, 12.0),
    model("gemini-3.1-pro-preview-200k", 4.0, 18.0),
    model("gemini-3.1-flash-lite", 0.25, 1.5),
    model("gemini-3-flash-preview", 0.5, 3.0),
    model("gemini-2.5-flash-lite", 0.1, 0.4),
];

const PERPLEXITY: &[Model] = &[
    model("perplexity/hydra-1-flash", 0.15, 0.5),
    model("perplexity/sonar", 0.25, 2.5),
    model("perplexity/kimi-k3", 3.0, 15.0),
    model("perplexity/glm-5.3", 1.4, 4.4),
    model("perplexity/glm-5.3-flash", 0.15, 0.5),
    model("perplexity/deepseek-v4-pro-0813", 1.32, 3.96),
    model("perplexity/nemotron-3.5-super-120b-a12b", 0.2, 0.5),
    model("sonar", 1.0, 1.0),
    model("sonar-pro", 3.0, 15.0),
    model("sonar-reasoning-pro", 2.0, 8.0),
    model("sonar-deep-research", 2.0, 8.0),
];

const GROQ: &[Model] = &[
    model("openai/gpt-oss-120b", 0.33, 0.71),
    model("openai/gpt-oss-20b", 0.17, 0.36),
];

const ANTHROPIC: &[Model] = &[
    model("claude-fable-5-2", 8.0, 40.0),
    model("claude-fable-5-1", 10.0, 50.0),
    model("claude-fable-5", 10.0, 50.0),
    model("claude-opus-5-6", 4.0, 20.0),
    model("claude-opus-5-5", 4.0, 20.0),
    model("claude-opus-5", 5.0, 25.0),
    model("claude-opus-4-8", 5.0, 25.0),
    model("claude-opus-4-7", 5.0, 25.0),
    model("claude-opus-4-6", 5.0, 25.0),
    model("claude-opus-4-5", 5.0, 25.0),
    model("claude-sonnet-5-6", 2.0, 10.0),
    model("claude-sonnet-5-5", 2.0, 10.0),
    model("claude-sonnet-5", 2.0, 10.0),
    model("claude-sonnet-4-6", 3.0, 15.0),
    model("claude-haiku-5-5", 0.1, 0.5),
    model("claude-haiku-5-5-100k", 0.5, 2.5),
    model("claude-haiku-4-5", 1.0, 5.0),
];

impl Model {
    /// `gpt-5.5-272k` -> `("gpt-5.5", 272_000)`. `None` for ids without a tier suffix.
    fn split_tier(&self) -> Option<(&'static str, u64)> {
        let (base, suffix) = self.id.rsplit_once('-')?;
        let thousands: u64 = suffix.strip_suffix('k')?.parse().ok()?;
        Some((base, thousands * 1000))
    }

    /// The model a long-context entry belongs to, or its own id.
    pub fn base_id(&self) -> &'static str {
        self.split_tier().map_or(self.id, |(base, _)| base)
    }

    /// Long-context entries only: the price applies to prompts with more tokens than this.
    pub fn long_context_threshold(&self) -> Option<u64> {
        self.split_tier().map(|(_, threshold)| threshold)
    }
}

pub fn providers() -> impl Iterator<Item = &'static str> {
    PRICES.iter().map(|(provider, _)| *provider)
}

/// `None` when the provider is not in the table.
pub fn provider_models(provider: &str) -> Option<&'static [Model]> {
    PRICES
        .iter()
        .find(|(key, _)| *key == provider)
        .map(|(_, models)| *models)
}

/// `None` when the provider or the model is not in the table.
pub fn find_model(provider: &str, id: &str) -> Option<&'static Model> {
    provider_models(provider)?.iter().find(|m| m.id == id)
}

/// The entry a prompt of this size is billed at: the long-context one when the prompt is over
/// its threshold, the base model otherwise. `None` when the model is not in the table.
pub fn model_for_prompt(provider: &str, id: &str, prompt_tokens: u64) -> Option<&'static Model> {
    let base = find_model(provider, id)?.base_id();
    provider_models(provider)?
        .iter()
        .find(|m| {
            m.base_id() == base
                && m.long_context_threshold()
                    .is_some_and(|t| prompt_tokens > t)
        })
        .or_else(|| find_model(provider, base))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_models() -> impl Iterator<Item = (&'static str, &'static Model)> {
        PRICES
            .iter()
            .flat_map(|(provider, models)| models.iter().map(move |m| (*provider, m)))
    }

    #[test]
    fn test_ids_are_unique() {
        for (provider, m) in all_models() {
            let count = all_models()
                .filter(|(p, other)| *p == provider && other.id == m.id)
                .count();
            assert_eq!(count, 1, "{provider}/{} is listed twice", m.id);
        }
    }

    #[test]
    fn test_every_model_has_a_price() {
        for (provider, m) in all_models() {
            assert!(m.input > 0.0 && m.output > 0.0, "{provider}/{}", m.id);
        }
    }

    #[test]
    fn test_long_context_entries_follow_their_base_model() {
        // Also fails if a provider names a real model like `some-model-32k`: that id would need
        // its own rule, because the suffix is read as a long-context price
        for (_, models) in PRICES {
            for (i, m) in models.iter().enumerate() {
                if m.long_context_threshold().is_some() {
                    assert!(
                        i > 0 && models[i - 1].id == m.base_id(),
                        "{} must come right after its base",
                        m.id
                    );
                }
            }
        }
    }

    #[test]
    fn test_find_model() {
        assert_eq!(
            find_model("anthropic", "claude-opus-5-6"),
            Some(&model("claude-opus-5-6", 4.0, 20.0))
        );
        assert_eq!(
            find_model("groq", "openai/gpt-oss-120b"),
            Some(&model("openai/gpt-oss-120b", 0.33, 0.71))
        );
    }

    #[test]
    fn test_find_model_rejects_unknown() {
        assert_eq!(find_model("openai", "gpt-typo"), None);
        assert_eq!(find_model("unknown", "gpt-4o"), None);
        assert_eq!(find_model("Anthropic", "claude-opus-5-6"), None);
        // A model id from another provider is not accepted either
        assert_eq!(find_model("openai", "claude-opus-5-6"), None);
    }

    #[test]
    fn test_tier_suffix() {
        let long = find_model("openai", "gpt-5.5-272k").unwrap();
        assert_eq!(
            (long.base_id(), long.long_context_threshold()),
            ("gpt-5.5", Some(272_000))
        );
        // Endings that only look like a tier suffix
        for (provider, id) in [
            ("perplexity", "perplexity/kimi-k3"),
            ("groq", "openai/gpt-oss-120b"),
        ] {
            let m = find_model(provider, id).unwrap();
            assert_eq!((m.base_id(), m.long_context_threshold()), (id, None));
        }
    }

    #[test]
    fn test_model_for_prompt_picks_the_tier() {
        let priced = |provider, id, tokens| model_for_prompt(provider, id, tokens).map(|m| m.id);
        // Only prompts over the threshold are billed at the long-context price
        assert_eq!(priced("openai", "gpt-5.5", 272_000), Some("gpt-5.5"));
        assert_eq!(priced("openai", "gpt-5.5", 272_001), Some("gpt-5.5-272k"));
        assert_eq!(priced("openai", "gpt-5.5-272k", 1000), Some("gpt-5.5"));
        assert_eq!(
            priced("anthropic", "claude-haiku-5-5", 100_001),
            Some("claude-haiku-5-5-100k")
        );
        // No long-context entry
        assert_eq!(
            priced("openai", "gpt-5.4-mini", 1_000_000),
            Some("gpt-5.4-mini")
        );
        assert_eq!(priced("openai", "gpt-typo", 1), None);
    }
}
