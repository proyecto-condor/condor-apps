<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-dark.png">
    <img src=".github/assets/banner.png" width="830" alt="Proyecto Cóndor · condor-apps: El escudo en tu celular">
  </picture>
</p>

<p align="center">
  <b>Un mundo sin fraude.</b><br>
  Invisible, free protection against phishing and malware,<br>
  for the people nobody else protects.
</p>

<p align="center">
  <img alt="MIT license" src="https://img.shields.io/badge/license-MIT-E4484A?style=flat-square">
  <img alt="Status: early development" src="https://img.shields.io/badge/status-early%20development-2B2B2E?style=flat-square">
  <img alt="Starting in Colombia and Ecuador" src="https://img.shields.io/badge/starting%20in-Colombia%20%C2%B7%20Ecuador-F59792?style=flat-square">
  <img alt="Made with Rust" src="https://img.shields.io/badge/made%20with-Rust-18181A?style=flat-square&logo=rust">
  <img alt="PRs welcome" src="https://img.shields.io/badge/PRs-welcome-2EA043?style=flat-square">
</p>

<p align="center">
  <a href="#project-status">Project status</a> ·
  <a href="#why">Why</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#ecosystem">Ecosystem</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="#join-us">Join us</a>
</p>

---

<a id="project-status"></a>

## Project status

**As of 2026-12-13: Cóndor is in early development with no public release yet. In this repo the Rust core of the filter works and is tested, and the iOS app exists (dark, Liquid Glass, local block notifications, an SMS filter and opt-in contribution of rare domains): built and tested in the iOS Simulator in mock mode, not yet run on an iPhone. Android is paused ([ADR 0008](docs/adr/0008-ios-first-android-paused.md)).**

**Works today** (on `main`):

