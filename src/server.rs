//! HTTP API (axum). Built only with `--features server`.

use axum::{
    extract::{rejection::JsonRejection, Path},
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::cost::{compare, estimate, ComparedModel, Estimate, EstimateError, ModelRef};
use crate::prices::{find_model, provider_models, providers, Model};

pub fn app() -> Router {
    Router::new()
        // Web UI: static files compiled into the binary
        .route("/", get(web_index))
        .route("/compare", get(web_compare))
        .route("/common.js", get(web_common_js))
        .route("/app.js", get(web_js))
        .route("/compare.js", get(web_compare_js))
        .route("/game.js", get(web_game_js))
        .route("/app.css", get(web_css))
        .route("/fonts/press-start-2p.woff2", get(|| async { font(FONT_DISPLAY) }))
        .route("/fonts/jersey-10.woff2", get(|| async { font(FONT_BODY) }))
        .route("/health", get(health))
        .route("/v1/providers", get(list_providers))
        .route("/v1/providers/{provider}/models", get(list_models))
        // Wildcard, because some model ids contain a slash (`openai/gpt-oss-120b`)
        .route("/v1/providers/{provider}/models/{*model}", get(get_model))
        .route("/v1/models", get(list_all_models))
        .route("/v1/estimate", post(create_estimate))
        .route("/v1/compare", post(create_comparison))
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

impl From<EstimateError> for ApiError {
    fn from(err: EstimateError) -> Self {
        let status = match err {
            EstimateError::TooLarge => StatusCode::BAD_REQUEST,
            EstimateError::UnknownProvider(_)
            | EstimateError::UnknownModel { .. }
            | EstimateError::NoModels
            | EstimateError::TooManyModels => StatusCode::UNPROCESSABLE_ENTITY,
        };
        ApiError::new(status, err.to_string())
    }
}

#[derive(Debug, Serialize)]
pub struct ModelPrice {
    pub id: &'static str,
    /// The model a long-context entry belongs to, the same as `id` for any other
    pub base_model: &'static str,
    pub input_per_million: f64,
    pub output_per_million: f64,
    /// Long-context entries only: for prompts with more tokens than this
    pub long_context_threshold: Option<u64>,
}

impl From<&'static Model> for ModelPrice {
    fn from(model: &'static Model) -> Self {
        ModelPrice {
            id: model.id,
            base_model: model.base_id(),
            input_per_million: model.input,
            output_per_million: model.output,
            long_context_threshold: model.long_context_threshold(),
        }
    }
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

#[derive(Debug, Serialize)]
pub struct ProviderModels {
    pub provider: &'static str,
    pub models: Vec<ModelPrice>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompareRequest {
    /// The first one is the baseline the others are measured against
    pub models: Vec<ModelRef>,
    /// Average prompt (input) tokens per request
    pub prompt_tokens: u64,
    /// Average completion (output) tokens per request
    pub completion_tokens: u64,
    pub requests: u64,
}

const INDEX_HTML: &str = include_str!("web/index.html");
const COMPARE_HTML: &str = include_str!("web/compare.html");
const COMMON_JS: &str = include_str!("web/common.js");
const COMPARE_JS: &str = include_str!("web/compare.js");
const APP_JS: &str = include_str!("web/app.js");
const GAME_JS: &str = include_str!("web/game.js");
const APP_CSS: &str = include_str!("web/app.css");
const FONT_DISPLAY: &[u8] = include_bytes!("web/fonts/press-start-2p.woff2");
const FONT_BODY: &[u8] = include_bytes!("web/fonts/jersey-10.woff2");

/// Strict policy: the page loads only its own scripts, styles, fonts and API, nothing inline
/// (the favicon is a data: URI) and nothing from other origins.
const CONTENT_SECURITY_POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; \
connect-src 'self'; font-src 'self'; img-src 'self' data:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

fn static_file(content_type: &'static str, body: &'static str) -> Response {
    (
        [
            (header::CONTENT_TYPE, HeaderValue::from_static(content_type)),
            // Revalidate every time, so a redeploy with new prices shows up at once
            (header::CACHE_CONTROL, HeaderValue::from_static("no-cache")),
            (header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
        ],
        body,
    )
        .into_response()
}

fn html_page(body: &'static str) -> Response {
    let mut response = static_file("text/html; charset=utf-8", body);
    response.headers_mut().insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CONTENT_SECURITY_POLICY),
    );
    response
}

async fn web_index() -> Response {
    html_page(INDEX_HTML)
}

async fn web_compare() -> Response {
    html_page(COMPARE_HTML)
}

async fn web_common_js() -> Response {
    static_file("text/javascript; charset=utf-8", COMMON_JS)
}

async fn web_compare_js() -> Response {
    static_file("text/javascript; charset=utf-8", COMPARE_JS)
}

async fn web_js() -> Response {
    static_file("text/javascript; charset=utf-8", APP_JS)
}

async fn web_css() -> Response {
    static_file("text/css; charset=utf-8", APP_CSS)
}

async fn web_game_js() -> Response {
    static_file("text/javascript; charset=utf-8", GAME_JS)
}

fn font(body: &'static [u8]) -> Response {
    (
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("font/woff2")),
            (header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=2592000")),
            (header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
        ],
        body,
    )
        .into_response()
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok", "version": env!("CARGO_PKG_VERSION") }))
}

async fn list_providers() -> Json<Vec<&'static str>> {
    Json(providers().collect())
}

fn unknown_provider(provider: &str) -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, format!("unknown provider '{}'", provider))
}

