# Ouroboros Project Handoff Specification (`HANDOFF.md`)

> Drop this file into the root of your brand-new project directory alongside `orchestrator.toml` and `README.md`, open that directory as a new Antigravity Project, and feed the bootstrap prompt from `README.md` into Turn 1.

---

## 1. Mission (Full Ouroboros)

Build a lightweight, Nix-packaged **CLI/TUI + Plaintext Config Standard** for configuring and running **Mitchell Hashimoto–inspired frontier-model orchestrators** in Google Antigravity — **and use the initial orchestrator (`orchestrator.toml`) to orchestrate building this very project from `T0` through `v0.1`.**

### Non-Negotiable Principles
1. **Scannable by one programmer in an afternoon:** Every moving part — config, specialty catalog, TUI, tests, man pages — stays terse, inspectable, and free of framework bloat.
2. **Structured plaintext first (`dnscrypt-proxy.toml` aesthetic):** A single self-documenting, richly commented, **kebab-case** `orchestrator.toml` is the source of truth — zero mandatory build/compile step to drive Antigravity.
3. **Model-agnostic frontier slot:** The orchestrator never hardcodes a model name (`orchestrator = "inherit"`). It tracks whichever frontier model is active in Antigravity today or six months from now.
4. **Blessed One Path onboarding (DHH / Omarchy):** The interactive TUI's default path points straight at the user's **real first project** (defining a tiny First Vertical Slice `T1..T3`), rather than forcing a throwaway toy detour. Preset sandbox seeds exist strictly as an opt-in fallback.
5. **100% Nix-managed tooling (Linux & macOS):** All build, test, lint, man-page, and runtime tooling lives in `flake.nix` (`x86_64-linux`, `aarch64-linux`, `x86_64-darwin`, `aarch64-darwin`). Zero imperative user-level installs required.
6. **Zero-ceremony isolation by default:** Workers use Antigravity's native subagent `Workspace: "branch"` isolation. Hardened Git-bundle sidecar airlocking is explicitly **out of scope** for this repo (referenced only via a `REMINDER` note in `README.md` pointing to the separate `antigravity-skills` repo).

---

## 2. Theoretical Foundation (Distilled from `qHrXR1KYVjg`)

Source: Mitchell Hashimoto on *The Peterman Pod E079* (*"How To Be A Great Engineer In The AI Era"*, Dec 14, 2026).

| Principle | Concrete Mechanism in This Project |
| :--- | :--- |
| **Frontier Orchestrator + Atomic Plans (`25:02–25:56`)** | Orchestrator decomposes work upfront into numbered, atomically human-reviewable tasks `T1..Tn` in `PLAN.md` (strict `max-diff-loc` cap — never an 80,000-line PR). |
| **Review Spectrum & Two Delegation Tests (`00:41–08:25`)** | Every path is classified by **(1) Specification Clarity** and **(2) Independent Verification Oracle**: `tier-0-auto-verified` (hands-off via oracle), `tier-1-spot-check`, and `tier-2-human-gated` (mandatory human review). |
| **First-Pass Logical Bug Reality (`03:46`, `06:29`)** | First-pass AI edits in subtle core code almost always harbor a logical bug. Mitigated via a composable, default-on **`logic-bug-gate`** sub-skill that spawns a **fresh, read-only adversarial reviewer** after human approval (`accept T<n>`) and before landing on `master`. |
| **Finite Cleanup vs. Infinite Shuffling (`07:48–08:20`)** | Agents lose stopping judgment under unbounded *"make it cleaner"* loops. Every cleanup or craft audit is **strictly bounded** (max 1 pass + asymmetric net-simplification gate). |
| **Avoiding AI Psychosis (`13:01–15:35`, `28:23–34:03`)** | Frontier models solve black-and-white specs well but lack user empathy ("demo slop"). A bounded **`craft-audit-panel`** checks objective UX friction and emits a short **Human Taste Docket** requiring actual human dogfooding. |
| **Reusable Prompts (`27:20–28:23`)** | Curated, battle-tested prompt procedures (first-principles bug reproducer, CVE triage, diff audit) live in `[prompts]` inside `orchestrator.toml` — plain, versioned, no meme jargon. |
| **Outcome Machines (`32:29–34:03`)** | One-off outputs are cheap; the durable engineering artifact is the repeatable system of specs, oracles, and gates. |

