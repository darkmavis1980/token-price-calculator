# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

A small Rust tool (crate `token_calculator`) that estimates LLM API spend, with two front ends over one library:

- `calculator`, an interactive CLI. The user picks a provider and model (via `--provider` / `--model` flags, or `inquire` select menus for whichever flag is missing), then types three numbers on stdin: average prompt tokens, average completion tokens, and number of requests.
- `calculator-server`, an HTTP API (axum + tokio), built only with `--features server`. Deployed on Ubuntu with systemd + nginx, see `docs/deploy-ubuntu.md`.

All prices are hard-coded in `src/prices.rs` as USD per 1M tokens, so each release is effectively a price-table snapshot. There are no outbound network calls, config files or persisted state.

`docs/mental-model.md` has the full architecture write-up and a list of known traps. Read it before non-trivial edits.

## Commands

```sh
cargo build                     # debug build
cargo build --release           # -> ./target/release/calculator
cargo test                      # library + CLI unit tests (inline #[cfg(test)] modules)
cargo test --features server    # also the HTTP API tests in src/server.rs
cargo test test_listed_models_are_unique   # single test by name substring
cargo run -- --provider openai --model gpt-4.1

# Non-interactive smoke run (stdin = prompt tokens, completion tokens, requests)
printf '1000\n500\n1000\n' | cargo run -q -- --provider anthropic --model claude-opus-5-5

# HTTP API (BIND_ADDR defaults to 127.0.0.1:3000)
cargo run --features server --bin calculator-server
```

CI (`.github/workflows/rust.yml`) runs `cargo build`, `cargo test` and `cargo test --features server` on push/PR to `main`. Releases are manual and run only from `main`, after the PR is merged: Actions tab → Release → Run workflow on `main`, entering the version without the `v` (e.g. `0.25.0`). `release.yml` checks that it runs on `main`, that the version matches `Cargo.toml` and that the tag doesn't exist yet, runs both test suites, builds 5 targets via `build-artifacts.yml` (uses `--locked --features server`, so keep `Cargo.lock` in sync; each archive holds both binaries), adds `SHA256SUMS`, then creates the `v<version>` tag and the GitHub release at the tested commit. **Pushing a tag does not release anything**, so don't create release tags by hand: an existing tag makes the release fail. Bump the `Cargo.toml` version and the README download example in the PR before releasing.

## Architecture

- `src/lib.rs`: the library both binaries use. `server` is compiled only with the `server` feature.
- `src/main.rs`: the CLI. clap args, menus, stdin parsing, output. Rejects unknown providers/models, then calls `cost::estimate`. Bad input prints `Error: ...` and exits 1.
- `src/prices.rs`: the whole data model. One `&[Model]` table per provider (`Model { id, input, output }`), collected in `PRICES`. Lookups are strict: `providers()`, `provider_models(provider)`, `find_model(provider, id)` and `model_for_prompt(provider, id, prompt_tokens)` return `None` for anything not listed. `Model::base_id` / `long_context_threshold` read the tier suffix.
- `src/cost/mod.rs`: `CostResponse { num_tokens: u64, cost: f64 }` (`tokens * requests * price / 1M`, `None` on overflow) and `estimate(...) -> Result<Estimate, EstimateError>`, the single entry point used by both front ends. `compare(...)` runs it over several models, cheapest first, with the first one as the baseline.
- `src/server.rs`: axum `app()` router. `GET /` and `GET /compare` (web UI), `GET /health`, `GET /v1/providers`, `GET /v1/providers/{provider}/models[/{*model}]`, `GET /v1/models`, `POST /v1/estimate`, `POST /v1/compare`. JSON errors `{"error": ...}`. Tests use `tower::ServiceExt::oneshot`.
- `src/web/`: the web UI, vanilla JS with no build step. Two pages: `index.html` + `app.js` + `game.js` (estimate) and `compare.html` + `compare.js` (compare), sharing `common.js`, `app.css` and `fonts/`. The nav is repeated in both HTML files. `game.js` draws the cost split as a playable brick wall and exposes `billWall` to `app.js`. `server.rs` embeds the files with `include_str!` / `include_bytes!` and serves each one from an explicit route (a new file needs a new route) under a strict CSP, so the page must not contain inline `<script>`, `<style>` or `style=` attributes (a test checks this). Setting styles from JS (`el.style.width = ...`) is allowed.
- `src/bin/calculator-server.rs`: binds `BIND_ADDR`, serves, shuts down cleanly on SIGTERM/Ctrl-C.
- `src/helpers.rs`: float-to-string formatting (`format_usd` shows 6 decimals for sub-cent amounts).
- `deploy/`: systemd unit, nginx sample and `update.sh` (installs a release on the server, with rollback) for the Ubuntu deployment. `.github/workflows/deploy.yml` runs it over SSH after each release (called by `release.yml`, skipped until the `SSH_HOST` variable is set) or by hand with a tag.

### Price table conventions (tests depend on these)

- Every model is one line, `model("id", input, output),`, in its provider's table. Order matters, because it is the menu order: newest/flagship first, long-context tier entries right after their base model (a test checks the latter).
- Tests check that ids are unique per provider, that every price is above zero, and that tier entries follow their base. They don't repeat the prices, so check those against the provider's page.
- Model names are the provider's real API ids. Long-context pricing is a separate, user-selected entry with a threshold suffix (`-200k`, `-272k`, `-100k`). The CLI and `/v1/estimate` never switch tiers; only `cost::compare` does, by prompt size, through `model_for_prompt`. The threshold comes from the suffix, so the suffix must match the real one. The API returns it as `long_context_threshold`, so the web UI never parses ids.
- There is no fallback price: an id that isn't listed is an error in every front end.
- Adding a provider means a new table and a line for it in `PRICES`, a display name in `PROVIDER_NAMES` (`src/web/common.js`), a README section, and a source URL in `.claude/skills/update-model-prices/references/providers.md`.

### Updating prices

Use the `update-model-prices` project skill (`.claude/skills/update-model-prices/SKILL.md`). It sets the inclusion rules (standard tier only, no contact-sales or limited-access models, Groq production models only, today's price during promos) and requires every price to come from a provider page read in the current session, never from memory. When prices change, update the README's "as of" date and the per-provider model lists together.

## Known traps

- An id ending in `-<number>k` is read as a long-context entry. If a provider ever names a real model that way, `test_long_context_entries_follow_their_base_model` fails and the rule needs an exception.
- `cargo build` / `cargo test` without `--features server` skip the server entirely. Run the feature build too when you touch `src/lib.rs`, `src/cost` or `src/prices.rs` signatures.
