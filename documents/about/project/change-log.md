---
title: "Change Log"
date: 2026-DEC-14
author: "Mark Shaffer"
description: "Release history and ecosystem milestones across codemelted_js, codemelted_rs, codemelted_pwsh, and the codemelted.dev PWA."
tags: [Software Engineering, Developer, Programmer, ACM, IEEE]
image: "https://codemelted.dev/assets/images/logo-codemelted-dev.png"
twitter_site: "@CodeMeltedDEV"
---

<cm-page-header title="Change Log"></cm-page-header>

Release history and ecosystem milestones across `codemelted_js`, `codemelted_rs`, `codemelted_pwsh`, and the `codemelted.dev` site.

### Versioning Scheme

Releases follow a calendar-aware semantic scheme aligned with GitHub tags for the `CodeMeltedDEV` ecosystem:

* **`XX` (Year):** Two-digit release year (e.g., `26` for 2026). Incrementing `XX` resets both `Y` and `Z` to `0`.
* **`Y` (Breaking API):** Incremented on breaking API changes across the libraries. Incrementing `Y` resets `Z` to `0`.
* **`Z` (Features & Fixes):** Incremented for newly delivered features or bug fixes that preserve existing API compatibility.

## [v26.1.0-alpha](https://github.com/CodeMeltedDEV/CodeMeltedDEV/releases/tag/v26.1.0-alpha) — *December 2026*

Refactored the ecosystem from standalone modules into a unified multi-library architecture (`codemelted_js` + `codemelted_rs`) and launched a frontmatter-driven blog layout on `codemelted.dev`.

* **`codemelted_js`:** Reorganized into a modular zero-bundle ES6 library (`core.js`, `ui.js`, `async.js`, `tauri.js`) and refined custom Shadow DOM Web Components (`<cm-page-header>`, `<cm-page-footer>`).
* **`codemelted_rs`:** Implemented the configurable `OnceLock` worker thread pool (`async_io.rs`), JSON request/response routing, `console.rs`, `math.rs` (`wasm32`), and dark-themed `grcov` coverage reporting via `build.ps1`.
* **`codemelted_pwsh`:** Deferred to the next release cycle while core ES6 and Rust plumbing stabilizes.
* **`codemelted.dev`:** Replaced the static article table with an automated, tag-filterable card grid synced with the RSS feed and TypeDoc API documentation.

> **Status:** Alpha — core architecture is stabilizing, not yet locked for production.

---

## [v26.0.1-alpha](https://github.com/CodeMeltedDEV/CodeMeltedDEV/releases/tag/v26.0.1-alpha) — *November 2026*

Expanded the Web Component suite, consolidated domain assets under `codemelted.dev`, and added automated RSS feed generation ahead of the multi-library refactor.

* **`codemelted_js`:** Defined a new series of custom Shadow DOM components.
* **`codemelted.dev`:** Consolidated assets from `codemelted.com`, added a custom TypeDoc RSS feed plugin (`/rss/feed.xml`), and prepped site navigation for regular publishing.

> **Status:** Alpha — pre-refactor milestone.

---

## [v26.0.0-alpha](https://github.com/CodeMeltedDEV/CodeMeltedDEV/releases/tag/v26.0.0-alpha) — *October 2026*

Established the initial `codemelted.dev` Progressive Web App shell, baseline `codemelted_js` SDK documentation, and initial `codemelted_rs` interface stubs.

* **`codemelted_js`:** Completed initial SDK implementation and automated TypeDoc API reference generation.
* **`codemelted_rs`:** Defined initial crate interface stubs in preparation for Tauri IPC bindings and native CLI tooling.
* **`codemelted.dev`:** Launched the installable PWA site layout (online-first, offline caching deferred).

> **Status:** Alpha — initial ecosystem baseline.

<cm-page-footer></cm-page-footer>