---

## 3. Core Architecture Locked In

### A. Deliverable Shape
1. **`orchestrator.toml`** — Single self-documenting, kebab-case config file (`dnscrypt-proxy.toml` style) containing identity, model policy, planning limits, tickable `[sub-skills]`, `[review-spectrum]`, `[verification]`, `[logic-bug-gate]`, `[craft-audit-panel]`, `[guardrails]`, and `[prompts]`.
2. **`README.md`** — Concise human entry point containing the **exact paste-ready Antigravity bootstrap prompt** referencing `@orchestrator.toml`, plus a brief `REMINDER` pointing to `antigravity-skills` for hardened Git-bundle isolation.
3. **Optional Static Antigravity Shim (`.agents/agents/orchestrator.md`)** — A ~15-line unchanging Markdown shim (`model: inherit`, `mainAgent: true`) that delegates directly to `./orchestrator.toml` so `agy --agent orchestrator` works with zero build/compilation step.
4. **CLI/TUI + Nix Flake** — Interactive wizard & validator that:
   - Lets the user browse the **5 Core Pillars** + **Extended Gamut (6–12)** + `custom`/overlays,
   - Lets the user tick/untick composable **Sub-Skills** (with `logic-bug-gate` enabled by default for every serious specialty),
   - Guides the **Blessed One Path** (scaffolding `orchestrator.toml` + `README.md` + initial `PLAN.md` directly inside the user's real project, with optional sandbox seeds as fallback),
   - Preserves inline `#` comments when editing `orchestrator.toml`,
   - Validates schema, kebab-case keys, and afternoon-scannability budgets,
   - Generates/installs native UNIX man pages,
   - Detects `agy` CLI to optionally launch `agy --agent orchestrator --model <model>` (or prints a clean Desktop launch card when `agy` is absent).

### B. Locked Implementation Stack: Rust + Nix Flake (Linux & macOS)

Rust is the locked implementation language — chosen specifically because **`toml_edit`** preserves 100% of `#` comments, blank lines, and commented-out toggle examples when the TUI edits a `dnscrypt-proxy.toml`-style `orchestrator.toml`, while producing a single zero-runtime-dependency binary (~2ms startup) via Nix.

**Strict Minimal Crate Budget (Afternoon-Scannable — No Async Runtime / No Bloat):**
- **`toml_edit`** — Comment- and format-preserving TOML parser/mutator (round-trip edits never destroy inline documentation or commented-out examples).
- **`serde`** *(with `#[serde(rename_all = "kebab-case", deny_unknown_fields)]`)* — Strict kebab-case schema validation and clear typo diagnostics.
- **`ratatui` + `crossterm`** — Cross-platform interactive TUI on Linux and macOS (specialty browser, composable sub-skill checkboxes, Blessed One Path wizard).
- **`clap` + `clap_mangen`** — CLI interface (`init`, `edit`, `validate`, `launch`, `--generate man`) + automatic `man(1)` generation from CLI definitions.
- **Built-in `--generate man` (`ripgrep` pattern)** — Generates `orchestrator.toml(5)` and `specialties(7)` directly from the embedded Rust schema & specialty catalog so CLI, config, and man pages share a single source of truth with zero external doc compiler.
- **Nix Flake (`flake.nix`):**
  - Targets `x86_64-linux`, `aarch64-linux`, `x86_64-darwin`, `aarch64-darwin`.
  - `packages.<system>.default`: builds the single binary via `rustPlatform.buildRustPackage` (or `crane`) and installs generated `share/man/man{1,5,7}/` pages automatically.
  - `devShells.<system>.default`: provides pinned `rustc`, `cargo`, `clippy`, `rustfmt`, and `mandoc`/`man` (zero user-level installs).
  - `checks.<system>`: runs `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`, and man-page generation smoke checks under `nix flake check`.

### C. Specialty Catalog (5 Promoted Core Pillars + Extended Gamut)

**Promoted Core Pillars (TUI Front Screen):**
1. `lang-compilers` — Programming Language Design, Compilers & Runtimes
2. `infra-security` — Infrastructure, Distributed Systems & Security
3. `systems-perf` — Systems Programming, Performance & Low-Level Plumbing
4. `product-ux` — Full-Stack Applications, APIs & Craft-First UX
5. `data-ml-verify` — Data Engineering, Scientific Computing & Applied AI/Evals

**Extended Gamut (Secondary Screen / Man Page):**
6. `embedded-hardware` — Embedded, Firmware, Drivers & Robotics
7. `graphics-games` — Graphics, Shaders, Audio & Interactive Simulations
8. `mobile-native` — Native Desktop & Mobile Clients
9. `devex-cli-sdk` — Developer Tools, CLIs, SDKs & Build Systems
10. `formal-crypto` — Formal Verification & High-Assurance Cryptography
11. `legacy-migration` — Codebase Archaeology, Refactoring & Rewrites
12. `research-poc` — Rapid R&D & Throwaway Prototypes (explicitly disables `logic-bug-gate` by default; enforces quarantine-and-burn)
- Plus `custom` and `overlays = [...]` composition for hybrid projects.

### D. Composable Sub-Skills (Tickboxes in TUI & `[sub-skills]` in TOML)
- `logic-bug-gate` *(default ON for all non-POC specialties)* — Fresh-context, read-only 4-lens adversarial audit + counterexample test before merging to `master`.
- `craft-audit-panel` *(default ON for user-facing/devex specialties)* — Bounded 2-round codebase audit (parallel UX/API/Error/Bloat lenses + 1 Chair synthesis → Human Taste Docket).
- `bounded-cleanup` *(default ON)* — Finite 1-pass-max condensation gate rejecting lateral style shuffling.
- `first-principles-repro` *(default ON)* — Refuses to accept bug reports at face value; requires minimal failing reproducer from spec before patching.

---

## 4. Locked Identity & `T0` Kickoff

- **Project & binary name:** **`ouroboros`** *(note: if ever publishing to crates.io later, `uruk` is reserved in mind as a collision-free fallback).*
- **Locked stack:** Rust + Nix (`toml_edit`, `serde`, `ratatui` + `crossterm`, `clap` + `clap_mangen`, built-in `--generate man` for `man 1/5/7`).
- **At `T0`:** Briefly confirm the default `--generate man` strategy (or tweak anything in `PLAN.md`), then scaffold `Cargo.toml` + `flake.nix` skeleton.

---

## 5. Initial Ouroboros Task Seed (`T0..T5`)

The initial orchestrator should decompose this into `PLAN.md` at Turn 1:

- **`T0` [Tier-2 Human-Gated]:** Confirm `PLAN.md` scope and default `--generate man` strategy; initialize `Cargo.toml` + `flake.nix` skeleton for `ouroboros`.
- **`T1` [Tier-2 Human-Gated]:** Reproducible `flake.nix` (`x86_64`/`aarch64` Linux & macOS `devShell`, package, `nix flake check`) + core Rust `orchestrator.toml` kebab-case schema, validator, and **`toml_edit` comment-preserving** read/write layer.
- **`T2` [Tier-2 Human-Gated]:** Embedded Specialty Catalog (5 Core Pillars + Extended Gamut) + interactive **`ratatui`** TUI wizard (specialty browser, sub-skill checkboxes, Blessed One Path scaffolder that emits `orchestrator.toml` + `README.md` + optional `.agents/agents/orchestrator.md` shim).
- **`T3` [Tier-0 Auto-Verified]:** Automated Rust test suite — `toml_edit` comment/whitespace round-trip preservation tests, strict kebab-case & unknown-key rejection tests, malformed TOML property/fuzz tests, and golden output snapshots.
- **`T4` [Tier-1 Spot-Check]:** Native man-page generation (`clap_mangen` for `man 1` + `--generate man` for `orchestrator.toml(5)` and `specialties(7)`, wired into Nix `share/man/`) + `agy` CLI detection/launcher (`agy --agent orchestrator --model <model>`) + Desktop launch card fallback.
- **`T5` [Tier-2 Human-Gated]:** Run `craft-audit-panel` (bounded 2-round audit + human dogfooding of the `ratatui` TUI and `man` pages from scratch) and land `v0.1.0`.
