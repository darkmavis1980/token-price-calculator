---
paths:
  - "src/web/**"
---

# Web UI decisions

These were chosen on purpose, so keep them unless asked to change them:

- **Look:** 80s arcade, very neon, in black, purple and blue. Design linters flag the glow as a generic style. Here it is the brief.
- **Colour meaning:** blue (`--prompt`) is always prompt tokens and purple (`--completion`) is always completion tokens, on both pages. The two are almost equally bright, so always write the amounts in text too.
- **Plain by design:** no framework, build step, template system or third-party request. The nav is repeated in both HTML files because that is simpler than templating two pages.
- **Few requests:** the nginx sample allows bursts of 20 requests per visitor. Load data in one call (`/v1/models`) instead of one per provider.
- **No jumps:** elements filled in after loading reserve their height (`#model-price`, `.summary`).

Check these when the layout changes; each one has broken before:

- Billion-dollar totals and the longest Perplexity ids on a 320px screen.
- Text at 200% on a 360px screen: no sideways scrolling.
- High-contrast mode (`forced-colors`): the bars, the current nav link and the game paddle stay visible.
- Touch targets of at least 44px under `pointer: coarse`.
- On the compare page, focus moves to the heading after a row is removed, and `#announcer` says what changed.
