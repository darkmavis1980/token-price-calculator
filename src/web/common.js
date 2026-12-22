// Shared by the estimate page (app.js) and the compare page (compare.js), loaded before them.
"use strict";

const PROVIDER_NAMES = {
  openai: "OpenAI",
  google: "Google",
  perplexity: "Perplexity",
  groq: "Groq",
  anthropic: "Anthropic",
};

const NUMBER_FIELDS = ["prompt", "completion", "requests"];
const TYPING_DELAY_MS = 250;

const $ = (id) => document.getElementById(id);

const usd2 = new Intl.NumberFormat("en-US", { style: "currency", currency: "USD", minimumFractionDigits: 2, maximumFractionDigits: 2 });
const usdSmall = new Intl.NumberFormat("en-US", { style: "currency", currency: "USD", minimumFractionDigits: 2, maximumFractionDigits: 6 });

// Same rule as the CLI: sub-cent amounts keep enough decimals to not read as zero
function formatUsd(value) {
  return value !== 0 && Math.abs(value) < 0.01 ? usdSmall.format(value) : usd2.format(value);
}

function providerName(key) {
  return PROVIDER_NAMES[key] || key;
}

async function getJson(url, options) {
  const response = await fetch(url, options);
  let body = null;
  try {
    body = await response.json();
  } catch (_) {
    // Non-JSON body, e.g. an nginx error page
  }
  if (!response.ok) {
    const message = body && body.error ? body.error : `request failed with status ${response.status}`;
    throw new Error(message);
  }
  return body;
}

// Accepts "1000", "1,000", "1 000" or "1_000". Returns a number, or an error message.
function readCount(field) {
  const input = $(field);
  const error = $(`${field}-error`);
  const raw = input.value.replace(/[\s,_]/g, "");
  let message = "";
  let value = null;

  if (raw === "") {
    message = "Enter a number, 0 or more.";
  } else if (!/^\d+$/.test(raw)) {
    message = "Use whole numbers only, without decimals or minus signs.";
  } else {
    value = Number(raw);
    if (!Number.isSafeInteger(value)) {
      message = "This number is too large to estimate.";
      value = null;
    }
  }

  error.textContent = message;
  error.hidden = !message;
  input.setAttribute("aria-invalid", message ? "true" : "false");
  return value;
}

// Point a nav link at the other page with the current values, so nothing has to be typed twice
function carryOver(linkId, path, params) {
  $(linkId).href = `${path}?${params}`;
}

// A message under the result. `stale` dims the result, because it no longer matches the inputs.
function showStatus(message, stale = true) {
  $("status").textContent = message;
  $("status").hidden = !message;
  document.querySelector(".result").classList.toggle("is-stale", Boolean(message) && stale);
}

function fillCountsFromUrl(params) {
  for (const field of NUMBER_FIELDS) {
    if (params.has(field)) $(field).value = params.get(field);
  }
}

// Calls `callback` shortly after typing stops in a number field, or at once on Enter
let countsTimer = null;
function watchCounts(form, callback) {
  for (const field of NUMBER_FIELDS) {
    $(field).addEventListener("input", () => {
      clearTimeout(countsTimer);
      countsTimer = setTimeout(callback, TYPING_DELAY_MS);
    });
  }
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    clearTimeout(countsTimer);
    callback();
  });
}

// The whole price list, [{ provider, models: [{ id, base_model, ... }] }], or null after showing
// why it couldn't be loaded
async function loadCatalog() {
  try {
    const [catalog, health] = await Promise.all([getJson("/v1/models"), getJson("/health")]);
    $("version").textContent = `Prices are compiled into token_calculator v${health.version}, so they change only when the server is updated.`;
    return catalog;
  } catch (err) {
    showStatus(`Couldn't load the price list: ${err.message}. Check that the server is running, then reload the page.`);
    return null;
  }
}
