pub fn get_google_model_prices(model: &str) -> (f64, f64) {
    match model {
        "gemini-4-carbon" => (4.0, 20.0),
        "gemini-4-neon" => (3.0, 15.0),
        "gemini-4-hydrogen" => (1.5, 7.5),
        "gemini-3.8-flash" => (0.75, 3.75),
        "gemini-3.6-flash" => (0.75, 3.75),
        "gemini-3.5-flash-lite" => (0.3, 2.5),
        "gemini-3.1-pro-preview" => (2.0, 12.0),
        "gemini-3.1-pro-preview-200k" => (4.0, 18.0),
        "gemini-3.1-flash-lite" => (0.25, 1.5),
        "gemini-3-flash-preview" => (0.5, 3.0),
        "gemini-2.5-flash-lite" => (0.1, 0.4),
        _ => (0.75, 3.75)
    }
}

pub fn get_perplexity_model_prices(model: &str) -> (f64, f64) {
    match model {
        "perplexity/hydra-1-flash" => (0.15, 0.5),
        "perplexity/sonar" => (0.25, 2.5),
        "perplexity/kimi-k3" => (3.0, 15.0),
        "perplexity/glm-5.3" => (1.4, 4.4),
        "perplexity/glm-5.3-flash" => (0.15, 0.5),
        "perplexity/deepseek-v4-pro-0813" => (1.32, 3.96),
        "perplexity/nemotron-3.5-super-120b-a12b" => (0.2, 0.5),
        "sonar" => (1.0, 1.0),
        "sonar-pro" => (3.0, 15.0),
        "sonar-reasoning-pro" => (2.0, 8.0),
        "sonar-deep-research" => (2.0, 8.0),
        _ => (1.0, 1.0)
    }
}

pub fn get_openai_model_prices(model: &str) -> (f64, f64) {
    match model {
        "gpt-6.3-astra" => (8.0, 40.0),
        "gpt-6.3-astra-272k" => (16.0, 60.0),
        "gpt-6.2-astra" => (8.0, 40.0),
        "gpt-6.2-astra-272k" => (16.0, 60.0),
        "gpt-6.2-sol" => (2.0, 10.0),
        "gpt-6.2-sol-272k" => (4.0, 15.0),
        "gpt-6-astra" => (10.0, 50.0),
        "gpt-6-astra-272k" => (20.0, 75.0),
        "gpt-6.1-sol" => (2.0, 10.0),
        "gpt-6.1-sol-272k" => (4.0, 15.0),
        "gpt-6.1-terra" => (1.0, 5.0),
        "gpt-6.1-terra-272k" => (2.0, 7.5),
        "gpt-6-sol" => (2.0, 10.0),
        "gpt-6-sol-272k" => (4.0, 15.0),
        "gpt-6-luna" => (0.1, 0.5),
        "gpt-6-luna-272k" => (0.2, 0.75),
        "gpt-5.6-sol" => (5.0, 30.0),
        "gpt-5.6-sol-272k" => (10.0, 45.0),
        "gpt-5.6-terra" => (2.0, 12.0),
        "gpt-5.6-terra-272k" => (4.0, 18.0),
        "gpt-5.6-luna" => (0.2, 1.2),
        "gpt-5.6-luna-272k" => (0.4, 1.8),
        "gpt-5.5" => (5.0, 30.0),
        "gpt-5.5-272k" => (10.0, 45.0),
        "gpt-5.5-pro" => (30.0, 180.0),
        "gpt-5.5-pro-272k" => (60.0, 270.0),
        "gpt-5.4" => (2.5, 15.0),
        "gpt-5.4-272k" => (5.0, 22.5),
        "gpt-5.4-pro" => (30.0, 180.0),
        "gpt-5.4-pro-272k" => (60.0, 270.0),
        "gpt-5.4-mini" => (0.75, 4.5),
        "gpt-5.4-nano" => (0.2, 1.25),
        "gpt-5.3-codex" => (1.75, 14.0),
        "gpt-5.2" => (1.75, 14.0),
        "gpt-5.2-pro" => (21.0, 168.0),
        "gpt-5.1" => (1.25, 10.0),
        "gpt-4.1" => (2.0, 8.0),
        "gpt-4.1-mini" => (0.4, 1.6),
        "gpt-4o" => (2.5, 10.0),
        "gpt-4o-mini" => (0.15, 0.6),
        _ => (2.0, 10.0)
    }
}

