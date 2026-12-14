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

**As of 2026-12-13: Cóndor is in early development with no public release yet. In this repo the Rust core of the filter works and is tested; no Android or iOS app exists yet.**

**Works today** (on `main`, CI green):

- [`condor-domain`](crates/condor-domain/): domain normalization, 8-byte SHA-256 hashes, `ThreatList` and `match_domain` (checks parent domains, never blocks official domains), `BlockSignal`. Requirements CO-1 to CO-3.
- [`condor-dns`](crates/condor-dns/): parses DNS queries and writes blocking answers, with tests on packets recorded from the Windows DNS client and c-ares and on mutated packets.
- [`condor-engine`](crates/condor-engine/): `check_domain`, `record_block` and `flush_signals` with a bounded signal buffer. Requirement CO-5 (partly: no real sink yet) and the "allow" default of CO-6.
- CI: [`rust.yml`](.github/workflows/rust.yml) (fmt, clippy `-D warnings`, test, cargo deny) and [`security.yml`](.github/workflows/security.yml) (gitleaks, weekly advisories).
- 41 tests pass with `cargo test` (21 domain, 15 DNS, 5 engine).

**In progress** (open issues; none has code on `main` beyond what is listed above):

- [#3](https://github.com/proyecto-condor/condor-apps/issues/3): `condor-engine` and `condor-adapters`. `sync_list`, the adapters and the signed fixtures are still missing. Open question: which exact bytes are signed and the byte order of the `u64` hash.
- [#2](https://github.com/proyecto-condor/condor-apps/issues/2): workspace and `condor-domain`. `ListDelta::apply`, the workspace dependency test and the benchmark are the remaining items (a `match_domain` benchmark file exists; no result is published).

**Not started / next**:

- [#5](https://github.com/proyecto-condor/condor-apps/issues/5): Android app (`VpnService`, `condor-ffi`, single screen, block page). `android/`, `ios/`, `crates/condor-ffi` and `crates/condor-adapters` hold only a README or an empty crate.
- [#6](https://github.com/proyecto-condor/condor-apps/issues/6): end-to-end tests and a low-end device measurement (a measurement protocol is drafted in the issue; `tests/e2e` is empty).
- [#7](https://github.com/proyecto-condor/condor-apps/issues/7): closed beta plan.
- [#8](https://github.com/proyecto-condor/condor-apps/issues/8): iOS blocking prototype and ADR.

**Try it today**: there is no app to install. You can run the core's tests:

```sh
git clone https://github.com/proyecto-condor/condor-apps && cd condor-apps
cargo test
```

| Repo | State as of 2026-12-13 (from its GitHub) |
|---|---|
| [`condor-apps`](https://github.com/proyecto-condor/condor-apps) | This repo: core crates `condor-domain`, `condor-dns`, `condor-engine` merged; no app, no release. |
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
- [ ] **Stage 3 · Shield.** Apps for Android, iOS and desktop that block in the background, and a site to download them and check links. *Started: the core of this repo; the apps themselves are not.*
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
