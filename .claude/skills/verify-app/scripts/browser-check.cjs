// Drives both pages of a running server in Chrome. Expectations come from the server's own price
// list, so a price update doesn't break this script.
//   NODE_PATH=<dir>/node_modules node browser-check.cjs http://127.0.0.1:3988 <screenshot dir>
const path = require("node:path");
const { chromium } = require("playwright-core");

const [base, out] = process.argv.slice(2);
if (!base || !out) {
  console.error("usage: browser-check.cjs <server url> <screenshot dir>");
  process.exit(2);
}

let failures = 0;
function check(name, ok, detail = "") {
  if (!ok) failures += 1;
  console.log(`${ok ? "ok  " : "FAIL"} ${name}${ok || detail === "" ? "" : `: ${detail}`}`);
}

async function open(context, url) {
  const page = await context.newPage();
  page.on("pageerror", (error) => check(`no script errors on ${url}`, false, error.message));
  page.on("console", (message) => {
    if (message.type() === "error") check(`no console errors on ${url}`, false, message.text());
  });
  await page.goto(base + url);
  await settle(page);
  return page;
}

// Longer than the typing delay, plus one request
const settle = (page) => page.waitForTimeout(500);
const rows = (page) => page.locator(".rank");
const sidewaysScroll = (page, width) => page.evaluate((w) => document.documentElement.scrollWidth - w, width);

async function estimatePage(browser, tier) {
  const page = await open(await browser.newContext({ viewport: { width: 1360, height: 1300 } }), "/");
  check("estimate: shows a total", (await page.textContent("#total")).startsWith("$"));
  await page.screenshot({ path: path.join(out, "estimate.png") });

  await page.selectOption("#provider", tier.provider);
  await page.selectOption("#model", tier.base_model);
  await page.fill("#prompt", String(tier.long_context_threshold));
  await settle(page);
  check("estimate: no long-context hint at the threshold", !(await page.isVisible("#tier-hint")));
  await page.fill("#prompt", String(tier.long_context_threshold + 1));
  await settle(page);
  check("estimate: long-context hint above it", await page.isVisible("#tier-hint"));
  await page.click("#tier-switch");
  await settle(page);
  check("estimate: hint button picks the long-context entry", (await page.inputValue("#model")) === tier.id);

  await page.fill("#requests", "-4");
  await settle(page);
  check("estimate: bad number is reported", await page.isVisible("#requests-error"));
  await page.fill("#requests", "10");
  await page.press("#requests", "Enter");
  await settle(page);
  check("estimate: recovers from a bad number", !(await page.isVisible("#status")));

  await page.click("#game-play");
  check("game: starts", (await page.textContent("#game-play")) === "Stop game");
  await page.keyboard.press("Escape");
  check("game: Escape stops it", (await page.textContent("#game-play")) === "Play your bill");

  await page.click("#nav-compare");
  await settle(page);
  const baseline = await page.textContent(".is-baseline .rank-model");
  check("nav: the estimated model becomes the baseline", baseline === tier.base_model, baseline);
  check("nav: numbers carry over", (await page.inputValue("#requests")) === "10");
  check("compare: long-context price is applied", (await page.textContent(".is-baseline")).includes(tier.id));
}

async function comparePage(browser, catalog) {
  const page = await open(await browser.newContext({ viewport: { width: 1360, height: 1000 } }), "/compare");
  check("compare: starts with one model per provider", (await rows(page).count()) === catalog.length);
  await page.screenshot({ path: path.join(out, "compare.png"), fullPage: true });

  const added = (await page.inputValue("#add-model")).split("/").slice(1).join("/");
  await page.click("#add-button");
  await settle(page);
  check("compare: adds a model", (await rows(page).count()) === catalog.length + 1);
  check("compare: announces it", (await page.textContent("#announcer")).startsWith(`Added ${added}`));
  const costs = (await page.locator(".rank-cost").allTextContents()).map((c) => Number(c.replace(/[$,]/g, "")));
  check("compare: cheapest first", costs.every((c, i) => i === 0 || costs[i - 1] <= c), costs.join());

  await page.click(`[aria-label="Make baseline: ${added}"]`);
  await settle(page);
  check("compare: changes the baseline", (await page.textContent(".is-baseline .rank-model")) === added);
  const shared = page.url();
  await page.click(`[aria-label="Remove: ${added}"]`);
  await settle(page);
  check("compare: removes a model", (await rows(page).count()) === catalog.length);
  check("compare: focus moves to the heading", (await page.evaluate(() => document.activeElement.id)) === "result-title");

  const other = await open(await browser.newContext(), shared.slice(base.length));
  check("compare: a shared link shows the same list", (await rows(other).count()) === catalog.length + 1);
  const gone = await open(await browser.newContext(), "/compare?m=openai/no-such-model");
  check("compare: says when a linked model is gone", (await gone.textContent("#status")).includes("no-such-model"));
}

async function smallScreens(browser, catalog) {
  // The longest ids with billion-dollar totals
  const ids = catalog.flatMap(({ provider, models }) => models.map((m) => `${provider}/${m.base_model}`));
  const longest = [...new Set(ids)].sort((a, b) => b.length - a.length).slice(0, 3);
  const query = `?prompt=300000&completion=9000&requests=90000000&${longest.map((id) => `m=${id}`).join("&")}`;
  for (const url of ["/", "/compare"]) {
    const context = await browser.newContext({ viewport: { width: 320, height: 800 }, hasTouch: true });
    const page = await open(context, url + query);
    check(`${url}: fits a 320px screen`, (await sidewaysScroll(page, 320)) <= 0);
    await page.screenshot({ path: path.join(out, `mobile${url === "/" ? "-estimate" : "-compare"}.png`), fullPage: true });
    await page.setViewportSize({ width: 360, height: 800 });
    await page.evaluate(() => (document.documentElement.style.fontSize = "200%"));
    await settle(page);
    check(`${url}: fits 360px with text at 200%`, (await sidewaysScroll(page, 360)) <= 0);

    const contrast = await open(await browser.newContext({ forcedColors: "active" }), url);
    await contrast.screenshot({ path: path.join(out, `contrast${url === "/" ? "-estimate" : "-compare"}.png`) });
  }
}

(async () => {
  const catalog = await (await fetch(`${base}/v1/models`)).json();
  const tier = catalog
    .flatMap(({ provider, models }) => models.map((m) => ({ provider, ...m })))
    .find((m) => m.long_context_threshold);
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    await Promise.all([estimatePage(browser, tier), comparePage(browser, catalog), smallScreens(browser, catalog)]);
  } finally {
    await browser.close();
  }
  console.log(failures === 0 ? "all checks passed" : `${failures} failed`);
  process.exit(failures === 0 ? 0 : 1);
})();