pub fn get_anthropic_model_prices(model: &str) -> (f64, f64) {
    match model {
        "claude-fable-5-2" => (8.0, 40.0),
        "claude-fable-5-1" => (10.0, 50.0),
        "claude-fable-5" => (10.0, 50.0),
        "claude-opus-5-6" => (4.0, 20.0),
        "claude-opus-5-5" => (4.0, 20.0),
        "claude-opus-5" => (5.0, 25.0),
        "claude-opus-4-8" => (5.0, 25.0),
        "claude-opus-4-7" => (5.0, 25.0),
        "claude-opus-4-6" => (5.0, 25.0),
        "claude-opus-4-5" => (5.0, 25.0),
        "claude-sonnet-5-6" => (2.0, 10.0),
        "claude-sonnet-5-5" => (2.0, 10.0),
        "claude-sonnet-5" => (2.0, 10.0),
        "claude-sonnet-4-6" => (3.0, 15.0),
        "claude-haiku-5-5" => (0.1, 0.5),
        "claude-haiku-5-5-100k" => (0.5, 2.5),
        "claude-haiku-4-5" => (1.0, 5.0),
        _ => (2.0, 10.0)
    }
}
pub fn get_groq_model_prices(model: &str) -> (f64, f64) {
    match model {
        "openai/gpt-oss-120b" => (0.33, 0.71),
        "openai/gpt-oss-20b" => (0.17, 0.36),
        _ => (0.17, 0.36)
    }
}

pub fn get_model_prices(provider: &str, model: &str) -> (f64, f64) {
    match provider {
        "openai" => get_openai_model_prices(model),
        "google" => get_google_model_prices(model),
        "perplexity" => get_perplexity_model_prices(model),
        "groq" => get_groq_model_prices(model),
        "anthropic" => get_anthropic_model_prices(model),
        _ => (0.002, 0.008)
    }
}

pub const PROVIDERS: [&str; 5] = ["openai", "google", "perplexity", "groq", "anthropic"];

pub fn is_known_provider(provider: &str) -> bool {
    PROVIDERS.contains(&provider)
}

/// Strict price lookup in USD per 1M tokens: `None` when the provider or the
/// model is not in the table, instead of the silent `_ =>` fallback price.
pub fn find_model_prices(provider: &str, model: &str) -> Option<(f64, f64)> {
    if get_provider_models(provider).iter().any(|m| *m == model) {
        Some(get_model_prices(provider, model))
    } else {
        None
    }
}

/// Splits a long-context id into its base id and token threshold:
/// `gpt-5.5-272k` -> `("gpt-5.5", 272_000)`. `None` for ids without a tier suffix.
fn split_tier(id: &str) -> Option<(&str, u64)> {
    let (base, suffix) = id.rsplit_once('-')?;
    let thousands: u64 = suffix.strip_suffix('k')?.parse().ok()?;
    Some((base, thousands.checked_mul(1000)?))
}

/// The base id of a listed model: itself, or the model a long-context entry belongs to.
/// `None` when the provider or the model is not in the table.
pub fn base_model(provider: &str, model: &str) -> Option<&'static str> {
    let models = get_provider_models(provider);
    let listed = *models.iter().find(|m| **m == model)?;
    let base = split_tier(listed).and_then(|(base, _)| models.iter().find(|m| **m == base));
    Some(base.copied().unwrap_or(listed))
}

/// The entry a prompt of this size is billed at: the long-context one when the prompt is over
/// its threshold, the base model otherwise. `None` when the model is not in the table.
pub fn model_for_prompt(provider: &str, model: &str, prompt_tokens: u64) -> Option<&'static str> {
    let base = base_model(provider, model)?;
    let tier = get_provider_models(provider)
        .into_iter()
        .filter_map(|id| split_tier(id).map(|(tier_base, threshold)| (id, tier_base, threshold)))
        .filter(|(_, tier_base, threshold)| *tier_base == base && prompt_tokens > *threshold)
        .max_by_key(|(_, _, threshold)| *threshold);
    Some(tier.map_or(base, |(id, _, _)| id))
}

