# Mycena Architecture

Current layout (2026-08). The stack is **Android-first** with a shared Rust mesh core. This is not a CLI-only MVP.

## Workspace crates

| Crate | Role |
|-------|------|
| `mycena-core` | Crypto, wire formats, at-rest vault, protocol IDs (L0) |
| `mycena-l0-facade` | Stable app-facing re-exports of L0 (`EncKey`, invites, wipe helpers) |
| `mycena-node` | libp2p node, gossip, custody DTN, ingest (L1) |
| `mycena-l1-facade` | Stable node API (`NodeHandle`, `WireMessage`) |
| `mycena-app` | Chat, contacts, loopback HTTP API, mini-app bridge host (L3) |
| `mycena-miniapp` | Manifests, bundles, wasmtime sandbox (L2) |
| `mycena-coin` | Experimental local MeshCoin ledger (preview only) |
| `mycena-ffi` | UniFFI for Android (and future iOS) |
| `mycena-cli` | Operator CLI + loopback API |
| `mycena-desktop` | Tauri desktop host |
| `mycena-relay` | Public libp2p relay + token-gated `/status` |
| `mycena-sim` | MycenaLab simulations / CI gates |
| `miniapp-sdk` | CLI tools for mini-app bundles (lint, hash) |

Layer rules: [adr/005-layer-cargo-boundaries.md](./adr/005-layer-cargo-boundaries.md). Enforced by `scripts/check-layer-boundaries.sh` (includes CLI and relay). `mycena-ffi` and `mycena-sim` are **not** checked yet: the FFI imports `mycena-core` and `mycena-node` directly, so the facade boundary does not hold for the Android host today.

## Mobile hosts

Android (Kotlin/Compose + UniFFI) is the **shipping** beta host. iOS is a SwiftUI shell over the same UniFFI contract — Simulator/device scaffolding exists; it is **not** App Store ready. Desktop uses native Rust in Tauri (not UniFFI).

- [MOBILE_PLATFORMS.md](./MOBILE_PLATFORMS.md)
- [adr/001-mobile-host-architecture.md](./adr/001-mobile-host-architecture.md)
- [../ios/README.md](../ios/README.md)

## Runtime flow

1. Host boots an ed25519 identity (at-rest vault; Android Keystore/StrongBox-backed master when available).
2. libp2p listens (TCP/QUIC); mDNS discovers LAN peers; optional BLE / Wi-Fi Direct / relay circuit.
3. Direct chat is fail-closed until an encryption public key is known; gossip is signed at the envelope layer.
4. Store-and-forward uses sled with TTL; custody DTN is experimental.
5. Loopback HTTP API (CLI) requires a bearer token; panic wipe only deletes the configured node directory.

## Tradeoffs

- **libp2p** — composable discovery; large dependency surface (see [DEPENDENCY_RISK.md](./DEPENDENCY_RISK.md)).
- **sled 0.34** — embedded KV; effectively unmaintained; migration planned.
- **mDNS** — LAN-only; Internet path needs relay or QR.
- **MeshCoin / WASM / WebRTC** — preview or experimental; not beta security claims.

Deeper: [CONNECT.md](./CONNECT.md) · [THREAT_MODEL.md](./THREAT_MODEL.md) · [KNOWN_LIMITATIONS.md](./KNOWN_LIMITATIONS.md)
