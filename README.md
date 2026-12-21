<p align="center">
  <img src="docs/assets/brand/mycena-banner.png" alt="Mycena — the everyday messenger that keeps working when the network doesn't" width="100%">
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-AGPL%20v3-blue.svg" alt="License: AGPL v3"></a>
  <img src="https://img.shields.io/badge/status-public%20technical%20beta-8AF0C0" alt="Status: public technical beta">
  <img src="https://img.shields.io/badge/platforms-Android%20%C2%B7%20macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-08120E" alt="Platforms: Android, macOS, Windows, Linux">
</p>

# Mycena

**Mycena is an open-source messenger that keeps working when the network doesn't.**
Phones and laptops connect directly over Bluetooth and Wi-Fi and pass end-to-end encrypted
messages from device to device, with no message server, no account and no phone number.
On the same network or over Bluetooth no server is involved at all; across the internet, one
optional relay helps devices find each other but never sees message content.

Like the glowing mycelium beneath a forest, the network is invisible until you need it:
during a power cut, a storm, an overloaded network at a big event, or an internet shutdown.

## Why an everyday app

A mesh network only helps in a crisis if enough people around you already have the app.
That is why Mycena is built to be useful **every day**: chat with friends and neighbours,
share a local bulletin board, coordinate a club or a street. When mobile data and the internet
disappear, the same app quietly switches to the phones nearby and carries on.

## What works today