pub fn get_provider_models(provider: &str) -> Vec<&'static str> {
    match provider {
        "openai" => vec![
            "gpt-6.3-astra",
            "gpt-6.3-astra-272k",
            "gpt-6.2-astra",
            "gpt-6.2-astra-272k",
            "gpt-6.2-sol",
            "gpt-6.2-sol-272k",
            "gpt-6-astra",
            "gpt-6-astra-272k",
            "gpt-6.1-sol",
            "gpt-6.1-sol-272k",
            "gpt-6.1-terra",
            "gpt-6.1-terra-272k",
            "gpt-6-sol",
            "gpt-6-sol-272k",
            "gpt-6-luna",
            "gpt-6-luna-272k",
            "gpt-5.6-sol",
            "gpt-5.6-sol-272k",
            "gpt-5.6-terra",
            "gpt-5.6-terra-272k",
            "gpt-5.6-luna",
            "gpt-5.6-luna-272k",
            "gpt-5.5",
            "gpt-5.5-272k",
            "gpt-5.5-pro",
            "gpt-5.5-pro-272k",
            "gpt-5.4",
            "gpt-5.4-272k",
            "gpt-5.4-pro",
            "gpt-5.4-pro-272k",
            "gpt-5.4-mini",
            "gpt-5.4-nano",
            "gpt-5.3-codex",
            "gpt-5.2",
            "gpt-5.2-pro",
            "gpt-5.1",
            "gpt-4.1",
            "gpt-4.1-mini",
            "gpt-4o",
            "gpt-4o-mini",
        ],
        "google" => vec![
            "gemini-4-carbon",
            "gemini-4-neon",
            "gemini-4-hydrogen",
            "gemini-3.8-flash",
            "gemini-3.6-flash",
            "gemini-3.5-flash-lite",
            "gemini-3.1-pro-preview",
            "gemini-3.1-pro-preview-200k",
            "gemini-3.1-flash-lite",
            "gemini-3-flash-preview",
            "gemini-2.5-flash-lite",
        ],
        "perplexity" => vec![
            "perplexity/hydra-1-flash",
            "perplexity/sonar",
            "perplexity/kimi-k3",
            "perplexity/glm-5.3",
            "perplexity/glm-5.3-flash",
            "perplexity/deepseek-v4-pro-0813",
            "perplexity/nemotron-3.5-super-120b-a12b",
            "sonar",
            "sonar-pro",
            "sonar-reasoning-pro",
            "sonar-deep-research",
        ],
        "anthropic" => vec![
            "claude-fable-5-2",
            "claude-fable-5-1",
            "claude-fable-5",
            "claude-opus-5-6",
            "claude-opus-5-5",
            "claude-opus-5",
            "claude-opus-4-8",
            "claude-opus-4-7",
            "claude-opus-4-6",
            "claude-opus-4-5",
            "claude-sonnet-5-6",
            "claude-sonnet-5-5",
            "claude-sonnet-5",
            "claude-sonnet-4-6",
            "claude-haiku-5-5",
            "claude-haiku-5-5-100k",
            "claude-haiku-4-5",
        ],
        "groq" => vec![
            "openai/gpt-oss-120b",
            "openai/gpt-oss-20b",
        ],
        _ => vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_every_listed_model_has_explicit_price() {
        // Models falling through to the `_` arm would silently get a default price
        for provider in PROVIDERS {
            let sentinel = get_model_prices(provider, "__unlisted_model__");
            for model in get_provider_models(provider) {
                let source = include_str!("prices.rs");
                assert!(
                    source.contains(&format!("\"{}\" => (", model)),
                    "{}/{} has no explicit price (would default to {:?})",
                    provider, model, sentinel
                );
            }
        }
    }

    #[test]
    fn test_listed_models_are_unique() {
        for provider in PROVIDERS {
            let models = get_provider_models(provider);
            let mut deduped = models.clone();
            deduped.sort();
            deduped.dedup();
            assert_eq!(models.len(), deduped.len(), "duplicate model in {}", provider);
        }
    }

    #[test]
    fn test_get_model_prices_unknown() {
        let (input_price, output_price) = get_model_prices("unknown", "unknown");
        assert_eq!(input_price, 0.002);
        assert_eq!(output_price, 0.008);
    }

    #[test]
    fn test_find_model_prices_known_model() {
        assert_eq!(find_model_prices("anthropic", "claude-opus-5-5"), Some((4.0, 20.0)));
        assert_eq!(find_model_prices("groq", "openai/gpt-oss-120b"), Some((0.33, 0.71)));
    }

    #[test]
    fn test_find_model_prices_rejects_unknown() {
        assert_eq!(find_model_prices("openai", "gpt-typo"), None);
        assert_eq!(find_model_prices("unknown", "gpt-4o"), None);
        // A model id from another provider is not accepted either
        assert_eq!(find_model_prices("openai", "claude-opus-5-5"), None);
    }

    #[test]
    fn test_is_known_provider() {
        assert!(is_known_provider("anthropic"));
        assert!(!is_known_provider("Anthropic"));
        assert!(!is_known_provider(""));
    }

    #[test]
    fn test_get_model_prices_gpt_6_astra() {
        assert_eq!(get_model_prices("openai", "gpt-6-astra"), (10.0, 50.0));
        assert_eq!(get_model_prices("openai", "gpt-6-astra-272k"), (20.0, 75.0));
    }

    #[test]
    fn test_get_model_prices_gpt_5_5() {
        assert_eq!(get_model_prices("openai", "gpt-5.5"), (5.0, 30.0));
        assert_eq!(get_model_prices("openai", "gpt-5.5-272k"), (10.0, 45.0));
    }

    #[test]
    fn test_get_model_prices_gpt_6_3_astra_and_5_6_sol() {
        assert_eq!(get_model_prices("openai", "gpt-6.3-astra"), (8.0, 40.0));
        assert_eq!(get_model_prices("openai", "gpt-6.3-astra-272k"), (16.0, 60.0));
        assert_eq!(get_model_prices("openai", "gpt-6.2-sol-272k"), (4.0, 15.0));
        assert_eq!(get_model_prices("openai", "gpt-5.6-sol"), (5.0, 30.0));
        assert_eq!(get_model_prices("openai", "gpt-5.6-sol-272k"), (10.0, 45.0));
    }

    #[test]
    fn test_get_model_prices_gpt_4o() {
        assert_eq!(get_model_prices("openai", "gpt-4o"), (2.5, 10.0));
        assert_eq!(get_model_prices("openai", "gpt-4o-mini"), (0.15, 0.6));
    }

    #[test]
    fn test_get_model_prices_gpt_6_1_terra() {
        assert_eq!(get_model_prices("openai", "gpt-6.1-terra"), (1.0, 5.0));
        assert_eq!(get_model_prices("openai", "gpt-6.1-terra-272k"), (2.0, 7.5));
    }

    #[test]
    fn test_get_model_prices_gpt_5_6_luna_and_5_5_pro_tiers() {
        assert_eq!(get_model_prices("openai", "gpt-5.6-luna"), (0.2, 1.2));
        assert_eq!(get_model_prices("openai", "gpt-5.6-luna-272k"), (0.4, 1.8));
        assert_eq!(get_model_prices("openai", "gpt-5.5-pro-272k"), (60.0, 270.0));
    }

    #[test]
    fn test_get_model_prices_gemini_4() {
        assert_eq!(get_model_prices("google", "gemini-4-carbon"), (4.0, 20.0));
        assert_eq!(get_model_prices("google", "gemini-4-neon"), (3.0, 15.0));
        assert_eq!(get_model_prices("google", "gemini-4-hydrogen"), (1.5, 7.5));
    }

    #[test]
    fn test_get_model_prices_perplexity_agent_api() {
        assert_eq!(get_model_prices("perplexity", "perplexity/hydra-1-flash"), (0.15, 0.5));
        assert_eq!(get_model_prices("perplexity", "perplexity/sonar"), (0.25, 2.5));
        assert_eq!(get_model_prices("perplexity", "perplexity/kimi-k3"), (3.0, 15.0));
        assert_eq!(get_model_prices("perplexity", "perplexity/deepseek-v4-pro-0813"), (1.32, 3.96));
    }

    #[test]
    fn test_get_model_prices_anthropic_fable_5_2() {
        assert_eq!(get_model_prices("anthropic", "claude-fable-5-2"), (8.0, 40.0));
    }

    #[test]
    fn test_get_model_prices_gemini_3_1_pro_preview() {
        assert_eq!(get_model_prices("google", "gemini-3.1-pro-preview"), (2.0, 12.0));
        assert_eq!(get_model_prices("google", "gemini-3.1-pro-preview-200k"), (4.0, 18.0));
    }

    #[test]
    fn test_get_model_prices_perplexity_sonar() {
        assert_eq!(get_model_prices("perplexity", "sonar"), (1.0, 1.0));
        assert_eq!(get_model_prices("perplexity", "sonar-pro"), (3.0, 15.0));
        assert_eq!(get_model_prices("perplexity", "sonar-reasoning-pro"), (2.0, 8.0));
        assert_eq!(get_model_prices("perplexity", "sonar-deep-research"), (2.0, 8.0));
    }

    #[test]
    fn test_get_model_prices_anthropic_opus() {
        assert_eq!(get_model_prices("anthropic", "claude-opus-5-6"), (4.0, 20.0));
        assert_eq!(get_model_prices("anthropic", "claude-opus-5-5"), (4.0, 20.0));
        assert_eq!(get_model_prices("anthropic", "claude-opus-4-6"), (5.0, 25.0));
    }

    #[test]
    fn test_get_model_prices_anthropic_sonnet() {
        // find_model_prices, because the fallback price is also (2.0, 10.0)
        assert_eq!(find_model_prices("anthropic", "claude-sonnet-5-6"), Some((2.0, 10.0)));
        assert_eq!(find_model_prices("anthropic", "claude-sonnet-4-6"), Some((3.0, 15.0)));
    }

    #[test]
    fn test_get_model_prices_anthropic_haiku_5_5() {
        assert_eq!(get_model_prices("anthropic", "claude-haiku-5-5"), (0.1, 0.5));
        assert_eq!(get_model_prices("anthropic", "claude-haiku-5-5-100k"), (0.5, 2.5));
    }

    #[test]
    fn test_get_model_prices_groq_gpt_oss() {
        assert_eq!(get_model_prices("groq", "openai/gpt-oss-120b"), (0.33, 0.71));
        assert_eq!(get_model_prices("groq", "openai/gpt-oss-20b"), (0.17, 0.36));
    }

    #[test]
    fn test_base_model() {
        assert_eq!(base_model("openai", "gpt-5.5-272k"), Some("gpt-5.5"));
        assert_eq!(base_model("openai", "gpt-5.5"), Some("gpt-5.5"));
        // Endings that only look like a tier suffix
        assert_eq!(base_model("perplexity", "perplexity/kimi-k3"), Some("perplexity/kimi-k3"));
        assert_eq!(base_model("groq", "openai/gpt-oss-120b"), Some("openai/gpt-oss-120b"));
        assert_eq!(base_model("openai", "gpt-typo"), None);
        assert_eq!(base_model("nope", "gpt-5.5"), None);
    }

    #[test]
    fn test_model_for_prompt_picks_the_tier() {
        // Only prompts over the threshold are billed at the long-context price
        assert_eq!(model_for_prompt("openai", "gpt-5.5", 272_000), Some("gpt-5.5"));
        assert_eq!(model_for_prompt("openai", "gpt-5.5", 272_001), Some("gpt-5.5-272k"));
        assert_eq!(model_for_prompt("openai", "gpt-5.5-272k", 1000), Some("gpt-5.5"));
        assert_eq!(model_for_prompt("anthropic", "claude-haiku-5-5", 100_001), Some("claude-haiku-5-5-100k"));
        // No long-context entry
        assert_eq!(model_for_prompt("openai", "gpt-5.4-mini", 1_000_000), Some("gpt-5.4-mini"));
        assert_eq!(model_for_prompt("openai", "gpt-typo", 1), None);
    }

    #[test]
    fn test_every_tier_entry_has_a_base_model() {
        for provider in PROVIDERS {
            for model in get_provider_models(provider) {
                if let Some((base, _)) = split_tier(model) {
                    assert_eq!(base_model(provider, model), Some(base));
                }
            }
        }
    }
}
