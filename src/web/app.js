// Front end for the token_calculator HTTP API. Same origin, no dependencies.
// Shared helpers live in common.js, the brick wall (billWall) in game.js.
"use strict";

const els = {
  provider: $("provider"),
  model: $("model"),
  modelPrice: $("model-price"),
  total: $("total"),
  totalContext: $("total-context"),
  promptTokens: $("prompt-tokens"),
  promptCost: $("prompt-cost"),
  completionTokens: $("completion-tokens"),
  completionCost: $("completion-cost"),
  totalTokens: $("total-tokens"),
  tierHint: $("tier-hint"),
  tierHintText: $("tier-hint-text"),
  tierSwitch: $("tier-switch"),
};

const tokenFormat = new Intl.NumberFormat("en-US");

let catalog = null; // the whole price list, see loadCatalog
let models = []; // the selected provider's part of it
let estimateSeq = 0;

function fillSelect(select, items, selected) {
  select.replaceChildren(
    ...items.map(({ value, label }) => {
      const option = document.createElement("option");
      option.value = value;
      option.textContent = label;
      option.selected = value === selected;
      return option;
    })
  );
  select.disabled = items.length === 0;
}

function showModelPrice() {
  const model = models.find((m) => m.id === els.model.value);
  let text = `${formatUsd(model.input_per_million)} per 1M prompt tokens, ${formatUsd(model.output_per_million)} per 1M completion tokens.`;
  const threshold = model.long_context_threshold;
  if (threshold) {
    text += ` Long-context price: use it only when prompts exceed ${tokenFormat.format(threshold)} tokens.`;
  }
  els.modelPrice.textContent = text;
}

// This page prices exactly the model that is picked, so point out when the prompt size calls for
// the long-context price
function updateTierHint(promptTokens) {
  const current = els.model.value;
  const longEntry = models.find(
    (m) => m.id !== current && m.base_model === current && promptTokens > m.long_context_threshold
  );
  els.tierHint.hidden = !longEntry;
  if (!longEntry) return;
  els.tierHintText.textContent = `Prompts over ${tokenFormat.format(longEntry.long_context_threshold)} tokens are billed at the long-context price (${formatUsd(longEntry.input_per_million)} / ${formatUsd(longEntry.output_per_million)} per 1M).`;
  els.tierSwitch.textContent = "Use long-context price";
  els.tierSwitch.dataset.model = longEntry.id;
}

function renderEstimate(estimate) {
  const total = estimate.total_cost;
  els.total.textContent = formatUsd(total);
  // The score font is monospaced (1em per character), so CSS can size it to fit
  els.total.style.setProperty("--chars", els.total.textContent.length);
  els.totalContext.textContent = `${providerName(estimate.provider)} ${estimate.model}, ${tokenFormat.format(estimate.requests)} ${estimate.requests === 1 ? "request" : "requests"}`;

  billWall.setEstimate(total, estimate.input.cost, formatUsd);

  els.promptTokens.textContent = tokenFormat.format(estimate.input.num_tokens);
  els.promptCost.textContent = formatUsd(estimate.input.cost);
  els.completionTokens.textContent = tokenFormat.format(estimate.output.num_tokens);
  els.completionCost.textContent = formatUsd(estimate.output.cost);
  els.totalTokens.textContent = tokenFormat.format(estimate.total_tokens);
}

// Keep the current estimate in the address bar, so it can be bookmarked or shared
function saveToUrl(values) {
  const params = new URLSearchParams(values);
  history.replaceState(null, "", `${location.pathname}?${params}`);
  carryOver("nav-compare", "/compare", params);
}

async function runEstimate() {
  const counts = NUMBER_FIELDS.map(readCount);
  const model = els.model.value;
  if (counts.includes(null)) {
    showStatus("Fix the highlighted field to update the estimate.");
    return;
  }
  const [prompt, completion, requests] = counts;
  updateTierHint(prompt);

  const seq = ++estimateSeq;
  try {
    const estimate = await getJson("/v1/estimate", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        provider: els.provider.value,
        model,
        prompt_tokens: prompt,
        completion_tokens: completion,
        requests,
      }),
    });
    if (seq !== estimateSeq) return; // a newer request is on its way
    renderEstimate(estimate);
    showStatus("");
    saveToUrl({ provider: els.provider.value, model, prompt, completion, requests });
  } catch (err) {
    if (seq !== estimateSeq) return;
    showStatus(`Couldn't update the estimate: ${err.message}.`);
  }
}

function showModels(preferredModel) {
  models = catalog.find((p) => p.provider === els.provider.value).models;
  const selected = models.some((m) => m.id === preferredModel) ? preferredModel : models[0].id;
  fillSelect(
    els.model,
    models.map((m) => ({ value: m.id, label: m.id })),
    selected
  );
  showModelPrice();
}

async function init() {
  const params = new URLSearchParams(location.search);
  fillCountsFromUrl(params);
  catalog = await loadCatalog();
  if (!catalog) return;

  const linked = catalog.find((p) => p.provider === params.get("provider")) || catalog[0];
  fillSelect(
    els.provider,
    catalog.map(({ provider }) => ({ value: provider, label: providerName(provider) })),
    linked.provider
  );
  showModels(params.get("model"));

  els.provider.addEventListener("change", () => {
    showModels(null);
    runEstimate();
  });
  els.model.addEventListener("change", () => {
    showModelPrice();
    runEstimate();
  });
  els.tierSwitch.addEventListener("click", () => {
    els.model.value = els.tierSwitch.dataset.model;
    showModelPrice();
    runEstimate();
    els.model.focus();
  });
  watchCounts($("estimate-form"), runEstimate);
  runEstimate();
}

init();
