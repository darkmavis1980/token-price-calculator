use std::fmt;

use serde::Serialize;

use crate::prices::{find_model_prices, is_known_provider};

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
}

impl fmt::Display for EstimateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EstimateError::UnknownProvider(provider) => write!(f, "unknown provider '{}'", provider),
            EstimateError::UnknownModel { provider, model } => {
                write!(f, "unknown model '{}' for provider '{}'", model, provider)
            }
            EstimateError::TooLarge => write!(f, "token count is too large"),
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
}
