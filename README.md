# Tokens Price calculator

**Live demo: [tokens.michelini.dev](https://tokens.michelini.dev)**

This takes in account only for some models with the current pricing as of 2026-12-29 (standard tier, USD per 1M tokens).

Models with long-context pricing have a separate entry with a suffix (e.g. `-200k`, `-272k`, `-100k`): pick that entry when your prompts exceed that size.

The AI vendors are the following:

- Google Gemini
- OpenAI
- Perplexity AI
- Anthropic
- Groq (only stable models)

## Download

Prebuilt binaries for Linux (x86_64, ARM64), macOS (Apple Silicon, Intel) and Windows are attached to each [GitHub release](https://github.com/darkmavis1980/token-price-calculator/releases), together with a `SHA256SUMS` file.

```sh
# Example for macOS on Apple Silicon, replace the version and target as needed
curl -LO https://github.com/darkmavis1980/token-price-calculator/releases/download/v1.1.0/token_calculator-v1.1.0-aarch64-apple-darwin.tar.gz
tar -xzf token_calculator-v1.1.0-aarch64-apple-darwin.tar.gz
./calculator
```

On macOS you may need to clear the quarantine flag the first time: `xattr -d com.apple.quarantine ./calculator`.

To build from source instead, follow the steps below.

## Requirements

1. Make sure you have Rust installed on your system. You can check the official installation guide here: https://www.rust-lang.org/tools/install
2. Make sure that you also have cargo installed correctly, just run `cargo --version`.

## Run the code

You can either running with cargo, using `cargo run`, or you can build the binary file with:

```sh
cargo build --release
```

Then you can run the binary file with:

```sh
./target/release/calculator
```

## HTTP API

From v0.23.0 onward, the same calculator is also available as an HTTP API (axum + tokio), in a separate `calculator-server` binary behind the `server` cargo feature:

```sh
cargo run --features server --bin calculator-server   # listens on 127.0.0.1:3000, set BIND_ADDR to change it
```

Open `http://127.0.0.1:3000/` in a browser for the web UI (or try the [live demo](https://tokens.michelini.dev)): pick a provider and model, type your numbers, and the estimate updates as you type. The page has an 80s neon arcade look: the bill is drawn as a wall of 100 bricks split between prompt and completion cost, and you can play it. It is compiled into the binary and talks to the same API. Estimates are kept in the URL, so you can bookmark or share one.

The Compare page (`/compare`) prices the same traffic on up to 20 models from any provider, cheapest first. One of them is the baseline, and the others show how much you would save or spend against it. Long-context prices are applied automatically when the prompt is big enough. It compares equal token counts: the same text can be more or fewer tokens on another provider.

![The web UI: a form on the left, the estimated cost and a wall of blue and purple bricks on the right](docs/images/web-ui.png)

<p>
  <img src="docs/images/web-ui-game.png" height="480" alt="Playing the bill as a brick-breaker, with part of the wall knocked out">
  <img src="docs/images/web-ui-mobile.png" height="480" alt="The estimate on a phone-sized screen">
</p>

![The compare page: five models ranked by cost, with bars split between prompt and completion cost](docs/images/web-ui-compare.png)

| Method & path | Returns |
|---|---|
| `GET /`, `GET /compare` | The web UI pages (plus their `.js`, `.css` and `/fonts/*` files) |
| `GET /health` | `{"status":"ok","version":"..."}` |
| `GET /v1/providers` | List of provider keys |
| `GET /v1/providers/{provider}/models` | Models with `input_per_million` / `output_per_million` USD prices. `base_model` is the model a long-context entry belongs to, and `long_context_threshold` is the prompt size it applies above (`null` for other models) |
| `GET /v1/providers/{provider}/models/{model}` | One model. Ids with a slash work as-is (`/v1/providers/groq/models/openai/gpt-oss-120b`) |
| `GET /v1/models` | Every provider with its models and prices |
| `POST /v1/estimate` | Cost breakdown for a JSON body (see below) |
| `POST /v1/compare` | The same traffic on several models, cheapest first (see below) |

```sh
curl -s -X POST http://127.0.0.1:3000/v1/estimate \
  -H 'content-type: application/json' \
  -d '{"provider":"anthropic","model":"claude-opus-5-5","prompt_tokens":1000,"completion_tokens":500,"requests":1000}'
# {"provider":"anthropic","model":"claude-opus-5-5","requests":1000,"input_price_per_million":4.0,"output_price_per_million":20.0,
#  "input":{"num_tokens":1000000,"cost":4.0},"output":{"num_tokens":500000,"cost":10.0},"total_tokens":1500000,"total_cost":14.0}
```

```sh
curl -s -X POST http://127.0.0.1:3000/v1/compare \
  -H 'content-type: application/json' \
  -d '{"models":[{"provider":"anthropic","model":"claude-opus-5-6"},{"provider":"openai","model":"gpt-5.5"}],"prompt_tokens":1000,"completion_tokens":500,"requests":1000}'
```

`/v1/compare` takes 1 to 20 models, and the first one is the baseline. Each result has the same fields as an estimate, plus `base_model`, `is_baseline`, `cost_difference` (USD against the baseline) and `cost_ratio` (`null` if the baseline costs nothing). Unlike `/v1/estimate`, it picks the long-context price by prompt size: `model` is the entry that was used, and `base_model` is the model without the tier suffix. A model listed twice is returned once.

`prompt_tokens` and `completion_tokens` are averages per request. Errors are JSON `{"error": "..."}`: 404 for an unknown provider or model in a path, 422 for an unknown provider or model or invalid fields in an estimate or compare body, 415 without `Content-Type: application/json`.

To run it on an Ubuntu server with systemd and nginx, see [docs/deploy-ubuntu.md](docs/deploy-ubuntu.md).

## Set the model

The CLI will ask you for the provider, for example 'openai', and the model you want to use, you can choose between the followings:

### Google

- `gemini-4-carbon`: The Google Gemini 4 Carbon model.
- `gemini-4-neon`: The Google Gemini 4 Neon model.
- `gemini-helium`: The Google Gemini Helium model.
- `gemini-4-hydrogen`: The Google Gemini 4 Hydrogen model.
- `gemini-3.8-flash`: The Google Gemini 3.8 Flash model (introductory price through 2026-12-31, it doubles to $1.50 / $7.50 from 2027-01-01).
- `gemini-3.6-flash`: The Google Gemini 3.6 Flash model (introductory price through 2026-12-31, it doubles to $1.50 / $7.50 from 2027-01-01).
- `gemini-3.5-flash-lite`: The Google Gemini 3.5 Flash Lite model.
- `gemini-3.1-pro-preview`: The Google Gemini 3.1 Pro Preview model.
- `gemini-3.1-pro-preview-200k`: The Google Gemini 3.1 Pro Preview model, prompts over 200k tokens.
- `gemini-3.1-flash-lite`: The Google Gemini 3.1 Flash Lite model (shuts down 2027-05-07).
- `gemini-3-flash-preview`: The Google Gemini 3 Flash Preview model.
- `gemini-2.5-flash-lite`: The Google Gemini 2.5 Flash Lite model.

[Pricing reference](https://ai.google.dev/gemini-api/docs/pricing)

### OpenAI

- `gpt-6.3-astra`: The OpenAI GPT-6.3 Astra model.
- `gpt-6.2-astra`: The OpenAI GPT-6.2 Astra model.
- `gpt-6.2-sol`: The OpenAI GPT-6.2 Sol model.
- `gpt-6-astra`: The OpenAI GPT-6 Astra model.
- `gpt-6.1-sol`: The OpenAI GPT-6.1 Sol model.
- `gpt-6.1-terra`: The OpenAI GPT-6.1 Terra model.
- `gpt-6-sol`: The OpenAI GPT-6 Sol model.
- `gpt-6-luna`: The OpenAI GPT-6 Luna model.
- `gpt-5.6-sol`: The OpenAI GPT-5.6 Sol model.
- `gpt-5.6-terra`: The OpenAI GPT-5.6 Terra model.
- `gpt-5.6-luna`: The OpenAI GPT-5.6 Luna model.
- `gpt-5.5`: The OpenAI GPT-5.5 model.
- `gpt-5.5-pro`: The OpenAI GPT-5.5 Pro model.
- `gpt-5.4`: The OpenAI GPT-5.4 model.
- `gpt-5.4-pro`: The OpenAI GPT-5.4 Pro model.
- `gpt-5.4-mini`: The OpenAI GPT-5.4 Mini model.
- `gpt-5.4-nano`: The OpenAI GPT-5.4 Nano model (deprecated, shuts down 2027-04-01).
- `gpt-5.3-codex`: The OpenAI GPT-5.3 Codex model (deprecated, shuts down 2027-04-01).
- `gpt-5.2`: The OpenAI GPT-5.2 model.
- `gpt-5.2-pro`: The OpenAI GPT-5.2 Pro model.
- `gpt-5.1`: The OpenAI GPT-5.1 model (deprecated, shuts down 2027-04-01).
- `gpt-4.1`: The OpenAI GPT-4.1 model (deprecated, shuts down 2027-01-14).
- `gpt-4.1-mini`: The OpenAI GPT-4.1 Mini model (deprecated, shuts down 2027-01-14).
- `gpt-4o`: The OpenAI GPT-4o model (deprecated, shuts down 2027-01-14).
- `gpt-4o-mini`: The OpenAI GPT-4o Mini model (deprecated, shuts down 2027-01-14).

Long-context (prompts over 272k tokens) entries: `gpt-6.3-astra-272k`, `gpt-6.2-astra-272k`, `gpt-6.2-sol-272k`, `gpt-6-astra-272k`, `gpt-6.1-sol-272k`, `gpt-6.1-terra-272k`, `gpt-6-sol-272k`, `gpt-6-luna-272k`, `gpt-5.6-sol-272k`, `gpt-5.6-terra-272k`, `gpt-5.6-luna-272k`, `gpt-5.5-272k`, `gpt-5.5-pro-272k`, `gpt-5.4-272k`, `gpt-5.4-pro-272k`.

[Pricing reference](https://developers.openai.com/api/docs/pricing)

### Perplexity AI

Agent API models hosted by Perplexity:

- `perplexity/hydra-1-flash`: The Perplexity Hydra 1 Flash model.
- `perplexity/sonar`: The Perplexity Sonar model on the Agent API.
- `perplexity/kimi-k3`: Kimi K3 served by Perplexity.
- `perplexity/glm-5.3`: GLM 5.3 served by Perplexity.
- `perplexity/glm-5.3-flash`: GLM 5.3 Flash served by Perplexity.
- `perplexity/deepseek-v4-pro-0813`: DeepSeek V4 Pro served by Perplexity.
- `perplexity/nemotron-3.5-super-120b-a12b`: Nemotron 3.5 Super served by Perplexity.

Legacy Sonar Chat Completions models (support ended 2026-09-27; sync/streaming requests are being reformulated as Agent API requests, and it is not documented whether they are still billed at these legacy rates):

- `sonar`: The Perplexity AI Sonar model.
- `sonar-pro`: The Perplexity AI Sonar Pro model.
- `sonar-reasoning-pro`: The Perplexity AI Sonar Reasoning Pro model.
- `sonar-deep-research`: The Perplexity AI Sonar Deep Research model.

Third-party models resold through the Agent API (OpenAI, Anthropic, Google, xAI) are not listed here; use the original provider's entry. Prices are token costs only; per-request search/tool fees and Deep Research citation/reasoning/search charges are not included.

[Pricing reference](https://docs.perplexity.ai/docs/agent-api/models)

### Anthropic

- `claude-fable-5-2`: The Anthropic Claude Fable 5.2 model.
- `claude-fable-5-1`: The Anthropic Claude Fable 5.1 model.
- `claude-fable-5`: The Anthropic Claude Fable 5 model.
- `claude-opus-5-6`: The Anthropic Claude Opus 5.6 model.
- `claude-opus-5-5`: The Anthropic Claude Opus 5.5 model.
- `claude-opus-5`: The Anthropic Claude Opus 5 model.
- `claude-opus-4-8`: The Anthropic Claude Opus 4.8 model.
- `claude-opus-4-7`: The Anthropic Claude Opus 4.7 model.
- `claude-opus-4-6`: The Anthropic Claude Opus 4.6 model.
- `claude-opus-4-5`: The Anthropic Claude Opus 4.5 model (deprecated, retires 2027-01-22).
- `claude-sonnet-5-6`: The Anthropic Claude Sonnet 5.6 model.
- `claude-sonnet-5-5`: The Anthropic Claude Sonnet 5.5 model.
- `claude-sonnet-5`: The Anthropic Claude Sonnet 5 model.
- `claude-sonnet-4-6`: The Anthropic Claude Sonnet 4.6 model.
- `claude-haiku-5-5`: The Anthropic Claude Haiku 5.5 model.
- `claude-haiku-5-5-100k`: The Anthropic Claude Haiku 5.5 model, prompts over 100k tokens.
- `claude-haiku-4-5`: The Anthropic Claude Haiku 4.5 model.

[Pricing reference](https://platform.claude.com/docs/en/about-claude/pricing)

### Groq

- `openai/gpt-oss-120b`: The Groq GPT-OSS 120B model.
- `openai/gpt-oss-20b`: The Groq GPT-OSS 20B model.

[Pricing reference](https://console.groq.com/docs/models)

To pass a model you can call the CLI with the `--model` flag, like this:

```sh
./target/release/calculator --provider openai --model gpt-4.1
```
