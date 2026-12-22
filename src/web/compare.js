// The compare page: the same traffic priced on several models. Shared helpers live in common.js.
"use strict";

const MAX_MODELS = 20; // same limit as POST /v1/compare
const STORAGE_KEY = "compare-models";

const els = {
  addModel: $("add-model"),
  addButton: $("add-button"),
  addHint: $("add-hint"),
  result: document.querySelector(".result"),
  title: $("result-title"),
  summary: $("summary"),
  ranking: $("ranking"),
  announcer: $("announcer"),
  status: $("status"),
  version: $("version"),
};

let catalog = []; // [{ provider, models: [{ id, ... }] }], every entry in the price list
let chosen = []; // [{ provider, model }] with base ids. The first one is the baseline
let compareTimer = null;
let compareSeq = 0;

// "groq/openai/gpt-oss-120b": provider keys have no slash, model ids can
const toKey = ({ provider, model }) => `${provider}/${model}`;
function fromKey(key) {
  const slash = key.indexOf("/");
  return { provider: key.slice(0, slash), model: key.slice(slash + 1) };
}

// Long-context entries are left out of the picker: the server applies them by prompt size
function baseId(models, id) {
  const base = id.replace(/-\d+k$/, "");
  return base !== id && models.some((m) => m.id === base) ? base : id;
}

// The listed base model for a reference from the URL, or null if it isn't in the price list
function resolve({ provider, model }) {
  const entry = catalog.find((p) => p.provider === provider);
  if (!entry || !entry.models.some((m) => m.id === model)) return null;
  return { provider, model: baseId(entry.models, model) };
}

function unique(refs) {
  const seen = new Map(refs.map((ref) => [toKey(ref), ref]));
  return [...seen.values()];
}

function showStatus(message, stale = true) {
  els.status.textContent = message;
  els.status.hidden = !message;
  els.result.classList.toggle("is-stale", Boolean(message) && stale);
}

function loadStored() {
  try {
    const keys = JSON.parse(sessionStorage.getItem(STORAGE_KEY));
    return Array.isArray(keys) ? keys.map((key) => fromKey(String(key))) : [];
  } catch (_) {
    return []; // storage is blocked or holds something else
  }
}

function store() {
  try {
    sessionStorage.setItem(STORAGE_KEY, JSON.stringify(chosen.map(toKey)));
  } catch (_) {
    // Storage is blocked: the URL still has the list
  }
}

// A shared link lists its models (m=...). Coming from the estimate page there is only that page's
// model: it becomes the baseline of the last comparison, or of each provider's first model.
// Returns the ids that are no longer in the price list.
function chooseInitialModels(params) {
  const linked = params.getAll("m").map(fromKey);
  if (linked.length > 0) {
    chosen = unique(linked.map(resolve).filter(Boolean)).slice(0, MAX_MODELS);
    const missing = linked.filter((ref) => !resolve(ref)).map((ref) => ref.model);
    if (chosen.length > 0) return missing;
  }
  let models = loadStored().map(resolve).filter(Boolean);
  if (models.length === 0) {
    models = catalog.filter((p) => p.models.length > 0).map((p) => ({ provider: p.provider, model: p.models[0].id }));
  }
  const current = resolve({ provider: params.get("provider"), model: params.get("model") });
  chosen = unique(current ? [current, ...models] : models).slice(0, MAX_MODELS);
  return linked.map((ref) => ref.model);
}

function fillPicker() {
  const taken = new Set(chosen.map(toKey));
  const groups = catalog.map(({ provider, models }) => {
    const group = document.createElement("optgroup");
    group.label = providerName(provider);
    for (const { id } of models) {
      const key = toKey({ provider, model: id });
      if (baseId(models, id) !== id || taken.has(key)) continue;
      group.append(new Option(id, key));
    }
    return group;
  });
  els.addModel.replaceChildren(...groups.filter((group) => group.children.length > 0));

  const full = chosen.length >= MAX_MODELS;
  els.addModel.disabled = els.addButton.disabled = full || els.addModel.options.length === 0;
  els.addHint.textContent = full
    ? `That's the limit of ${MAX_MODELS} models. Remove one to add another.`
    : "Long-context prices are applied for you when the prompt is big enough.";
}