- [`condor-domain`](crates/condor-domain/): domain normalization, 8-byte SHA-256 hashes, `ThreatList` and `match_domain` (checks parent domains, never blocks official domains), `BlockSignal`, `ListSnapshot`, `DailyBlocks`, today's blocked sites and block-notice throttling; registrable domains by the Public Suffix List, `extract_links` (SMS text, defanged and obfuscated forms included), the rare-domain rule and the popular-domains set. Requirements CO-1 to CO-3.
- [`condor-dns`](crates/condor-dns/): parses DNS queries and writes blocking answers, with tests on packets recorded from the Windows DNS client and c-ares and on mutated packets.
- [`condor-engine`](crates/condor-engine/): `check_domain`, `record_block`, `flush_signals` and `sync_list` (whole lists, no signature yet); `contribute_visit`, `submit_candidates` and `classify_message`. CO-4 partly, CO-5 and CO-6.
- [`condor-adapters`](crates/condor-adapters/): file list store (atomic write and rename), list source from a file shipped with the app, local signal sink (nothing leaves the device), candidate queue and seen store (bounded, cross-process lock), HTTP candidate sink for `POST /ingestion/submit-candidates` and a local one for mock mode, system clock; each with a fake.
- [`condor-ffi`](crates/condor-ffi/): UniFFI bridge (`CondorCore`: start, handle DNS packet, relay answer, sync, status, stop) and IP/UDP framing. Core memory: 11.5 MB peak with a 1,000,000-entry list (macOS, [measurement](crates/condor-ffi/README.md#memory)).
- [`ios/`](ios/): SwiftUI app (one power control, glass status, a settings sheet), a `NEPacketTunnelProvider` extension that carries only DNS and posts a local notification per block ([ADR 0009](docs/adr/0009-ios-local-dns-packet-tunnel.md)), and an SMS filter extension that sends messages with listed links to Junk, offline. Opt-in "Enviar sitios nuevos para revisión" ([ADR 0010](docs/adr/0010-opt-in-contribution-of-rare-domains-and-sms-links.md)), off by default. `tools/build-ios-xcframework.sh` builds the core for iOS.
- CI: [`rust.yml`](.github/workflows/rust.yml) (fmt, clippy `-D warnings`, test, cargo deny), [`ios.yml`](.github/workflows/ios.yml) (xcframework + simulator build) and [`security.yml`](.github/workflows/security.yml) (gitleaks, weekly advisories).
- 157 Rust tests pass with `cargo test`, plus one iOS UI test in mock mode.

**Verified in the iOS Simulator (mock mode)**: the app builds and runs; turning protection on starts the real Rust core in the app, which loads the shipped test list, answers seven fake queries, blocks a late one a few seconds later and posts its notification, and reports 3 blocked today, the last block, list version 1 and today's sync date; with the opt-in on, the core counts one rare domain for review and sends nothing (no internet socket opened, checked with `lsof`). The generic iOS device build compiles (unsigned).

**Not verified yet (needs a real iPhone and a team with the Network Extension capability)**: the VPN permission prompt, the packet tunnel itself, blocking in Safari and other apps, forwarding to `1.1.1.1`, notifications posted from the tunnel, the SMS filter, uploads of rare domains (also waiting for `condor-backend` to serve `/ingestion/submit-candidates`), the extensions' memory and the added DNS latency ([#8](https://github.com/proyecto-condor/condor-apps/issues/8)).

**In progress** (open issues):

- [#3](https://github.com/proyecto-condor/condor-apps/issues/3): signed lists. The Ed25519 verifier, the HTTP list source and the signed fixtures wait for the decision on which bytes are signed and the byte order of the `u64` hash. Until then the app ships [`tests/fixtures/lists/test-list.txt`](tests/fixtures/lists/test-list.txt) (four reserved `*.test` domains): it blocks nothing real.
- [#2](https://github.com/proyecto-condor/condor-apps/issues/2): workspace and `condor-domain`. `ListDelta::apply`, the workspace dependency test and the benchmark are the remaining items.
- [#8](https://github.com/proyecto-condor/condor-apps/issues/8): iOS validation on a device.

**Not started / paused**:

- [#5](https://github.com/proyecto-condor/condor-apps/issues/5): Android app, paused ([ADR 0008](docs/adr/0008-ios-first-android-paused.md)). `android/` holds only READMEs.
- [#6](https://github.com/proyecto-condor/condor-apps/issues/6): end-to-end tests and a low-end device measurement (`tests/e2e` is empty).
- [#7](https://github.com/proyecto-condor/condor-apps/issues/7): closed beta plan.

**Try it today**: there is no app to install. You can run the core's tests, or the iOS app in the simulator in mock mode ([how](ios/README.md)):

```sh
git clone https://github.com/proyecto-condor/condor-apps && cd condor-apps
cargo test
tools/build-ios-xcframework.sh && open ios/Condor.xcodeproj   # scheme "Condor (Mocks)"
```

### Screenshots

iPhone 17 Pro simulator, mock mode (`-CondorMocks YES`), `*.test` domains only. Blocking, the SMS filter and uploads run in extensions and need a real iPhone.

| Off | Connecting | On |
|---|---|---|
| <img src=".github/assets/screenshots/ios-off.png" width="230" alt="Cóndor on iOS: protection off, one power control"> | <img src=".github/assets/screenshots/ios-connecting.png" width="230" alt="Cóndor on iOS: Activando, the ring turns"> | <img src=".github/assets/screenshots/ios-on.png" width="230" alt="Cóndor on iOS: protection on, last block login[.]pagos-banco[.]test, 3 sites blocked today, list version 1"> |

| Block notification | Blocked today | Settings |
|---|---|---|
| <img src=".github/assets/screenshots/ios-notification.png" width="230" alt="Cóndor on iOS: notification Sitio bloqueado, login[.]pagos-banco[.]test"> | <img src=".github/assets/screenshots/ios-blocked.png" width="230" alt="Cóndor on iOS: today's blocked sites, defanged"> | <img src=".github/assets/screenshots/ios-settings.png" width="230" alt="Cóndor on iOS: settings sheet with the opt-in and the SMS filter"> |

| Repo | State as of 2026-12-13 (from its GitHub) |
|---|---|
| [`condor-apps`](https://github.com/proyecto-condor/condor-apps) | This repo: Rust core and the iOS app (simulator-verified in mock mode, not yet on a device); Android paused; no release. |
| [`condor-datos`](https://github.com/proyecto-condor/condor-datos) | Latest release [v0.2.0](https://github.com/proyecto-condor/condor-datos/releases/tag/v0.2.0): 368 phishing sites in Colombia and Ecuador. |
| [`condor-backend`](https://github.com/proyecto-condor/condor-backend) | Merged: seeded brands, abuse report planning/sending, brand alert subscriptions. Open: ingestion, analysis, distribution (signed lists), open-data export, end-to-end tests. No release. |
| [`condor-web`](https://github.com/proyecto-condor/condor-web) | Merged: search, site pages, report, companies, guides, downloads page, strict CSP. Open: 8 issues (deployment, e2e, content, accessibility). No release. |
| [`condor-desktop`](https://github.com/proyecto-condor/condor-desktop) | Docs and folder READMEs only, no code; 4 open issues (resolver, service, block page, MSI installer). No release. |

## 📱 This repository: `condor-apps`

Cóndor's apps for **Android** and **iOS**: the shield that lives in people's pockets.

| | |
|---|---|
| **What it does** | Checks every domain before the phone connects and blocks phishing sites and malicious downloads. |
| **How** | A **Rust** core shared across platforms, with a minimal native layer to filter traffic (a local VPN with DNS filtering on Android, a *Network Extension* on iOS). The detail is defined in the spec. |
| **Privacy** | The threat list is downloaded to the phone and checking is local. Browsing history never leaves the device. |
| **Experience** | Install, accept one permission, done. No accounts, no sign-up, no screens to check. |
| **Goal** | Work on a low-end Android without the user noticing any difference in battery or data. |

📚 **Docs:** [architecture](docs/architecture.md) · [first-scope spec](docs/specs/) · [decisions (ADR)](docs/adr/) · [code rules](CLAUDE.md)

<a id="why"></a>

## 🦅 Why it exists

Attacking has never been this cheap.

Today, an open-source tool with a language model takes a URL and works out on its own how to break into it. Cloning a bank's page takes minutes. Registering a fake domain for the water utility, the power company or a digital wallet costs less than a lunch, and that same day it is already arriving over WhatsApp.

Before, the time, effort and money an attack required did not pay off. **With AI, the math always favors the criminal.**

Companies have security teams, firewalls and insurance. Your mom does not. Neither do your grandfather, the corner shopkeeper or the young person buying their first phone. They are the easiest target, and they are the ones we want to protect.

**Proyecto Cóndor is that: a group of people who want to reduce fraud.**

<p align="center">
  <i>The Andean condor is the national bird of Colombia and Ecuador.<br>It flies high, sees far and looks after its territory.</i>
</p>

<a id="how-it-works"></a>

## ✨ How it works

Cóndor acts on two fronts at once.

```mermaid
flowchart LR
    A["🌐 New domains<br/>and reports"] --> B["📥 Ingestion"]
    B --> C["🧠 AI analyzer"]
    C --> D[("🗂️ Open threat<br/>database")]
    D --> E["📱💻 Cóndor apps<br/>Android · iOS · PC"]
    D --> F["📣 Automatic reports<br/>brands · Cloudflare · Google · prosecutors"]
    E -. "blocked domain<br/>(anonymous)" .-> B
```

| 🛡️ **Direct shield** | 📣 **Indirect effect** |
|---|---|
| A free app for Android, iOS and desktop that runs in the background. | Every detected threat is reported automatically. |
| Blocks phishing pages before they load. | The impersonated brand is notified. |
| Blocks downloads of viruses, trojans and fake installers. | Providers such as Cloudflare and Google are told so they block it at the DNS and browser level. |
| Asks for nothing. Shows nothing. It just works. | A formal complaint is filed with the prosecutor's office. |

**We don't need millions of users.** As long as a few people have Cóndor installed, every site we block for them is reported and ends up going down for everyone, with or without the app.

## 💎 Principles

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>👻 Invisible</h3>
      Install it and forget it. No buttons, no dashboards, no scary alerts. The best protection is the one you don't have to understand.
    </td>
    <td width="50%" valign="top">
      <h3>🎁 Free, forever</h3>
      No subscriptions, no "premium" version, no ads. Nobody makes money from this.
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>🔒 Your browsing is yours</h3>
      Checking happens on your device. Your history never leaves it; the only thing reported, anonymously, is the malicious domain that was blocked.
    </td>
    <td valign="top">
      <h3>📖 Open data</h3>
      Every blocked domain has public source and evidence. Any internet provider, bank or company can use the database to protect their own people.
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>🪶 Lightweight</h3>
      Made in Rust to save battery, memory and data. Designed for the low-end phone, not the latest model.
    </td>
    <td valign="top">
      <h3>🎯 Focused</h3>
      Phishing and malware. Nothing else. Do one thing and do it very well.
    </td>
  </tr>
</table>

## 🎯 Scope

| ✅ What we do | ❌ What we don't do (for now) |
|---|---|
| Block phishing sites | Fact-check news or fight disinformation |
| Block URLs that download viruses, trojans or fake APKs | Be a full antivirus |
| Automatically report every threat | Parental control or ad blocking |
| Publish the threat database, open and with evidence | Sell data, subscriptions or ads |
| Start in 🇨🇴 Colombia and 🇪🇨 Ecuador | Ask the user to do anything |

<a id="ecosystem"></a>

## 🧩 The ecosystem

| Repository | What it holds | |
|---|---|---|
| [`condor-apps`](https://github.com/proyecto-condor/condor-apps) | Mobile apps for Android and iOS | 📍 **you are here** |
| [`condor-desktop`](https://github.com/proyecto-condor/condor-desktop) | Desktop app for Windows, macOS and Linux |  |
| [`condor-web`](https://github.com/proyecto-condor/condor-web) | Website: downloads, fraudulent-site search, reports and companies |  |
| [`condor-backend`](https://github.com/proyecto-condor/condor-backend) | Ingestion, AI analyzer, API and reporting system |  |
| [`condor-datos`](https://github.com/proyecto-condor/condor-datos) | The open threat database: every site with brand, date and source |  |

<a id="roadmap"></a>

## 🗺️ Roadmap

Stages are project-wide. A checked box means the stage is done; none is yet. Progress inside this repo is in [Project status](#project-status).

- [ ] **Stage 0 · Foundations.** Technical spec, GitHub organization, repositories, rules and assigned issues. *Mostly in place: repos, rules, specs and issues exist.*
- [ ] **Stage 1 · Ingestion.** Detect newly registered domains that impersonate brands and store them in a central repository. *Open: [condor-backend#6](https://github.com/proyecto-condor/condor-backend/issues/6).*
- [ ] **Stage 2 · AI analyzer.** Visit each suspicious site and decide, with evidence, whether it is fraud or malware. *Open: [condor-backend#7](https://github.com/proyecto-condor/condor-backend/issues/7).*
- [ ] **Stage 3 · Shield.** Apps for Android, iOS and desktop that block in the background, and a site to download them and check links. *Started: the core of this repo and the iOS app (not yet validated on a device); Android and desktop are not.*
- [ ] **Stage 4 · Reports.** Automatic reports to brands, providers and authorities, and a public subscription so any company receives its brand's alerts. *Started in [condor-backend](https://github.com/proyecto-condor/condor-backend/pulls?q=is%3Apr+is%3Amerged).*
- [ ] **Stage 5 · Partners.** Companies, internet providers and institutions that integrate the open database.

<a id="join-us"></a>

## 🙌 Join us

- **🧑‍💻 Code.** Take an issue labeled `bienvenida` and read the [project rules](CONTRIBUTING.md).
- **🔎 Report a fake site.** Open an issue in [`condor-datos`](https://github.com/proyecto-condor/condor-datos/issues/new/choose) with the defanged URL: `hxxps://sitio-falso[.]com`.
- **🏢 Is your company being impersonated?** Soon you will be able to subscribe to your brand's alerts. Meanwhile, open an issue and we will contact you.
- **📢 Spread the word.** Tell someone. The next victim could be in your family.

## 🔐 Security

Found a vulnerability? Don't open a public issue: follow our [security policy](SECURITY.md).

## 📄 License

[MIT](LICENSE). Use it, improve it and share it.

---

<p align="center">
  <img src=".github/assets/logo.svg" width="96" alt="Cóndor"><br>
  <sub>Made in the Andes by people who believe in <b>un mundo sin fraude</b>.</sub>
</p>
