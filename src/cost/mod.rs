use std::fmt;

use serde::{Deserialize, Serialize};

use crate::prices::{base_model, find_model_prices, is_known_provider, model_for_prompt};

/// Prices in `src/prices.rs` are USD per this many tokens.
pub const TOKENS_PER_PRICE_UNIT: f64 = 1_000_000.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct CostResponse {
    pub num_tokens: u64,
    pub cost: f64,
}

impl CostResponse {
    /// `tokens` per request, times `requests`, priced at `price_per_million` USD per 1M tokens.
    /// Returns `None` if the total token count does not fit in a `u64`.
    pub fn calculate_cost(tokens: u64, requests: u64, price_per_million: f64) -> Option<Self> {
        let num_tokens = tokens.checked_mul(requests)?;
        let cost = num_tokens as f64 * price_per_million / TOKENS_PER_PRICE_UNIT;
        Some(CostResponse { num_tokens, cost })
    }
}

/// A full spend estimate for one provider/model, shared by the CLI and the HTTP API.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Estimate {
    pub provider: String,
    pub model: String,
    pub requests: u64,
    pub input_price_per_million: f64,
    pub output_price_per_million: f64,
    pub input: CostResponse,
    pub output: CostResponse,
    pub total_tokens: u64,
    pub total_cost: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstimateError {
    UnknownProvider(String),
    UnknownModel { provider: String, model: String },
    TooLarge,
    NoModels,
    TooManyModels,
}

impl fmt::Display for EstimateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EstimateError::UnknownProvider(provider) => write!(f, "unknown provider '{}'", provider),
            EstimateError::UnknownModel { provider, model } => {
                write!(f, "unknown model '{}' for provider '{}'", model, provider)
            }
            EstimateError::TooLarge => write!(f, "token count is too large"),
            EstimateError::NoModels => write!(f, "no models to compare"),
            EstimateError::TooManyModels => {
                write!(f, "too many models to compare, the limit is {}", MAX_COMPARED_MODELS)
            }
        }
    }
}

impl std::error::Error for EstimateError {}

pub fn estimate(
    provider: &str,
    model: &str,
    prompt_tokens: u64,
    completion_tokens: u64,
    requests: u64,
) -> Result<Estimate, EstimateError> {
    if !is_known_provider(provider) {
        return Err(EstimateError::UnknownProvider(provider.to_string()));
    }
    let (input_price, output_price) =
        find_model_prices(provider, model).ok_or_else(|| EstimateError::UnknownModel {
            provider: provider.to_string(),
            model: model.to_string(),
        })?;

    let input = CostResponse::calculate_cost(prompt_tokens, requests, input_price)
        .ok_or(EstimateError::TooLarge)?;
    let output = CostResponse::calculate_cost(completion_tokens, requests, output_price)
        .ok_or(EstimateError::TooLarge)?;
    let total_tokens = input
        .num_tokens
        .checked_add(output.num_tokens)
        .ok_or(EstimateError::TooLarge)?;

    Ok(Estimate {
        provider: provider.to_string(),
        model: model.to_string(),
        requests,
        input_price_per_million: input_price,
        output_price_per_million: output_price,
        input,
        output,
        total_tokens,
        total_cost: input.cost + output.cost,
    })
}

/// Most models one comparison accepts.
pub const MAX_COMPARED_MODELS: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelRef {
    pub provider: String,
    pub model: String,
}

/// One row of a comparison. `estimate.model` is the entry that sets the price, so it is the
/// long-context one (`gpt-5.5-272k`) when the prompt is big enough; `base_model` never changes.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ComparedModel {
    #[serde(flatten)]
    pub estimate: Estimate,
    pub base_model: String,
    pub is_baseline: bool,
    /// USD above (positive) or below (negative) the baseline's total cost
    pub cost_difference: f64,
    /// Total cost divided by the baseline's. `None` when the baseline costs nothing
    pub cost_ratio: Option<f64>,
}