function element(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function formatPercentLess(ratio) {
  const percent = (1 - ratio) * 100;
  if (percent < 1) return "under 1% less";
  // Rounded down near the top, so a model that costs something is never "100% less"
  return `${percent > 99 ? Math.floor(percent * 10) / 10 : Math.round(percent)}% less`;
}

function formatTimes(ratio) {
  if (ratio < 1.01) return "under 1% more";
  return `${ratio.toLocaleString("en-US", { maximumFractionDigits: ratio < 10 ? 2 : 0 })}x the cost`;
}

// The ratio check ignores floating-point noise between equal prices
function costsTheSame(row) {
  return row.cost_ratio === null ? row.cost_difference === 0 : Math.abs(row.cost_ratio - 1) < 1e-9;
}

function differenceText(row) {
  if (row.is_baseline) return "Baseline";
  if (costsTheSame(row)) return "Same cost as the baseline";
  const amount = formatUsd(Math.abs(row.cost_difference));
  return row.cost_difference < 0
    ? `Saves ${amount} (${formatPercentLess(row.cost_ratio)})`
    : `Costs ${amount} more (${formatTimes(row.cost_ratio)})`;
}

function rowButton(label, model, onClick) {
  const button = element("button", "button-quiet button-small", label);
  button.type = "button";
  button.setAttribute("aria-label", `${label}: ${model}`);
  button.addEventListener("click", onClick);
  return button;
}

function renderRow(row, highestCost) {
  const ref = { provider: row.provider, model: row.base_model };
  const item = element("li", row.is_baseline ? "rank is-baseline" : "rank");

  const head = element("div", "rank-head");
  const name = element("div", "rank-name");
  name.append(element("span", "rank-model", row.base_model), element("span", "rank-provider", providerName(row.provider)));
  head.append(name, element("span", "rank-cost", formatUsd(row.total_cost)));

  // Same colours as the brick wall: blue for prompt cost, purple for completion cost. The bar only
  // repeats the amounts written under it, so nothing depends on telling the colours apart.
  const bar = element("div", "bar");
  bar.setAttribute("aria-hidden", "true");
  const split = element("p", "rank-split");
  for (const [part, label, cost] of [["prompt", "Prompt", row.input.cost], ["completion", "Completion", row.output.cost]]) {
    if (cost > 0) {
      const segment = element("span", `bar-${part}`);
      segment.style.width = `${(cost / highestCost) * 100}%`;
      bar.append(segment);
    }
    const swatch = element("span", `swatch swatch-${part}`);
    swatch.setAttribute("aria-hidden", "true");
    const amount = element("span", "rank-part");
    amount.append(swatch, `${label} ${formatUsd(cost)}`);
    split.append(amount, " ");
  }

  const foot = element("div", "rank-foot");
  const actions = element("div", "rank-actions");
  if (!row.is_baseline) {
    actions.append(rowButton("Make baseline", row.base_model, () => {
      chosen = unique([ref, ...chosen]);
      update(`${row.base_model} is now the baseline.`);
    }));
  }
  actions.append(rowButton("Remove", row.base_model, () => {
    chosen = chosen.filter((other) => toKey(other) !== toKey(ref));
    update(`Removed ${row.base_model}.`);
  }));
  foot.append(element("span", "rank-difference", differenceText(row)), actions);

  item.append(head, bar, split);
  if (row.model !== row.base_model) {
    item.append(element("p", "hint", `Billed at the long-context price (${row.model}).`));
  }
  item.append(foot);
  return item;
}

// What the ranking means for someone using the baseline model today
function summaryText(rows) {
  if (rows.length === 0) return "Add a model to start comparing.";
  if (rows.length === 1) return "Add another model to compare.";
  const cheapest = rows[0];
  const baseline = rows.find((row) => row.is_baseline);
  if (baseline.total_cost === 0) return "Nothing to pay with these numbers.";
  if (costsTheSame(cheapest)) return `${baseline.base_model} is already the lowest price here`;
  return `Switching from ${baseline.base_model} to ${cheapest.base_model} saves ${formatUsd(-cheapest.cost_difference)}`;
}

function render(rows) {
  const highestCost = rows.length > 0 ? rows[rows.length - 1].total_cost : 0;
  els.summary.textContent = summaryText(rows);
  els.ranking.replaceChildren(...rows.map((row) => renderRow(row, highestCost)));
}

// Keep the comparison in the address bar, so it can be bookmarked or shared
function saveToUrl(values, baseline) {
  const params = new URLSearchParams(values);
  const back = new URLSearchParams(baseline ? { provider: baseline.provider, model: baseline.model, ...values } : values);
  carryOver("nav-estimate", "/", back);
  for (const ref of chosen) params.append("m", toKey(ref));
  // Slashes are safe in a query string, and the ids stay readable
  history.replaceState(null, "", `${location.pathname}?${params.toString().replaceAll("%2F", "/")}`);
  store();
}

// Returns the new rows, or null if the comparison on screen wasn't updated
async function runCompare() {
  const seq = ++compareSeq;
  const counts = NUMBER_FIELDS.map(readCount);
  if (counts.includes(null)) {
    showStatus("Fix the highlighted field to update the comparison.");
    return null;
  }
  const [prompt, completion, requests] = counts;
  try {
    const rows = chosen.length === 0 ? [] : await getJson("/v1/compare", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ models: chosen, prompt_tokens: prompt, completion_tokens: completion, requests }),
    });
    if (seq !== compareSeq) return null; // a newer request is on its way
    render(rows);
    showStatus("");
    saveToUrl({ prompt, completion, requests }, rows.find((row) => row.is_baseline));
    return rows;
  } catch (err) {
    if (seq === compareSeq) showStatus(`Couldn't update the comparison: ${err.message}.`);
    return null;
  }
}

