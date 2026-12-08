#!/usr/bin/env bash
# Write the stable preview debug keystore from CI secrets.
# The private key stays in GitHub secrets and, on a maintainer machine, in
# gitignored android/preview-debug.keystore. It is not a release or Play key.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
KEYSTORE="$ROOT/android/preview-debug.keystore"
PROPS="$ROOT/android/preview-debug.signing.properties"

if [[ -n "${MYCENA_PREVIEW_DEBUG_KEYSTORE_B64:-}" ]]; then
  if [[ -z "${MYCENA_PREVIEW_DEBUG_KEY_PASSWORD:-}" ]]; then
    echo "preview keystore secret is set but MYCENA_PREVIEW_DEBUG_KEY_PASSWORD is empty" >&2
    exit 1
  fi
  umask 077
  mkdir -p "$ROOT/android"
  printf '%s' "$MYCENA_PREVIEW_DEBUG_KEYSTORE_B64" | base64 -d > "$KEYSTORE"
  printf 'password=%s\n' "$MYCENA_PREVIEW_DEBUG_KEY_PASSWORD" > "$PROPS"
  exit 0
fi

if [[ -n "${CI:-}" || -n "${GITHUB_ACTIONS:-}" ]]; then
  echo "CI preview builds need MYCENA_PREVIEW_DEBUG_KEYSTORE_B64 and MYCENA_PREVIEW_DEBUG_KEY_PASSWORD." >&2
  echo "Without them each runner signs with a new debug key and Android refuses the update." >&2
  exit 1
fi
