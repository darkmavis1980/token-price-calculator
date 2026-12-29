# Provider pricing sources

Primary sources per provider, plus gotchas learned on previous runs. Update this file when a URL moves or a new trap shows up.

Last verified: 2026-12-29.

## OpenAI
- Pricing: https://developers.openai.com/api/docs/pricing (platform.openai.com/docs/pricing 301-redirects here)
- Per-model pages: https://developers.openai.com/api/docs/models/{id} — long-context rules are stated here, not always in the table
- Deprecations: https://developers.openai.com/api/docs/deprecations
- Gotchas:
  - Use the `"tier":"standard"` table embedded in the page data. Many cells are rendered client-side, so curl the raw HTML and parse it; WebFetch's summary omitted gpt-5.3-codex last time.
  - The ">272K" prices are not in the server-rendered HTML; they live in a `standard:{...}` table in a separate JS chunk, `/_astro/pricing-data.*.js` (imported by `/_astro/pricing.*.js`; it moved there by 2026-12-18). Some models (e.g. gpt-5.5-pro) have a long-context price there but no rule on their model page.
  - Long context (>272K input tokens) is typically 2x input / 1.5x output for the whole request, but only for models whose page says so.
  - The visible tables are collapsed: read every row from the embedded props. gpt-5.3-codex is only in the specialized table's hidden rows, which doesn't mean it was removed.
  - Shut-down models keep a model page with prices, so check deprecations. Cyber, Rosalind, law and healthcare variants are limited-access: skip.
  - Many models carry a shutdown date a few weeks out — check deprecations before keeping older ones.

## Anthropic
- Pricing: https://platform.claude.com/docs/en/about-claude/pricing (docs.claude.com redirects here); https://claude.com/pricing as a cross-check
- Models: https://platform.claude.com/docs/en/models/overview (moved from /about-claude/models/overview; `.md` works on these pages)
- Deprecations: https://platform.claude.com/docs/en/about-claude/model-deprecations
- Gotchas:
  - Only some models have a long-context tier, and the threshold varies (Haiku 5.5 tiers at 100K, not 200K).
  - The pricing page still lists models retired on the Claude API (partner clouds serve them), so check the deprecations page.
  - Mythos models are limited-access — skip.
  - Claude 4.7+ uses a newer tokenizer (~30% more tokens for the same text); worth mentioning if the user asks about comparing costs across generations.

## Google Gemini
- Pricing: https://ai.google.dev/gemini-api/docs/pricing → now redirects to https://aistudio.google.com/docs/pricing (`.md` version also works) (use the paid tier, Standard, not Batch)
- Deprecations: https://ai.google.dev/gemini-api/docs/deprecations → https://aistudio.google.com/docs/deprecations
- Gotchas:
  - Some models are tiered by prompt length (<=200k vs >200k); others have a dated introductory price that later doubles — these are different things.
  - In the raw HTML the "<= 200k" label can be dropped from tiered rows; the first price is the lower tier.
  - Ids don't always have a version number (`gemini-helium`), so list every `## ` heading instead of searching for `gemini-[0-9]`.
  - One curl of the redirected pricing URL once returned an unrelated (OpenAI) page — check the body contains "gemini" before parsing, and refetch if not.
  - Live, Omni (video), and Robotics models also have text prices — skip them unless the user asks.

## Perplexity
- Pricing: https://docs.perplexity.ai/docs/getting-started/pricing (no longer has Sonar or per-model token prices)
- Agent API models + per-token prices: https://docs.perplexity.ai/docs/agent-api/models (append `.md` for raw)
- Legacy Sonar prices: https://docs.perplexity.ai/docs/legacy/sonar/models/{id} (not in llms.txt/sitemap)
- Changelog: https://docs.perplexity.ai/docs/resources/changelog (moved from /changelog)
- Migration guide: https://docs.perplexity.ai/docs/agent-api/migrate-from-sonar/overview
- Gotchas:
  - Sonar Chat Completions support ended 2026-09-27; sync/streaming requests are reformulated as Agent API requests (billing rate undocumented). As of 2026-12-29 (still no billing statement for reformulated requests) the repo keeps legacy `sonar*` plus Perplexity-hosted `perplexity/*` Agent API models; resold OpenAI/Anthropic/Google/xAI models are skipped as duplicates. Re-check whether to drop legacy Sonar.
  - Agent API effort levels (formerly presets) have no own price; they bill at the underlying model's rate.
  - In the models page `.md`, table rows start with `> |`. Its HTML also holds Orchestrator-only ids (`perplexity/deepseek-v4.1-flash*`) that the Agent API doesn't serve: skip.
  - Token prices exclude per-request search fees and Deep Research extras (citation/reasoning tokens, search queries). The calculator only models tokens.

## Groq
- Models + prices: https://console.groq.com/docs/models (`.md` version is the easiest to parse; groq.com/pricing now redirects to the homepage with no table)
- Deprecations: https://console.groq.com/docs/deprecations
- Gotchas:
  - Catalog churns fast — most Llama models were shut down for self-serve in 2026; remaining ones are "Contact Sales" (skip).
  - Contact Sales models can still sit under "Production Models", so check for a dollar price too.
  - Only include Production models; Preview models are excluded per the README.