fn known_models(provider: &str) -> Result<&'static [Model], ApiError> {
    provider_models(provider).ok_or_else(|| unknown_provider(provider))
}

async fn list_models(Path(provider): Path<String>) -> Result<Json<Vec<ModelPrice>>, ApiError> {
    Ok(Json(known_models(&provider)?.iter().map(ModelPrice::from).collect()))
}

async fn list_all_models() -> Json<Vec<ProviderModels>> {
    let entry = |provider| ProviderModels {
        provider,
        models: provider_models(provider).unwrap_or_default().iter().map(ModelPrice::from).collect(),
    };
    Json(providers().map(entry).collect())
}

async fn get_model(Path((provider, model)): Path<(String, String)>) -> Result<Json<ModelPrice>, ApiError> {
    known_models(&provider)?;
    let found = find_model(&provider, &model).ok_or_else(|| {
        ApiError::new(
            StatusCode::NOT_FOUND,
            format!("unknown model '{}' for provider '{}'", model, provider),
        )
    })?;
    Ok(Json(ModelPrice::from(found)))
}

async fn create_estimate(
    payload: Result<Json<EstimateRequest>, JsonRejection>,
) -> Result<Json<Estimate>, ApiError> {
    let Json(req) = payload?;
    estimate(&req.provider, &req.model, req.prompt_tokens, req.completion_tokens, req.requests)
        .map(Json)
        .map_err(ApiError::from)
}