| | Status |
|---|---|
| End-to-end encrypted chat and groups | Working (beta); groups share one key with no rotation when a member leaves |
| Automatic connection on the same Wi-Fi (mDNS) | Working; phone ↔ computer connection still unreliable |
| Direct Bluetooth Low Energy links between Android phones | Implemented; not yet hardware-verified ([test matrix](docs/HARDWARE_TEST_MATRIX.md) HV-06 / BLE-air open) |
| Direct Wi-Fi links (Wi-Fi Aware / Wi-Fi Direct) | Experimental prototype |
| Store-and-forward core for delayed delivery | Direct and one-hop delivery; three hops to an unknown peer does not deliver yet ([details](docs/KNOWN_LIMITATIONS.md#simulation-three-hop-delivery-to-an-unknown-peer-2026-11)) |
| Crisis mode: help requests and resource pins get priority | Core in place |
| Optional internet relay for finding peers across networks | Working; one relay today, so a single point of failure ([details](docs/RELAY_OPERATOR_GUIDE.md)) |
| Sandboxed mini-apps (MeshAid, local market, proximity) | Preview |
| Android app · desktop app (macOS, Windows, Linux) · iOS | Beta · experimental · groundwork |

**Next:** reliable delivery across many hops without a continuous connection, direct Wi-Fi
links (Wi-Fi Aware / Wi-Fi Direct) next to Bluetooth, a one-switch disaster profile, and field
tests with 10–50 devices from different manufacturers. See the [roadmap](docs/ROADMAP.md).

<p align="center">
  <img src="docs/assets/screenshots/android-sos.png" alt="Android app: emergency SOS screen with crisis mode, listening for help requests nearby and sending a short help request" width="260">
  &nbsp;&nbsp;
  <img src="docs/assets/screenshots/android-network.png" alt="Android app: network screen explaining how devices find each other, with QR code and NFC pairing" width="260">
</p>
<p align="center"><sub>Android preview (German interface): emergency SOS and crisis mode · how devices find each other</sub></p>

## Honest limits

Mycena is a **public technical beta**. It is not a replacement for emergency services, not a
security-audited tool, and not suitable against targeted surveillance or in hostile
environments. Hardware testing so far covers one device type. Call your local emergency number
when life or property is at risk.

| Scenario | Honest fit ([assessment](docs/BETA_SECURITY_ASSESSMENT.md)) |
|----------|-------------------------------------------------------------|
| LAN / internet outage among trained neighbours | **Limited** |
| Disaster or censorship via the default internet relay | **Limited** / **No** |
| Hostile country or targeted surveillance | **No** |

Details: [docs/KNOWN_LIMITATIONS.md](docs/KNOWN_LIMITATIONS.md) ·
[docs/HARDWARE_TEST_MATRIX.md](docs/HARDWARE_TEST_MATRIX.md) ·
[docs/THREAT_MODEL.md](docs/THREAT_MODEL.md).

MeshCoin is an **experimental research preview** of offline credits for small local
exchanges. It is not money, not an investment and not a cryptocurrency; see
[docs/MESHCOIN_POSITIONING.md](docs/MESHCOIN_POSITIONING.md).

## Project

- **Repositories:** this app · [mycena-relay](https://github.com/mycena-project/mycena-relay) (optional bootstrap relay)
- **Maintainer:** Alex — an independent, non-commercial open-source project
- **Contributing:** [CONTRIBUTING.md](CONTRIBUTING.md) · **Security:** [SECURITY.md](SECURITY.md)
- **Documentation overview:** [docs/README.md](docs/README.md) · **Governance:** [GOVERNANCE.md](GOVERNANCE.md) · **Contributor agreement:** [CLA.md](CLA.md)

## Requirements

### Android (primary beta target)

| Requirement | Detail |
|-------------|--------|
| **OS** | Android 8.0 (API 26) or newer (intended floor; tested so far on Android 17, Pixel 6) |
| **Network** | Wi‑Fi and/or mobile data for optional relay bootstrap; the LAN mesh works without internet |
| **Permissions** | Internet, notifications, optional camera (QR), location (BLE bootstrap, opt-in), Bluetooth (nearby discovery, opt-in) |

See [android/README.md](android/README.md) for build instructions.

**Future iOS:** native Swift shell over the same UniFFI contract — groundwork only; see [docs/MOBILE_PLATFORMS.md](docs/MOBILE_PLATFORMS.md) and [ios/README.md](ios/README.md).

### Desktop (Tauri)

macOS, Windows or Linux; ready-made installers are in [Try it](#desktop-computer-experimental). Experimental — same Rust mesh stack, linked **natively** in Tauri (not UniFFI). See [docs/MOBILE_PLATFORMS.md](docs/MOBILE_PLATFORMS.md) for Android vs desktop vs future iOS hosts.

## Try it

### Android phone

<img src="docs/assets/install/android-qr.png" alt="QR code: install Mycena on Android" width="160" align="right">

Scan the QR code with the phone camera, or open
**[mycena-project.github.io/Mycena/android](https://mycena-project.github.io/Mycena/android/)** on the phone.
The page always links to the newest preview and explains each step:

1. Tap **Download** and wait for the file (about 100 MB, Wi-Fi recommended).
2. Open the downloaded file. When Android asks, allow your browser to install apps (**Allow from this source**).
3. Tap **Install**. If Play Protect warns about an unknown app, choose **More details → Install anyway**
   (the preview is signed with a test key, not yet a store key).
4. Open Mycena and allow Bluetooth and nearby-devices access.

Needs Android 8 or newer. It is a technical preview and not on Google Play yet. No cable, no developer tools needed.
If Android says the package conflicts with an already installed version, uninstall the old preview first.
Previews before 0.1.79 were signed with a different test key each time. From 0.1.79 on, an update keeps the data on the phone.

<br clear="right">

### Desktop computer (experimental)

Download the file for your computer from the [newest preview release](https://github.com/mycena-project/Mycena/releases)
(section *Assets*):

| Computer | File | First start |
|----------|------|-------------|
| **Mac** (Apple Silicon, M1 or newer) | `…-macos-apple-silicon.dmg` | Three steps, see [first start on a Mac](#first-start-on-a-mac) below. |
| **Windows 10/11** | `…-windows.msi` | Double-click to install. If SmartScreen shows "Windows protected your PC": **More info → Run anyway**. Start Mycena from the Start menu. |
| **Linux** (Ubuntu, Debian) | `…-linux.deb` | `sudo apt install ./mycena-*-linux.deb`, then start *Mycena* from the app menu. |
| **Linux** (other) | `…-linux.AppImage` | Make it executable (file properties, or `chmod +x mycena-*.AppImage`) and double-click it. |

#### First start on a Mac

The app is not yet notarized by Apple. Without the second step, macOS refuses to open it and only offers
*Move to Trash* or *Done*.

1. Open the `.dmg` and drag **Mycena** into *Applications*.
2. Open *Terminal* (press ⌘ Space, type `Terminal`, press Return), paste this line and press Return:

   ```bash
   xattr -dr com.apple.quarantine /Applications/Mycena.app
   ```

   This removes the download block macOS puts on files from the browser, for this one app only.
3. Start Mycena from *Applications*. From now on it opens normally.

<p align="center">
  <img src="docs/assets/screenshots/desktop-sos.png" alt="Desktop app on macOS: emergency SOS screen with crisis mode and a short help request" width="720">
</p>

Devices on the same Wi-Fi find each other automatically. A direct connection between a phone and a computer is
not reliable yet ([known limitations](docs/KNOWN_LIMITATIONS.md)). Bluetooth mesh on the desktop is built in for macOS and Linux
(not on Windows) but has not been tested on hardware yet ([ADR 003](docs/adr/003-desktop-ble-and-disaster-mesh.md)).

<details>
<summary>Build and run the desktop app from source (developers)</summary>

Needs [Rust](https://rustup.rs) and [Node.js 20](https://nodejs.org); on Linux also
`libwebkit2gtk-4.1-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`.

```bash
make desktop-dev                     # start the app directly (development mode)

# or build installers into target/release/bundle/
cd crates/mycena-desktop/ui && npm ci && cd ..
npx @tauri-apps/cli@2 build
```

</details>

### Building the Android app yourself

| Artifact | How to build | Signing | Use |
|----------|--------------|---------|-----|
| **Development APK** | `make android-apk` (disk-guarded, see [docs/ANDROID_BUILD.md](docs/ANDROID_BUILD.md)) | Android debug key | Trying the app, development |
| **Technical Beta APK** | `./scripts/build-technical-beta-apk.sh` | Local Technical Beta keystore | Phone-to-phone sharing of the app |

Phone-to-phone sharing of the app itself needs the Technical Beta signing key, so it refuses a debug install.
Developers can also install over USB with `adb install -r mycena-*.apk`.
Details: [docs/TECHNICAL_BETA_ARTIFACT.md](docs/TECHNICAL_BETA_ARTIFACT.md).

> **License (AGPL-3.0-or-later):** Mycena is free software. If you modify and run it (or a [bootstrap relay](https://github.com/mycena-project/mycena-relay)) as a **network service**, you must offer corresponding source to users. See [LICENSE](LICENSE) and [RELEASING.md](RELEASING.md).

**CLI (developers):**

```bash
# Interactive node + HTTP API on :7760 (loopback, bearer token printed at start)
cargo run -p mycena-cli -- --api-port 7760

# Headless server (API only, no stdin)
cargo run -p mycena-cli -- --headless --api-port 7760

# Groups / panic wipe (offline). Wallet is experimental preview — not money.
cargo run -p mycena-cli -- group create "Neighborhood"
cargo run -p mycena-cli -- panic --yes --db .mycena-node
```

Start two terminals on the same LAN, exchange peer IDs, then `/chat <peer_id> hello` or `/broadcast mycena/chat hello`.

## Architecture (short)

```text
┌─────────────┐   Noise + Ed25519    ┌─────────────┐
│   Mycena    │◄──── libp2p ────────►│   Mycena    │
│    node     │   gossip / direct    │    node     │
└──────┬──────┘                      └──────┬──────┘
       │         store-and-forward          │
       │      (sled, TTL, hop limits)       │
       ▼                                    ▼
┌──────────────────────────────────────────────────┐
│ Mesh: mDNS (LAN) · Bluetooth LE · Wi-Fi Direct   │
│ (experimental) · QR invites · optional relay     │
│ Bootstrap: mycena-relay.fly.dev (optional)       │
└──────────────────────────────────────────────────┘
       │
       ▼
┌──────────────────────────────────────────────────┐
│ Crypto: X25519 + ChaCha20-Poly1305 (E2E chat)    │
│ Ed25519 message auth · groups use a shared key   │
│ Keys at rest: encrypted, key in Keystore/keyring │
│ (not hardware-bound; see SECURE_HARDWARE_STATUS) │
└──────────────────────────────────────────────────┘
```

- **Mesh layer** — libp2p with scoped gossip, bloom anti-entropy, reputation, and bounded relay fanout. Bluetooth is opt-in and not yet hardware-verified ([KNOWN_LIMITATIONS.md](docs/KNOWN_LIMITATIONS.md)). See [docs/network-hardening.md](docs/network-hardening.md) and [docs/DISCOVERY.md](docs/DISCOVERY.md).
- **Crypto** — direct messages encrypted when keys are known; signatures on envelopes. Partial forward secrecy via v1 Double Ratchet for 1:1 after prekey exchange; v0/groups remain static-key. Keys are encrypted at rest with a key held in Android Keystore / the OS keyring, but identity keys are not hardware-bound ([SECURE_HARDWARE_STATUS.md](docs/SECURE_HARDWARE_STATUS.md)). See [docs/SECURITY.md](docs/SECURITY.md).
- **Store-and-forward** — messages persist locally (sled) with TTL and priority; nodes relay for peers when paths exist.

Deeper design: [docs/architecture.md](docs/architecture.md) · [docs/CONNECT.md](docs/CONNECT.md)

## Contributing

The stabilisation phase of the beta (August to November 2026) is complete; work now follows the
[roadmap](docs/ROADMAP.md). Bug reports, device test results, translations and documentation fixes are
especially welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

**Security:** report vulnerabilities through [private vulnerability reporting](https://github.com/mycena-project/Mycena/security/advisories/new), not via public issues. See [SECURITY.md](SECURITY.md).

## License

Copyright (C) 2026 the Mycena authors, see [NOTICE](NOTICE).

Licensed under [GNU Affero General Public License v3.0 or later](LICENSE) (AGPL-3.0-or-later). Network users interacting with modified versions over a network may request corresponding source per the license.

## More documentation

The current description of the project is the [roadmap](docs/ROADMAP.md) and
[known limitations](docs/KNOWN_LIMITATIONS.md). The table below is the rest of
the front door. The full index is [docs/README.md](docs/README.md). Records from
the stabilisation freeze (August to November 2026) are in
[docs/archive/](docs/archive/README.md).

| Topic | Doc |
|-------|-----|
| User-facing security | [docs/security-for-users.md](docs/security-for-users.md) |
| Known limitations | [docs/KNOWN_LIMITATIONS.md](docs/KNOWN_LIMITATIONS.md) |
| Roadmap | [docs/ROADMAP.md](docs/ROADMAP.md) |
| Threat model | [docs/THREAT_MODEL.md](docs/THREAT_MODEL.md) |
| Store-and-forward design | [docs/CUSTODY_DTN.md](docs/CUSTODY_DTN.md) |
| Hardware tested so far | [docs/HARDWARE_TEST_MATRIX.md](docs/HARDWARE_TEST_MATRIX.md) |
| Open security debt | [docs/SECURITY_DEBT_REGISTER.md](docs/SECURITY_DEBT_REGISTER.md) |
| Everything else | [docs/README.md](docs/README.md) |

## CI

Rust: [`.github/workflows/ci.yml`](.github/workflows/ci.yml) · Android: [`.github/workflows/android-ci.yml`](.github/workflows/android-ci.yml) · **Release (tag `v*.*.*`):** [`.github/workflows/release.yml`](.github/workflows/release.yml) — APK + desktop + SHA256SUMS. See [RELEASING.md](RELEASING.md).

Rust tests without a local toolchain: `docker compose --profile rust run --rm rust-tests` ([docker-compose.yml](docker-compose.yml)).
