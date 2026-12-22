// Front end for the token_calculator HTTP API. Same origin, no dependencies.
// Shared helpers live in common.js, the brick wall (billWall) in game.js.
"use strict";

const els = {
  provider: $("provider"),
  model: $("model"),
  modelPrice: $("model-price"),
  result: document.querySelector(".result"),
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
  status: $("status"),
  version: $("version"),
};

const tokenFormat = new Intl.NumberFormat("en-US");

let models = []; // [{ id, input_per_million, output_per_million }] for the selected provider
let estimateTimer = null;
let estimateSeq = 0;

function showStatus(message) {
  els.status.textContent = message;
  els.status.hidden = !message;
  els.result.classList.toggle("is-stale", Boolean(message));
}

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

// Long-context entries carry a threshold suffix, e.g. gpt-6.3-astra-272k
function tierThreshold(id) {
  const match = /-(\d+)k$/.exec(id);
  return match ? Number(match[1]) * 1000 : null;
}

function selectedModel() {
  return models.find((m) => m.id === els.model.value) || null;
}

function showModelPrice() {
  const model = selectedModel();
  if (!model) {
    els.modelPrice.textContent = "";
    return;
  }
  let text = `${formatUsd(model.input_per_million)} per 1M prompt tokens, ${formatUsd(model.output_per_million)} per 1M completion tokens.`;
  const threshold = tierThreshold(model.id);
  if (threshold) {
    text += ` Long-context price: use it only when prompts exceed ${tokenFormat.format(threshold)} tokens.`;
  }
  els.modelPrice.textContent = text;
}

// Nothing switches tiers automatically, so point it out when the prompt size calls for it
function updateTierHint(promptTokens) {
  const current = els.model.value;
  const longEntry = models.find((m) => {
    const threshold = tierThreshold(m.id);
    return threshold && m.id === `${current}-${threshold / 1000}k` && promptTokens > threshold;
  });
  if (!longEntry) {
    els.tierHint.hidden = true;
    return;
  }
  const threshold = tierThreshold(longEntry.id);
  els.tierHintText.textContent = `Prompts over ${tokenFormat.format(threshold)} tokens are billed at the long-context price (${formatUsd(longEntry.input_per_million)} / ${formatUsd(longEntry.output_per_million)} per 1M).`;
  els.tierSwitch.textContent = "Use long-context price";
  els.tierSwitch.dataset.model = longEntry.id;
  els.tierHint.hidden = false;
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
  if (counts.includes(null) || !model) {
    showStatus(counts.includes(null) ? "Fix the highlighted field to update the estimate." : "");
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

function scheduleEstimate() {
  clearTimeout(estimateTimer);
  estimateTimer = setTimeout(runEstimate, ESTIMATE_DELAY_MS);
}

async function loadModels(provider, preferredModel) {
  els.model.disabled = true;
  models = await getJson(`/v1/providers/${encodeURIComponent(provider)}/models`);
  const selected = models.some((m) => m.id === preferredModel) ? preferredModel : models[0] && models[0].id;
  fillSelect(
    els.model,
    models.map((m) => ({ value: m.id, label: m.id })),
    selected
  );
  showModelPrice();
}

async function init() {
  const params = new URLSearchParams(location.search);
  for (const field of NUMBER_FIELDS) {
    if (params.has(field)) $(field).value = params.get(field);
  }

  try {
    const [providers, health] = await Promise.all([getJson("/v1/providers"), getJson("/health")]);
    els.version.textContent = `Prices are compiled into token_calculator v${health.version}, so they change only when the server is updated.`;

    const provider = providers.includes(params.get("provider")) ? params.get("provider") : providers[0];
    fillSelect(
      els.provider,
      providers.map((p) => ({ value: p, label: providerName(p) })),
      provider
    );
    await loadModels(provider, params.get("model"));
    await runEstimate();
  } catch (err) {
    showStatus(`Couldn't load the price list: ${err.message}. Check that the server is running, then reload the page.`);
  }

  els.provider.addEventListener("change", async () => {
    try {
      await loadModels(els.provider.value, null);
      await runEstimate();
    } catch (err) {
      showStatus(`Couldn't load models for ${providerName(els.provider.value)}: ${err.message}.`);
    }
  });

  els.model.addEventListener("change", () => {
    showModelPrice();
    runEstimate();
  });

  for (const field of NUMBER_FIELDS) {
    $(field).addEventListener("input", scheduleEstimate);
  }

  // Enter in a field recalculates instead of reloading the page
  $("estimate-form").addEventListener("submit", (event) => {
    event.preventDefault();
    clearTimeout(estimateTimer);
    runEstimate();
  });

  els.tierSwitch.addEventListener("click", () => {
    els.model.value = els.tierSwitch.dataset.model;
    showModelPrice();
    runEstimate();
    els.model.focus();
  });
}

init();
