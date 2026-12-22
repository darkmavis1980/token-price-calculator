---
name: verify-app
description: Use after changing this project's code, and before starting a refactor, to run or check the app for real - e.g. "check it still works", "test the UI", "did any price change?", "run the server", "take a screenshot". Runs both test suites and clippy, compares every price and estimate with a snapshot from before the change, and drives both web pages in Chrome.
---

# Verify the app

Tests don't know the right prices or see the layout, so check those here. Pick the steps that match the change. Write temporary files to the session's scratchpad, called `$OUT` below, never to the repo.

## 1. Before a refactor: snapshot

Do this before the first edit, on the old code:

```sh
cargo build --features server
(BIND_ADDR=127.0.0.1:3988 exec ./target/debug/calculator-server) > "$OUT/server.log" 2>&1 & SERVER=$!
sleep 1
python3 .claude/skills/verify-app/scripts/snapshot.py save http://127.0.0.1:3988 "$OUT/before.json"
kill $SERVER
```

Use port 3988, because the maintainer often has their own server on 3000. Stop only the server you started.

## 2. Tests and lint

```sh
cargo test
cargo test --features server
cargo clippy --all-targets --features server
```

Plain `cargo test` skips the server, so run both.

## 3. Compare the snapshot

Start the new build as in step 1, save `after.json`, then:

```sh
python3 .claude/skills/verify-app/scripts/snapshot.py diff "$OUT/before.json" "$OUT/after.json"
```

It exits 1 if a value changed or disappeared. New fields and models are listed but aren't failures. After a price update, the changed lines should be exactly the ones you meant to change.

## 4. Drive the web UI

Needs Google Chrome and `playwright-core`. Install it outside the repo, which has no `package.json` on purpose:

```sh
npm install --prefix "$OUT/pw" playwright-core
NODE_PATH="$OUT/pw/node_modules" node .claude/skills/verify-app/scripts/browser-check.cjs http://127.0.0.1:3988 "$OUT"
```

It checks both pages (flows, long-context prices, bad input, small screens, large text, page errors), exits 1 on a failure, and saves screenshots to `$OUT`. Look at the screenshots too: a passing script doesn't mean the page looks right. It covers Chrome only, so say that Safari, Firefox and real phones weren't tested.

## 5. README screenshots

`docs/images/` holds screenshots of both pages. If the look changed, retake the affected ones with the same URL and window size, and mention it in the summary.
