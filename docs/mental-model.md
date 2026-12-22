# Mental model: token_calculator

Read this before you edit the code. It explains how the CLI is put together and where the traps are. The model and price list lives in [README.md](../README.md). The price-refresh workflow lives in [.claude/skills/update-model-prices/SKILL.md](../.claude/skills/update-model-prices/SKILL.md).
_Last written: 2026-10-19 (v0.20.1). Rewritten 2026-12-22 (after v1.0.1) for the library split, the HTTP API, the web UI and the single price table. See [deploy-ubuntu.md](deploy-ubuntu.md) for serving the API._

## 1. What the product is, in one breath

A small interactive Rust CLI (binary `calculator`). You pick an LLM provider and model, type an average prompt token count, an average completion token count and a number of requests, and it prints an estimated USD API spend. All prices are hard-coded in one source file, so a release is effectively a price-table snapshot.

## 2. The shape of the system

```mermaid
flowchart LR
    main["src/main.rs<br/>CLI"] --> cost["src/cost/mod.rs<br/>estimate, compare"]
    server["src/server.rs<br/>HTTP API"] --> cost
    web["src/web/<br/>web UI"] -- HTTP --> server
    cost --> prices["src/prices.rs<br/>price table"]
    skill["update-model-prices skill"] -. edits .-> prices
```

There are no config files, outbound network calls or persisted state. The server and its dependencies only compile with `--features server`.

## 3. The core loop

1. A front end gets a provider, a model id and three whole numbers: prompt tokens and completion tokens per request, and requests. The CLI opens a menu for a missing `--provider` or `--model`.
2. `cost::estimate` looks the model up with `find_model`, which returns `None` for anything not listed. That becomes an `EstimateError`.
3. `calculate_cost` runs once per side (`tokens × requests × price / 1M`), and the two are summed.
4. `cost::compare` does this for several models, sorts them cheapest first and measures each against the first one it was given.

## 4. Domain vocabulary

| Term | Meaning here |
|---|---|
| Provider | Lower-case key: `openai`, `google`, `perplexity`, `groq`, `anthropic` |
| Model id | The provider's real API id (`claude-opus-5-5`, `openai/gpt-oss-120b`) |
| Prompt / input tokens | Tokens sent per request ("prompt" in the UI) |
| Completion / output tokens | Tokens generated per request |
| Tier entry | A second id with a suffix (`-200k`, `-272k`, `-100k`) holding the long-context price. Users pick it themselves in the CLI and for estimates; comparisons pick it by prompt size |
| Base model | The model a tier entry belongs to |
| Baseline | The first model of a comparison, which the others are measured against |

## 5. Conventions

- **Each model is one line in `src/prices.rs`:** `model("id", input, output),` in its provider's table, newest/flagship first, tier entries right after their base.
- Tests check the table's structure (unique ids, prices above zero, tier entries after their base), not the prices themselves.
- Adding a provider takes a table, a line in `PRICES`, a display name in `src/web/common.js`, a README section and a URL in `references/providers.md`.
- Errors are values: the CLI prints `Error: ...` and exits 1, the API returns `{"error": "..."}`.
- The update-model-prices skill sets the rules for which models go in: no "contact sales" or limited-access models, Groq production models only, today's price when a promo is running. Follow the skill, not your own memory of prices.

## 6. Data model

`Model { id, input, output }`, prices as `f64` USD per 1M tokens. Tables are `&'static [Model]`, one per provider, collected in `PRICES`. Results are `Estimate` and `ComparedModel` in `src/cost/mod.rs`, which the API serialises as they are.

## 9. Running & shipping

| Task | Command / trigger |
|---|---|
| Run locally | `cargo run` or `cargo run -- --provider openai --model gpt-4.1` |
| Scripted smoke test | `printf '1000\n500\n1000\n' \| cargo run -q -- --provider anthropic --model claude-opus-5-5` |
| Tests | `cargo test` (unit tests sit inline in each module) |
| CI | `.github/workflows/rust.yml`: build + test on push/PR to `main` |
| Release | Manual, after merging to `main`: Actions → Release → Run workflow on `main` with the version (`0.25.0`). `release.yml` checks branch, version and tag, runs the tests, calls `build-artifacts.yml` (5 targets: Linux x86_64/ARM64, macOS ARM/Intel, Windows), adds `SHA256SUMS`, then creates the tag and the GitHub release. Tag pushes don't trigger it |

The version in `Cargo.toml` is bumped by hand in the PR (the release workflow creates the tag), and so is the download example in the README (it hard-codes `v0.26.0`).

## 10. Invariants & traps (read before editing)

1. **A tier suffix is data.** An id ending in `-<number>k` is a long-context entry, and the number is the threshold. A real model named that way would need an exception (a test fails first).
2. **No test knows the right prices.** A mistyped price passes every test, so read changed lines back against the provider's page.
3. **Two build configurations.** The axum/tokio server only compiles with `--features server`. Plain `cargo build` / `cargo test` never touch `src/server.rs`, so run `cargo test --features server` after changing library signatures. CI and the release workflow both use the feature.
4. **Tier entries are user-selected, except in comparisons.** The CLI and `/v1/estimate` price exactly the id they are given. `cost::compare` (`/v1/compare` and the compare page) picks the `-200k`/`-272k`/`-100k` entry by prompt size, reading the threshold from the id suffix.
5. **Prices are a dated snapshot.** The README's "as of" line and `references/providers.md` "Last verified" should move together whenever `src/prices.rs` changes. A deployed server keeps serving the prices it was built with until it is redeployed.

Fixed on 2026-12-21, kept here so old notes make sense: `calculate_cost` returned the per-1M price instead of scaling (now `tokens × requests × price / 1M`), `i32` overflow (now `u64` with `checked_mul`), silent fallback for unknown `--model`/`--provider` (now an error), `.unwrap()` panics on bad input (now `Error: ...` and exit 1), the dead Perplexity "online" surcharge (removed), and the misleading `_price_input_1k` names (gone).
