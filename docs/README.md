# Mycena documentation

The current description of the project is three documents:

| Document | What it is |
|---|---|
| [../README.md](../README.md) | What Mycena is, what works today, and what it does not claim |
| [ROADMAP.md](ROADMAP.md) | The six-month plan (M1–M6) |
| [KNOWN_LIMITATIONS.md](KNOWN_LIMITATIONS.md) | Honest limits of the public technical beta |

On questions of status or schedule, those three win. The pages below keep the design, the security model, and how to build the beta.

## Design

| Document | What it covers |
|---|---|
| [architecture.md](architecture.md) | Layers, crates, and how a message travels |
| [adr/](adr/) | Architecture decision records |
| [CONNECT.md](CONNECT.md) | How two devices connect |
| [CONNECTIVITY_MODES.md](CONNECTIVITY_MODES.md) | LAN, Bluetooth, relay, and offline modes |
| [CUSTODY_DTN.md](CUSTODY_DTN.md) | Store-and-forward design that roadmap milestone M2 hardens |
| [DISASTER_MESH_ROADMAP.md](DISASTER_MESH_ROADMAP.md) | Long-horizon disaster design. The schedule is the roadmap above |
| [LEVEL0_ROADMAP.md](LEVEL0_ROADMAP.md) | Design from the first desktop and Android chat toward an offline mesh. The schedule is the roadmap above |
| [ECOSYSTEM.md](ECOSYSTEM.md) | The app repository and the relay repository |
| [research-notes.md](research-notes.md) | Lessons from Briar, Serval, and other mesh projects |

## Security and privacy

| Document | What it covers |
|---|---|
| [THREAT_MODEL.md](THREAT_MODEL.md) | Adversaries, assets, and trust boundaries |
| [security-for-users.md](security-for-users.md) | Plain-language guidance for users |
| [BETA_SECURITY_ASSESSMENT.md](BETA_SECURITY_ASSESSMENT.md) | Honest fit of the beta, scenario by scenario |
| [../SECURITY.md](../SECURITY.md) | How to report a vulnerability |
| [SECURITY.md](SECURITY.md) | Cryptographic design of messages and sessions |
| [SECURITY_DEBT_REGISTER.md](SECURITY_DEBT_REGISTER.md) | Open security debt |
| [ACCEPTED_SECURITY_RESIDUALS.md](ACCEPTED_SECURITY_RESIDUALS.md) | Risks accepted for the beta |
| [SECURITY_ASSUMPTIONS.md](SECURITY_ASSUMPTIONS.md) | Assumptions behind those risks |
| [PRIVACY_ROADMAP.md](PRIVACY_ROADMAP.md) | Plans for metadata protection |
| [DEPENDENCY_RISK.md](DEPENDENCY_RISK.md) | Third-party advisories and how they are handled |
| [legal/privacy-policy.html](legal/privacy-policy.html) | Privacy policy |

## Mini-apps and offline credits

| Document | What it covers |
|---|---|
| [miniapp-guide.md](miniapp-guide.md) | Writing a mini-app |
| [MINIAPP_SECURITY_ARCHITECTURE.md](MINIAPP_SECURITY_ARCHITECTURE.md) | Sandbox, with the [permission model](MINIAPP_PERMISSION_MODEL.md) |
| [MESHCOIN_POSITIONING.md](MESHCOIN_POSITIONING.md) | Offline credits as a research preview |
| [REGULATORY_DESIGN_NOTES.md](REGULATORY_DESIGN_NOTES.md) | Design constraints for offline credits |

## Build, test, and operate

| Document | What it covers |
|---|---|
| [ANDROID_BUILD.md](ANDROID_BUILD.md) | Building the Android app |
| [MOBILE_PLATFORMS.md](MOBILE_PLATFORMS.md) | Android, desktop, and iOS hosts |
| [HARDWARE_TEST_MATRIX.md](HARDWARE_TEST_MATRIX.md) | Devices tested so far, with the [runbook](HARDWARE_TEST_RUNBOOK.md) |
| [MYCENALAB.md](MYCENALAB.md) | Simulator |
| [RELAY_OPERATOR_GUIDE.md](RELAY_OPERATOR_GUIDE.md) | Running a bootstrap relay |
| [RELEASE_INTEGRITY.md](RELEASE_INTEGRITY.md) | Reproducible builds and release signing |
| [FUZZING.md](FUZZING.md) | Fuzz targets |

## Archive

The stabilisation freeze (29 August to 25 November 2026), the July 2026 implementation audit, and the completed first-half roadmap are in [archive/](archive/README.md). They are the evidence from that period. The backlog is the [roadmap](ROADMAP.md).
