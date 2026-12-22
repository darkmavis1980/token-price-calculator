#!/usr/bin/env bash
# Installs a released calculator-server and restarts the service. Also rolls back:
# just pass an older tag. If the new version isn't healthy, the previous one is restored.
#
# Install once: sudo install -m 0755 deploy/update.sh /usr/local/bin/update-calculator
# Usage:        sudo update-calculator v0.25.1
# .github/workflows/deploy.yml runs the same command over SSH after each release.
set -euo pipefail

REPO="darkmavis1980/token-price-calculator"
BIN="/usr/local/bin/calculator-server"
SERVICE="calculator-server"
HEALTH_URL="http://127.0.0.1:3300/health"

TAG="${1:-}"
if ! [[ "$TAG" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "Usage: update-calculator v0.25.1" >&2
  exit 1
fi

healthy() { # healthy [version]: up, and reporting that version if one is given
  local body
  for _ in $(seq 10); do
    sleep 1
    body="$(curl -fsS --max-time 2 "$HEALTH_URL" 2>/dev/null)" || continue
    if [[ -z "${1:-}" || "$body" == *"\"version\":\"$1\""* ]]; then
      echo "$body"
      return 0
    fi
  done
  return 1
}

FILE="token_calculator-$TAG-$(uname -m)-unknown-linux-gnu.tar.gz"
URL="https://github.com/$REPO/releases/download/$TAG"

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
cd "$TMP"

echo "Downloading $FILE"
curl -fsSL --retry 3 -O "$URL/$FILE"
curl -fsSL --retry 3 -O "$URL/SHA256SUMS"
sha256sum --check --ignore-missing SHA256SUMS
tar -xzf "$FILE" calculator-server

if [[ -f "$BIN" ]]; then cp -p "$BIN" "$TMP/previous"; fi

echo "Installing $TAG"
install -m 0755 calculator-server "$BIN"
if systemctl restart "$SERVICE" && healthy "${TAG#v}"; then
  echo "Deployed $TAG"
  exit 0
fi

echo "$TAG is not healthy, see: journalctl -u $SERVICE" >&2
if [[ -f "$TMP/previous" ]]; then
  echo "Restoring the previous version" >&2
  install -m 0755 "$TMP/previous" "$BIN"
  if systemctl restart "$SERVICE" && healthy; then
    echo "The previous version is running again" >&2
  else
    echo "The previous version did not start either" >&2
  fi
fi
exit 1