async fn create_comparison(
    payload: Result<Json<CompareRequest>, JsonRejection>,
) -> Result<Json<Vec<ComparedModel>>, ApiError> {
    let Json(req) = payload?;
    compare(&req.models, req.prompt_tokens, req.completion_tokens, req.requests)
        .map(Json)
        .map_err(ApiError::from)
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

    async fn send_raw(req: Request<Body>) -> (StatusCode, axum::http::HeaderMap, String) {
        let response = app().oneshot(req).await.unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, headers, String::from_utf8(bytes.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn serves_web_ui_with_csp() {
        let (status, headers, body) = send_raw(get("/")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers[header::CONTENT_TYPE], "text/html; charset=utf-8");
        assert!(headers[header::CONTENT_SECURITY_POLICY].to_str().unwrap().contains("script-src 'self'"));
        assert!(body.contains(r#"<script src="/app.js" defer></script>"#));
    }

    #[tokio::test]
    async fn serves_web_assets() {
        let (status, headers, body) = send_raw(get("/app.js")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers[header::CONTENT_TYPE], "text/javascript; charset=utf-8");
        assert!(body.contains("/v1/estimate"));

        let (status, headers, _) = send_raw(get("/app.css")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers[header::CONTENT_TYPE], "text/css; charset=utf-8");
        assert_eq!(headers[header::CACHE_CONTROL], "no-cache");
    }

    #[tokio::test]
    async fn serves_game_script() {
        let (status, headers, body) = send_raw(get("/game.js")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers[header::CONTENT_TYPE], "text/javascript; charset=utf-8");
        assert!(body.contains("billWall"));
    }

    #[tokio::test]
    async fn serves_every_font_the_css_uses() {
        let urls: Vec<&str> = APP_CSS
            .split("url(\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .filter(|url| url.starts_with("/fonts/"))
            .collect();
        assert_eq!(urls.len(), 2);
        for url in urls {
            let response = app().oneshot(get(url)).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK, "{url}");
            assert_eq!(response.headers()[header::CONTENT_TYPE], "font/woff2");
            let bytes = response.into_body().collect().await.unwrap().to_bytes();
            assert!(bytes.starts_with(b"wOF2"), "{url}");
        }
    }

    #[test]
    fn web_ui_has_no_inline_script_or_style() {
        // The CSP blocks inline code, so it must not creep back into the page
        for page in [INDEX_HTML, COMPARE_HTML] {
            assert!(!page.contains("<script>"));
            assert!(!page.contains("<style"));
            assert!(!page.contains(" style="));
            assert!(!page.contains(" onclick="));
        }
    }

    #[tokio::test]
    async fn serves_every_script_and_link_of_each_page() {
        for page in ["/", "/compare"] {
            let (status, headers, body) = send_raw(get(page)).await;
            assert_eq!(status, StatusCode::OK, "{page}");
            assert!(headers.contains_key(header::CONTENT_SECURITY_POLICY), "{page}");
            let urls: Vec<&str> = [r#"src="/"#, r#"href="/"#]
                .iter()
                .flat_map(|attr| body.split(attr).skip(1))
                .filter_map(|rest| rest.split('"').next())
                .collect();
            // Two nav links, two fonts, the stylesheet and at least two scripts
            assert!(urls.len() >= 7, "{page}: {urls:?}");
            for url in urls {
                let response = app().oneshot(get(&format!("/{url}"))).await.unwrap();
                assert_eq!(response.status(), StatusCode::OK, "{page} -> /{url}");
            }
        }
    }

    #[tokio::test]
    async fn lists_all_models_by_provider() {
        let (status, body) = send(get("/v1/models")).await;
        assert_eq!(status, StatusCode::OK);
        let entries = body.as_array().unwrap();
        assert_eq!(entries.len(), providers().count());
        for entry in entries {
            let provider = entry["provider"].as_str().unwrap();
            assert_eq!(entry["models"].as_array().unwrap().len(), provider_models(provider).unwrap().len());
        }
    }

    #[tokio::test]
    async fn compares_models_cheapest_first() {
        let (status, body) = send(post_json(
            "/v1/compare",
            r#"{"models":[{"provider":"anthropic","model":"claude-opus-5-6"},{"provider":"anthropic","model":"claude-sonnet-5-6"}],"prompt_tokens":1000,"completion_tokens":500,"requests":1000}"#,
        ))
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body[0]["model"], "claude-sonnet-5-6");
        assert_eq!(body[0]["base_model"], "claude-sonnet-5-6");
        assert_eq!(body[0]["total_cost"], 7.0);
        assert_eq!(body[0]["cost_difference"], -7.0);
        assert_eq!(body[0]["cost_ratio"], 0.5);
        assert_eq!(body[1]["is_baseline"], true);
    }

    #[tokio::test]
    async fn compare_errors_are_422() {
        for models in ["[]", r#"[{"provider":"openai","model":"gpt-typo"}]"#] {
            let body = format!(r#"{{"models":{models},"prompt_tokens":1,"completion_tokens":1,"requests":1}}"#);
            let (status, body) = send(post_json("/v1/compare", &body)).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
            assert!(body["error"].is_string());
        }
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
        assert_eq!(body.as_array().unwrap().len(), providers().count());
    }

    #[tokio::test]
    async fn lists_models_with_prices() {
        let (status, body) = send(get("/v1/providers/anthropic/models")).await;
        assert_eq!(status, StatusCode::OK);
        let models = body.as_array().unwrap();
        assert_eq!(models.len(), provider_models("anthropic").unwrap().len());
        let opus = models.iter().find(|m| m["id"] == "claude-opus-5-5").unwrap();
        assert_eq!(opus["input_per_million"], 4.0);
        assert_eq!(opus["output_per_million"], 20.0);
        assert_eq!(opus["base_model"], "claude-opus-5-5");
        assert!(opus["long_context_threshold"].is_null());
        let long = models.iter().find(|m| m["id"] == "claude-haiku-5-5-100k").unwrap();
        assert_eq!(long["base_model"], "claude-haiku-5-5");
        assert_eq!(long["long_context_threshold"], 100_000);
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