// Screen readers hear one short message per change instead of the whole rebuilt list
function announce(message) {
  els.announcer.textContent = message;
}

// After the list of models changes; `change` says how, for screen readers. The rows are rebuilt, so a button that had the focus is gone:
// move the focus to the heading above them.
async function update(change) {
  const hadFocus = els.ranking.contains(document.activeElement);
  clearTimeout(compareTimer);
  fillPicker();
  const rows = await runCompare();
  if (rows && change) announce(`${typeof change === "function" ? change(rows) : change} ${summaryText(rows)}`);
  if (hadFocus && !els.ranking.contains(document.activeElement)) els.title.focus({ preventScroll: true });
}

// After a number changes
async function recalculate() {
  const rows = await runCompare();
  if (rows) announce(summaryText(rows));
}

function addSelected() {
  if (els.addButton.disabled || !els.addModel.value) return;
  const added = fromKey(els.addModel.value);
  chosen = unique([...chosen, added]);
  update((rows) => {
    const row = rows.find((r) => r.provider === added.provider && r.base_model === added.model);
    return `Added ${added.model}, ${formatUsd(row.total_cost)}.`;
  });
}

async function init() {
  const params = new URLSearchParams(location.search);
  for (const field of NUMBER_FIELDS) {
    if (params.has(field)) $(field).value = params.get(field);
  }

  try {
    const [models, health] = await Promise.all([getJson("/v1/models"), getJson("/health")]);
    catalog = models;
    els.version.textContent = `Prices are compiled into token_calculator v${health.version}, so they change only when the server is updated.`;
  } catch (err) {
    showStatus(`Couldn't load the price list: ${err.message}. Check that the server is running, then reload the page.`);
    return;
  }

  const missing = chooseInitialModels(params);
  await update();
  if (missing.length > 0 && els.status.hidden) {
    showStatus(`Not in the price list, so left out: ${missing.join(", ")}.`, false);
  }

  els.addButton.addEventListener("click", addSelected);
  for (const field of NUMBER_FIELDS) {
    $(field).addEventListener("input", () => {
      clearTimeout(compareTimer);
      compareTimer = setTimeout(recalculate, ESTIMATE_DELAY_MS);
    });
  }

  // Enter in a field recalculates instead of reloading the page
  $("compare-form").addEventListener("submit", (event) => {
    event.preventDefault();
    clearTimeout(compareTimer);
    recalculate();
  });
}

init();
