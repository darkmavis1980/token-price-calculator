# Mental model: token_calculator

Read this before you edit the code. It explains how the CLI is put together and where the traps are. The model and price list lives in [README.md](../README.md). The price-refresh workflow lives in [.claude/skills/update-model-prices/SKILL.md](../.claude/skills/update-model-prices/SKILL.md).
_Last written: 2026-10-19 (v0.20.1, 40146f9). §10 updated 2026-12-21 for the library split and HTTP API (`src/lib.rs`, `src/server.rs`, `cost::estimate`); the diagrams in §2–3 still show the CLI-only layout. See CLAUDE.md for the current architecture list and [deploy-ubuntu.md](deploy-ubuntu.md) for serving the API._

## 1. What the product is, in one breath

A small interactive Rust CLI (binary `calculator`). You pick an LLM provider and model, type an average prompt token count, an average completion token count and a number of requests, and it prints an estimated USD API spend. All prices are hard-coded in one source file, so a release is effectively a price-table snapshot.

## 2. The shape of the system

```mermaid
flowchart LR
    main["src/main.rs<br/>CLI + prompts + output"] --> prices["src/prices.rs<br/>price table + model menus"]
    main --> cost["src/cost/mod.rs<br/>CostResponse"]
    main --> helpers["src/helpers.rs<br/>float formatting"]
    skill["update-model-prices skill"] -. edits .-> prices
```

There are only four source files. No config files, network calls or persisted state exist, and the only dependencies are `clap` (flags), `inquire` (select menus) and `num-format` (thousands separators).

## 3. The core loop

```mermaid
flowchart TD
    args["clap Args<br/>--provider / --model"] --> pick["Select menus<br/>(only for missing flags)"]
    pick --> lookup["get_model_prices<br/>(input, output) USD per 1M"]
    lookup --> stdin["read 3 numbers from stdin"]
    stdin --> calc["CostResponse::calculate_cost<br/>once for input, once for output"]
    calc --> print["print per-side + total cost"]
```

1. `main` parses `--provider` / `--model`. Each one that's empty opens an `inquire::Select` menu, fed by `PROVIDERS` or `get_provider_models(provider)`.
2. `get_model_prices(provider, model)` dispatches to `get_<provider>_model_prices`, which returns `(input, output)` in **USD per 1M tokens**.
3. Three `stdin` lines are parsed as `i32`: average prompt tokens, average completion tokens and number of requests.
4. `calculate_cost(tokens, requests, price)` runs once per side, and the results are summed and printed. **This step is currently broken.** See trap 1 in §10.
5. A Perplexity add-on branch (`model.ends_with("online")`) adds per-request fees. No current model matches it, so it's dead code (trap 4).

## 4. Domain vocabulary

| Term | Meaning here |
|---|---|
| Provider | Lower-case key: `openai`, `google`, `perplexity`, `groq`, `anthropic` (`PROVIDERS`) |
| Model id | The provider's real API id (`claude-opus-5-5`, `openai/gpt-oss-120b`), used as the match key |
| Prompt / input tokens | Tokens sent per request ("prompt" in the UI) |
| Completion / output tokens | Tokens generated per request (spelled "completition" in the UI) |
| Tier entry | A second id with a suffix (`-200k`, `-272k`, `-100k`) holding the long-context price. Users pick it themselves in the CLI and for estimates; comparisons pick it by prompt size |
| Fallback price | The `_ =>` arm in each provider fn, returned for any unknown model id |

## 5. Conventions

- **Each model appears twice in `src/prices.rs`:** once as a match arm in `get_<provider>_model_prices` and once in the `get_provider_models` vec, in the same order (newest/flagship first, tier entries right after their base). The test `test_every_listed_model_has_explicit_price` uses `include_str!("prices.rs")` to check that every menu entry has a `"id" => (` arm. **If you reformat the arms (e.g. rustfmt splits a line), that test breaks.**
- `test_listed_models_are_unique` guards against duplicate menu entries.
- Adding a provider takes four edits: the `PROVIDERS` array (bump its length `[&str; N]`), a new `get_<provider>_model_prices`, a dispatch arm in `get_model_prices`, and an arm in `get_provider_models`. Add a README section and a URL in `references/providers.md` too.
- Errors aren't handled. Every parse and prompt is `.unwrap()`, so bad input panics.
- The update-model-prices skill sets the rules for which models go in: no "contact sales" or limited-access models, Groq production models only, today's price when a promo is running. Follow the skill, not your own memory of prices.

## 6. Data model

The price table is the whole data model: `match` statements returning `(f32, f32)` tuples. `CostResponse { num_tokens: i32, cost: f32 }` is the only struct.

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

1. **The tests are coupled to the source text.** See §5. Keep each price arm on one line, in the form `"id" => (in, out),`.
2. **Use the strict lookup.** `get_model_prices` still returns the `_ =>` fallback for unknown ids (and `(0.002, 0.008)` for an unknown provider). Front ends must go through `find_model_prices` or `cost::estimate`, which return `None` / `EstimateError` instead. The CLI and the API both do.
3. **Two build configurations.** The axum/tokio server only compiles with `--features server`. Plain `cargo build` / `cargo test` never touch `src/server.rs`, so run `cargo test --features server` after changing library signatures. CI and the release workflow both use the feature.
4. **Tier entries are user-selected, except in comparisons.** The CLI and `/v1/estimate` price exactly the id they are given. `cost::compare` (`/v1/compare` and the compare page) picks the `-200k`/`-272k`/`-100k` entry by prompt size, reading the threshold from the id suffix.
5. **Prices are a dated snapshot.** The README's "as of" line and `references/providers.md` "Last verified" should move together whenever `src/prices.rs` changes. A deployed server keeps serving the prices it was built with until it is redeployed.

Fixed on 2026-12-21, kept here so old notes make sense: `calculate_cost` returned the per-1M price instead of scaling (now `tokens × requests × price / 1M`), `i32` overflow (now `u64` with `checked_mul`), silent fallback for unknown `--model`/`--provider` (now an error), `.unwrap()` panics on bad input (now `Error: ...` and exit 1), the dead Perplexity "online" surcharge (removed), and the misleading `_price_input_1k` names (gone).