/// Prices the same traffic on several models, cheapest first. The first model in `models` is the
/// baseline the others are measured against. Long-context prices are applied by prompt size, and
/// a model listed twice (or as both its base and long-context entry) appears once.
pub fn compare(
    models: &[ModelRef],
    prompt_tokens: u64,
    completion_tokens: u64,
    requests: u64,
) -> Result<Vec<ComparedModel>, EstimateError> {
    if models.is_empty() {
        return Err(EstimateError::NoModels);
    }
    if models.len() > MAX_COMPARED_MODELS {
        return Err(EstimateError::TooManyModels);
    }

    let mut results: Vec<ComparedModel> = Vec::with_capacity(models.len());
    for ModelRef { provider, model } in models {
        // Ids that aren't listed fall through to `estimate`, which reports them
        let priced = model_for_prompt(provider, model, prompt_tokens).unwrap_or(model);
        let estimate = estimate(provider, priced, prompt_tokens, completion_tokens, requests)?;
        if results.iter().any(|r| r.estimate.provider == *provider && r.estimate.model == priced) {
            continue;
        }
        let baseline_cost = results.first().map_or(estimate.total_cost, |r| r.estimate.total_cost);
        results.push(ComparedModel {
            base_model: base_model(provider, model).unwrap_or(model).to_string(),
            is_baseline: results.is_empty(),
            cost_difference: estimate.total_cost - baseline_cost,
            cost_ratio: (baseline_cost > 0.0).then(|| estimate.total_cost / baseline_cost),
            estimate,
        });
    }
    // Stable, so models with the same cost stay in the order they were asked for
    results.sort_by(|a, b| a.estimate.total_cost.total_cmp(&b.estimate.total_cost));
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn test_calculate_cost_scales_with_tokens() {
        // 100 tokens x 10 requests = 1,000 tokens at $0.50 per 1M
        let cost_response = CostResponse::calculate_cost(100, 10, 0.5).unwrap();
        assert_eq!(cost_response.num_tokens, 1000);
        assert!(approx_eq(cost_response.cost, 0.0005));
    }

    #[test]
    fn test_calculate_cost_one_million_tokens_costs_the_unit_price() {
        let cost_response = CostResponse::calculate_cost(100, 10000, 0.5).unwrap();
        assert_eq!(cost_response.num_tokens, 1_000_000);
        assert!(approx_eq(cost_response.cost, 0.5));
    }

    #[test]
    fn test_calculate_cost_zero() {
        let cost_response = CostResponse::calculate_cost(0, 0, 0.5).unwrap();
        assert_eq!(cost_response.num_tokens, 0);
        assert_eq!(cost_response.cost, 0.0);
    }

    #[test]
    fn test_calculate_cost_past_i32_range() {
        // 100k tokens x 30k requests used to overflow i32 and panic
        let cost_response = CostResponse::calculate_cost(100_000, 30_000, 4.0).unwrap();
        assert_eq!(cost_response.num_tokens, 3_000_000_000);
        assert!(approx_eq(cost_response.cost, 12_000.0));
    }

    #[test]
    fn test_calculate_cost_overflow_is_none() {
        assert_eq!(CostResponse::calculate_cost(u64::MAX, 2, 1.0), None);
    }

    #[test]
    fn test_estimate_opus_5_5() {
        // $4 in / $20 out per 1M; 1,000 prompt + 500 completion tokens x 1,000 requests
        let e = estimate("anthropic", "claude-opus-5-5", 1000, 500, 1000).unwrap();
        assert_eq!(e.input.num_tokens, 1_000_000);
        assert_eq!(e.output.num_tokens, 500_000);
        assert_eq!(e.total_tokens, 1_500_000);
        assert!(approx_eq(e.input.cost, 4.0));
        assert!(approx_eq(e.output.cost, 10.0));
        assert!(approx_eq(e.total_cost, 14.0));
    }

    #[test]
    fn test_estimate_unknown_provider() {
        assert_eq!(
            estimate("nope", "gpt-4o", 1, 1, 1),
            Err(EstimateError::UnknownProvider("nope".into()))
        );
    }

    #[test]
    fn test_estimate_unknown_model() {
        assert_eq!(
            estimate("openai", "gpt-typo", 1, 1, 1),
            Err(EstimateError::UnknownModel { provider: "openai".into(), model: "gpt-typo".into() })
        );
    }

    #[test]
    fn test_estimate_too_large() {
        assert_eq!(
            estimate("openai", "gpt-4o", u64::MAX, 0, 2),
            Err(EstimateError::TooLarge)
        );
        // Each side fits, but the sum does not
        assert_eq!(
            estimate("openai", "gpt-4o", u64::MAX, u64::MAX, 1),
            Err(EstimateError::TooLarge)
        );
    }

    fn model_refs(models: &[(&str, &str)]) -> Vec<ModelRef> {
        models
            .iter()
            .map(|(provider, model)| ModelRef { provider: provider.to_string(), model: model.to_string() })
            .collect()
    }

    #[test]
    fn test_compare_sorts_and_measures_against_the_first_model() {
        // 1M prompt + 0.5M completion tokens: Opus $14, Sonnet $7, Fable $28
        let models = model_refs(&[
            ("anthropic", "claude-opus-5-6"),
            ("anthropic", "claude-fable-5-2"),
            ("anthropic", "claude-sonnet-5-6"),
        ]);
        let results = compare(&models, 1000, 500, 1000).unwrap();
        let ids: Vec<&str> = results.iter().map(|r| r.base_model.as_str()).collect();
        assert_eq!(ids, ["claude-sonnet-5-6", "claude-opus-5-6", "claude-fable-5-2"]);
        assert!(approx_eq(results[0].cost_difference, -7.0));
        assert!(approx_eq(results[0].cost_ratio.unwrap(), 0.5));
        assert!(results[1].is_baseline);
        assert_eq!(results[1].cost_difference, 0.0);
        assert!(approx_eq(results[2].cost_difference, 14.0));
        assert!(approx_eq(results[2].cost_ratio.unwrap(), 2.0));
        assert_eq!(results.iter().filter(|r| r.is_baseline).count(), 1);
    }

    #[test]
    fn test_compare_applies_long_context_prices() {
        let models = model_refs(&[("openai", "gpt-5.5"), ("openai", "gpt-5.4-mini")]);
        let results = compare(&models, 300_000, 0, 1).unwrap();
        let long = results.iter().find(|r| r.base_model == "gpt-5.5").unwrap();
        assert_eq!(long.estimate.model, "gpt-5.5-272k");
        assert!(approx_eq(long.estimate.total_cost, 3.0));
    }

    #[test]
    fn test_compare_lists_each_model_once() {
        let models = model_refs(&[("openai", "gpt-5.5"), ("openai", "gpt-5.5-272k"), ("openai", "gpt-5.5")]);
        assert_eq!(compare(&models, 1000, 500, 1).unwrap().len(), 1);
    }

    #[test]
    fn test_compare_with_a_free_baseline_has_no_ratio() {
        let models = model_refs(&[("openai", "gpt-5.5"), ("openai", "gpt-5.4")]);
        let results = compare(&models, 1000, 500, 0).unwrap();
        assert!(results.iter().all(|r| r.cost_ratio.is_none() && r.cost_difference == 0.0));
    }

    #[test]
    fn test_compare_rejects_bad_lists() {
        assert_eq!(compare(&[], 1, 1, 1), Err(EstimateError::NoModels));
        let many = model_refs(&[("openai", "gpt-5.5"); MAX_COMPARED_MODELS + 1]);
        assert_eq!(compare(&many, 1, 1, 1), Err(EstimateError::TooManyModels));
        assert_eq!(
            compare(&model_refs(&[("openai", "gpt-typo")]), 1, 1, 1),
            Err(EstimateError::UnknownModel { provider: "openai".into(), model: "gpt-typo".into() })
        );
    }
}
