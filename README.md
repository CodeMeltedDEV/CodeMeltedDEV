![CodeMeltedDEV — Building the Full Stack Solution](https://codemelted.dev/assets/images/logo-codemelted-dev.png)

"Write once, run anywhere (WORA)" was Sun Microsystems' famous slogan in 1995. At the time, it enabled full-stack engineering across dedicated workstations and on-premise servers—anywhere a Java Runtime Environment lived. As web browsers matured, mobile devices became ubiquitous, and cloud/edge deployments replaced monolithic servers, Java's original runtime model struggled to keep that promise.

**CodeMeltedDEV** is one Software Engineer's mission to over-engineer a unified, zero-bloat full-stack ecosystem for the AI era—delivering on Sun's original WORA premise with modern native and web tooling, **without the garbage collector**.

Instead of juggling dozens of heavy frameworks and fragile dependency trees, `CodeMeltedDEV` implements 15 core software engineering domain use cases across a cohesive library stack: **`codemelted_js`** for the browser, **`codemelted_rs`** for native systems and WebAssembly, and **`codemelted_pwsh`** (up next) for cross-platform terminal automation.

**Table of Contents**

- [Ecosystem Libraries](#ecosystem-libraries)
- [Cross-Platform CLI](#cross-platform-cli)
- [Building Full-Stack Solutions](#building-full-stack-solutions)
- [PWA Companion](#pwa-companion)
- [Follow \& Support](#follow--support)

---

## Ecosystem Libraries

Fifteen domain use cases cover the core capabilities a Software Engineer needs across any stack—console I/O, async scheduling, storage, networking, hardware/USB, media, UI, and process control. Rather than reinventing patterns per project, those use cases are implemented across a unified multi-language library architecture:

<p align="center">
  <img src="documents/domain-use-cases/models/library/use-case-model.drawio.png" alt="CodeMeltedDEV Domain Use Case Model" />
</p>

| Library | Status | Description |
| :--- | :--- | :--- |
| **`codemelted_js`** | `Active` | A zero-bundling ES6 library (`core.js`, `ui.js`, `async.js`, `tauri.js`) plus custom Shadow DOM Web Components for building fast SPAs and Progressive Web Apps—or pairing with `codemelted_rs` inside Tauri v2 for native Desktop and Mobile apps. |
| **`codemelted_rs`** | `Active` | A memory-safe native Rust crate (`rlib` + `cdylib` + `wasm32`) featuring a configurable `OnceLock` worker pool, JSON request/response routing, Tauri IPC bindings, and a C-ABI FFI layer for higher-level runtimes. |
| **`codemelted_pwsh`** | `Next Release` | A cross-platform PowerShell Core (`pwsh`) CLI module (`Invoke-CodeMeltedCLI` / `codemelted`) bridging directly into `codemelted_rs` via C# P/Invoke with `PSTui` terminal UI support. |

> For release milestones, breaking changes, and version history (`@XX.Y.Z`), see the **[Change Log](https://codemelted.dev/About/Project/Change_Log/)**.

---

## Cross-Platform CLI

Rather than shipping a rigid standalone binary, the `codemelted` CLI is engineered as a cross-platform PowerShell Core module backed by `codemelted_rs`—combining native shell ergonomics and .NET scripting with compiled Rust performance across macOS, Linux, BSD, and Windows.

<p align="center">
  <img src="documents/domain-use-cases/models/library/cli-model.drawio.png" alt="CodeMeltedDEV CLI Model" />
</p>

| Capability | What It Delivers |
| :--- | :--- |
| **Unified `codemelted` Command** | Consistent CLI actions (`Invoke-CodeMeltedCLI`) across BSD, macOS, Linux, and Windows via PowerShell Core. |
| **Scriptable Automation** | Drop-in building blocks for DevOps pipelines, local workstation automation, and interactive `PSTui` terminal interfaces. |
| **Developer Workflow Support** | Project scaffolding, build verification, and ecosystem utilities tailored for building apps with `codemelted_js` and `codemelted_rs`. |

---

## Building Full-Stack Solutions

| Target Platform | Architecture Stack |
| :--- | :--- |
| **PWA / Web** | Build zero-bundle SPAs and installable PWAs with **`codemelted_js`** independent of your backend stack. |
| **Desktop / Mobile** | Pair **`codemelted_js`** with **`codemelted_rs`** inside **Tauri v2** for lightweight, memory-safe native apps on Windows, macOS, Linux, iOS, and Android. |
| **CLI / Cloud / Services** | Compile native services and WebAssembly workloads with **`codemelted_rs`**, or script cross-platform workflows with **`codemelted_pwsh`**. |

---

## PWA Companion

[codemelted.dev](https://codemelted.dev) is more than a documentation site—it is an installable Progressive Web App built with TypeDoc and powered by the very libraries and Web Components in this repository:

| Feature / Section | Status | Description |
| :--- | :--- | :--- |
| **Library SDKs** | `Live` | Full API documentation and integration guides for `codemelted_js` and `codemelted_rs`. |
| **Articles & RSS Feed** | `Live` | Filterable technical articles, reviews, and field notes with a built-in [RSS Feed](https://codemelted.dev/rss/feed.xml). |
| **UML / Document Modeler** | `Live` | Built-in Mermaid UML and Markdown editor with PNG/SVG export right inside the bottom app toolbar. |
| **External Services Drawer** | `Live` | One-click launcher to 80+ engineering, cloud, and research tools with configurable popup-window behavior. |
| **Page Controls** | `Live` | Built-in Print formatting, OpenGraph sharing, and browser Text-to-Speech (`Read Aloud`) on every page. |
| **Domain Use Cases** | `In Progress` | Architectural models and specifications behind the 15 core ecosystem capabilities. |
| **Software Engineering** | `In Progress` | Practical IEEE/CMMI-inspired processes and templates for AI-assisted software engineering. |
| **AI Code Assistant** | `Roadmap` | Gemini-powered assistant and NotebookLM knowledge base constrained to the `CodeMeltedDEV` libraries. |
| **Live Code Playground** | `Roadmap` | Browser-based sandbox for prototyping snippets and starter templates with `codemelted_js`. |

---

## Follow & Support

Building an open full-stack ecosystem solo takes plenty of coffee and late-night systems debugging. Follow along or support development below:

| Channel | Link |
| :--- | :--- |
| **Buy Me a Coffee** | [buymeacoffee.com/codemelteddev](https://www.buymeacoffee.com/codemelteddev) — One-time support, services, and updates |
| **GitHub Sponsors** | [github.com/sponsors/CodeMeltedDEV](https://github.com/sponsors/CodeMeltedDEV) — Direct sponsorship for ongoing library development |
| **YouTube & Podcast** | [@CodeMeltedDEV](https://www.youtube.com/@CodeMeltedDEV) • [Spotify](https://open.spotify.com) • [X (@CodeMeltedDEV)](https://x.com/CodeMeltedDEV) • [LinkedIn](https://www.linkedin.com) |
| **PWA Companion** | [codemelted.dev](https://codemelted.dev) — Live documentation, articles, and tools |