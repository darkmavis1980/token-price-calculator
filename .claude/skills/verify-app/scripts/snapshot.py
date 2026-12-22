#!/usr/bin/env python3
"""Record every price and estimate the API returns, and compare two recordings.

  snapshot.py save http://127.0.0.1:3988 before.json
  snapshot.py diff before.json after.json      # exits 1 if a value changed or disappeared
"""
import json
import sys
import urllib.error
import urllib.request

# Around each long-context threshold
PROMPT_SIZES = (1_000, 100_000, 100_001, 200_000, 200_001, 272_000, 272_001)


def call(base, path, body=None):
    request = urllib.request.Request(
        base + path,
        data=json.dumps(body).encode() if body else None,
        headers={"content-type": "application/json"},
    )
    try:
        with urllib.request.urlopen(request, timeout=10) as response:
            return json.load(response)
    except urllib.error.HTTPError as error:
        return {"status": error.code, "body": json.load(error)}


def save(base, path):
    providers = call(base, "/v1/models")
    result = {"providers": call(base, "/v1/providers")}
    for entry in providers:
        provider = entry["provider"]
        for model in entry["models"]:
            ref = {"provider": provider, "model": model["id"]}
            key = f"{provider}/{model['id']}"
            result[f"{key} price"] = call(base, f"/v1/providers/{provider}/models/{model['id']}")
            for size in PROMPT_SIZES:
                numbers = {"prompt_tokens": size, "completion_tokens": 700, "requests": 33}
                result[f"{key} estimate {size}"] = call(base, "/v1/estimate", {**ref, **numbers})
                result[f"{key} compare {size}"] = call(base, "/v1/compare", {"models": [ref], **numbers})
    for provider, model in (("nope", "x"), ("openai", "no-such-model")):
        ref = {"provider": provider, "model": model}
        numbers = {"prompt_tokens": 1, "completion_tokens": 1, "requests": 1}
        result[f"error {provider}/{model} price"] = call(base, f"/v1/providers/{provider}/models/{model}")
        result[f"error {provider}/{model} estimate"] = call(base, "/v1/estimate", {**ref, **numbers})
        result[f"error {provider}/{model} compare"] = call(base, "/v1/compare", {"models": [ref], **numbers})
    with open(path, "w") as file:
        json.dump(result, file, indent=1)
    print(f"saved {sum(len(p['models']) for p in providers)} models, {len(result)} responses")


def flatten(value, path=""):
    if isinstance(value, (dict, list)) and value:
        items = value.items() if isinstance(value, dict) else enumerate(value)
        for key, child in items:
            yield from flatten(child, f"{path} > {key}" if path else str(key))
    else:
        yield path, value


def diff(before_path, after_path):
    with open(before_path) as a, open(after_path) as b:
        before, after = dict(flatten(json.load(a))), dict(flatten(json.load(b)))
    broken = [f"changed  {k}: {v} -> {after[k]}" for k, v in before.items() if k in after and after[k] != v]
    broken += [f"missing  {k} (was {v})" for k, v in before.items() if k not in after]
    added = [k for k in after if k not in before]
    print("\n".join(broken[:60]))
    if len(broken) > 60:
        print(f"... and {len(broken) - 60} more")
    print(f"{len(broken)} changed or missing, {len(added)} new, {len(before)} values compared")
    if added:
        print("new, for example:", ", ".join(added[:5]))
    return 1 if broken else 0


if __name__ == "__main__":
    if len(sys.argv) != 4 or sys.argv[1] not in ("save", "diff"):
        sys.exit(__doc__)
    if sys.argv[1] == "save":
        save(sys.argv[2].rstrip("/"), sys.argv[3])
    else:
        sys.exit(diff(sys.argv[2], sys.argv[3]))
