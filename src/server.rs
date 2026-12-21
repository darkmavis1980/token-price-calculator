//! HTTP API (axum). Built only with `--features server`.

use axum::{
    extract::{rejection::JsonRejection, Path},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::cost::{estimate, Estimate, EstimateError};
use crate::prices::{find_model_prices, get_provider_models, is_known_provider, PROVIDERS};

pub fn app() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/providers", get(list_providers))
        .route("/v1/providers/{provider}/models", get(list_models))
        // Wildcard, because some model ids contain a slash (`openai/gpt-oss-120b`)
        .route("/v1/providers/{provider}/models/{*model}", get(get_model))
        .route("/v1/estimate", post(create_estimate))
        .fallback(not_found)
}

/// Error body: `{"error": "..."}` with a matching status code.
#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        ApiError { status, message: message.into() }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.message }))).into_response()
    }
}

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        ApiError::new(rejection.status(), rejection.body_text())
    }
}

#[derive(Debug, Serialize)]
pub struct ModelPrice {
    pub id: String,
    pub input_per_million: f64,
    pub output_per_million: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EstimateRequest {
    pub provider: String,
    pub model: String,
    /// Average prompt (input) tokens per request
    pub prompt_tokens: u64,
    /// Average completion (output) tokens per request
    pub completion_tokens: u64,
    pub requests: u64,
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok", "version": env!("CARGO_PKG_VERSION") }))
}

async fn list_providers() -> Json<Vec<&'static str>> {
    Json(PROVIDERS.to_vec())
}

fn unknown_provider(provider: &str) -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, format!("unknown provider '{}'", provider))
}

async fn list_models(Path(provider): Path<String>) -> Result<Json<Vec<ModelPrice>>, ApiError> {
    if !is_known_provider(&provider) {
        return Err(unknown_provider(&provider));
    }
    let models = get_provider_models(&provider)
        .into_iter()
        .filter_map(|id| {
            find_model_prices(&provider, id).map(|(input, output)| ModelPrice {
                id: id.to_string(),
                input_per_million: input,
                output_per_million: output,
            })
        })
        .collect();
    Ok(Json(models))
}

async fn get_model(Path((provider, model)): Path<(String, String)>) -> Result<Json<ModelPrice>, ApiError> {
    if !is_known_provider(&provider) {
        return Err(unknown_provider(&provider));
    }
    let (input, output) = find_model_prices(&provider, &model).ok_or_else(|| {
        ApiError::new(
            StatusCode::NOT_FOUND,
            format!("unknown model '{}' for provider '{}'", model, provider),
        )
    })?;
    Ok(Json(ModelPrice { id: model, input_per_million: input, output_per_million: output }))
}

async fn create_estimate(
    payload: Result<Json<EstimateRequest>, JsonRejection>,
) -> Result<Json<Estimate>, ApiError> {
    let Json(req) = payload?;
    estimate(&req.provider, &req.model, req.prompt_tokens, req.completion_tokens, req.requests)
        .map(Json)
        .map_err(|err| {
            let status = match err {
                EstimateError::UnknownProvider(_) | EstimateError::UnknownModel { .. } => {
                    StatusCode::UNPROCESSABLE_ENTITY
                }
                EstimateError::TooLarge => StatusCode::BAD_REQUEST,
            };
            ApiError::new(status, err.to_string())
        })
}

async fn not_found() -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, "not found")
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{header, Request};
    use http_body_util::BodyExt;
    use serde_json::Value;
    use tower::ServiceExt;

    async fn send(req: Request<Body>) -> (StatusCode, Value) {
        let response = app().oneshot(req).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    fn get(uri: &str) -> Request<Body> {
        Request::get(uri).body(Body::empty()).unwrap()
    }

    fn post_json(uri: &str, body: &str) -> Request<Body> {
        Request::post(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    #[tokio::test]
    async fn health_reports_ok() {
        let (status, body) = send(get("/health")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");
    }

    #[tokio::test]
    async fn lists_providers() {
        let (status, body) = send(get("/v1/providers")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body.as_array().unwrap().len(), PROVIDERS.len());
    }

    #[tokio::test]
    async fn lists_models_with_prices() {
        let (status, body) = send(get("/v1/providers/anthropic/models")).await;
        assert_eq!(status, StatusCode::OK);
        let models = body.as_array().unwrap();
        assert_eq!(models.len(), get_provider_models("anthropic").len());
        let opus = models.iter().find(|m| m["id"] == "claude-opus-5-5").unwrap();
        assert_eq!(opus["input_per_million"], 4.0);
        assert_eq!(opus["output_per_million"], 20.0);
    }

    #[tokio::test]
    async fn unknown_provider_is_404() {
        let (status, body) = send(get("/v1/providers/nope/models")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "unknown provider 'nope'");
    }

    #[tokio::test]
    async fn gets_model_with_slash_in_id() {
        let (status, body) = send(get("/v1/providers/groq/models/openai/gpt-oss-120b")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["id"], "openai/gpt-oss-120b");
        assert_eq!(body["input_per_million"], 0.33);
    }

    #[tokio::test]
    async fn unknown_model_is_404() {
        let (status, _) = send(get("/v1/providers/openai/models/gpt-typo")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn estimates_cost() {
        let (status, body) = send(post_json(
            "/v1/estimate",
            r#"{"provider":"anthropic","model":"claude-opus-5-5","prompt_tokens":1000,"completion_tokens":500,"requests":1000}"#,
        ))
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["total_tokens"], 1_500_000);
        assert_eq!(body["input"]["cost"], 4.0);
        assert_eq!(body["output"]["cost"], 10.0);
        assert_eq!(body["total_cost"], 14.0);
    }

    #[tokio::test]
    async fn estimate_unknown_model_is_422() {
        let (status, body) = send(post_json(
            "/v1/estimate",
            r#"{"provider":"openai","model":"gpt-typo","prompt_tokens":1,"completion_tokens":1,"requests":1}"#,
        ))
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["error"], "unknown model 'gpt-typo' for provider 'openai'");
    }

    #[tokio::test]
    async fn estimate_rejects_negative_numbers_as_json_error() {
        let (status, body) = send(post_json(
            "/v1/estimate",
            r#"{"provider":"openai","model":"gpt-4o","prompt_tokens":-1,"completion_tokens":1,"requests":1}"#,
        ))
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(body["error"].as_str().unwrap().contains("prompt_tokens"));
    }

    #[tokio::test]
    async fn estimate_overflow_is_400() {
        let body = format!(
            r#"{{"provider":"openai","model":"gpt-4o","prompt_tokens":{},"completion_tokens":0,"requests":2}}"#,
            u64::MAX
        );
        let (status, _) = send(post_json("/v1/estimate", &body)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn unknown_route_is_json_404() {
        let (status, body) = send(get("/nope")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "not found");
    }
}
