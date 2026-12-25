# Ouroboros Plan (`PLAN.md`)

Governed verbatim by [`orchestrator.toml`](./orchestrator.toml) (`ouroboros-orchestrator`, specialty `devex-cli-sdk`, overlay `product-ux`).

## Locked Identity & Stack
- **Binary / package:** `ouroboros`
- **Stack:** Rust + Nix Flake (`x86_64-linux`, `aarch64-linux`, `aarch64-darwin`)
- **Minimal crate budget (zero async runtime):** `toml_edit` (with `serde` feature), `serde`, `ratatui`, `crossterm`, `clap`, `clap_mangen`
- **Man-page strategy (`ripgrep` pattern):** `ouroboros --generate man [--out-dir DIR]` emits `ouroboros.1` (via `clap_mangen`), `orchestrator.toml.5` (from embedded schema), and `ouroboros-specialties.7` (from embedded specialty catalog), installed to `$out/share/man/man{1,5,7}/` by `flake.nix`.

## Core Experiment & Arbitrator Thesis (Locked)
- **Hypothesis:** Expressly emulate a named public figure's (Xavier Leroy) publicly stated principles 1:1 inside an always-active **Arbitrator** (Gatekeeper of Gatekeepers) — accepting the real catch that development slows to human comprehension speed and stays bounded to human expertise — so public accountability creates a self-reinforcing model feedback loop.
- **Two Explicit Poles (No Mushy Middle Ground):**
  - `arbitrator` (**Blessed One Path**, default, `throttle = "coasting"`): deliberate crawl, strict paltry FIFO backpressure (`max-pending-dockets = 3` and `max-unreviewed-loc = 350`, both strictly `> 0` — no escape valve), types-first, lossless quarantined `harvest` lane for intrepid failing-test experiments, exhaustive 6-state verification tags (`verified | partial | failing | inconclusive | unchecked | no-oracle`), structured expertise boundaries (`[[arbitrator.expertise.domains]]` with `id`, `summary`, `can-review`, `slow-down-on`, `notes`), Mental Model Cards, and an always-dismissible, customizable `[arbitrator.learning]` coach.
  - `turbo` (opt-in, `throttle = "pedal-to-the-metal"`): minimizes human review bottlenecks for prototypes/spikes while honestly flagging heightened slop risk and `unchecked` paths; setting `max-pending-dockets = 0` and/or `max-unreviewed-loc = 0` acts as an explicit opt-in hotfix/fast-forward escape valve to quickly clear or bypass the review queue.
- **Orthogonality:** Active Iceberg (`antigravity-skills`) remains strictly external/orthogonal (zero schema or CLI coupling).
- **Repo Enforcement Rules (`ouroboros` `v0.1`):**
  - Total authored Rust ceiling in `src/`: `<= 1,500` LOC (afternoon-scannable) + strict 6-crate budget.
  - `#![forbid(unsafe_code)]` and `#![deny(clippy::unwrap_used, clippy::expect_used)]` in non-test `src/`.
  - Types/ADTs/signatures locked before implementation bodies; 1-line sabotage/mutation receipts for core invariants (not eyeball test-purity audits).
  - Root-level terse public accountability record (`LEDGER.md`) for milestone LOC snapshots and escaped-defect counterexamples.

## Operating Rules (from `orchestrator.toml`)
- **Semantic chunking + backpressure cap:** Chunk work by single cohesive semantic intent; keep worker diffs `<= 250` authored LOC (excluding generated `Cargo.lock` and `flake.lock`), with global FIFO backpressure (`max-pending-dockets = 3` or `max-unreviewed-loc = 350`; both `> 0` in `arbitrator` mode; `0` allowed in `turbo` mode as an opt-in hotfix/fast-forward queue-clearing escape valve).
- **Isolation:** Every code/doc/test task runs in a fresh `branch` subagent workspace; worker concurrency stays bounded (default max `2` parallel Nix/Cargo workers on this `aarch64-linux` host when slices are independent).
- **Standard Verification Oracle** (raw output required in `INBOX.md`, tagged honestly with `(Lane, Verification)`):
  1. `nix flake check`
  2. `nix develop -c cargo test`
  3. `nix develop -c cargo clippy -- -D warnings`
  4. `nix develop -c cargo fmt --check`
- **Review Spectrum & Merge Gates:**
  - `tier-0-auto-verified` (`tests/**`, `fixtures/**`): auto-verified on green oracle.
  - `tier-1-spot-check` (`man/**`, `docs/**`): worker attaches proof; human spot-checks `INBOX.md`.
  - `tier-2-human-gated` (`flake.nix`, `Cargo.toml`, `src/**`, `orchestrator.toml`): **never merged to `master`** until (1) human replies `accept T<n>`, **AND** (2) fresh read-only `[logic-bug-gate]` adversarial reviewer returns `PASS` across all 5 lenses + counterexample attempt.
- **Guardrails:** `max-cleanup-passes = 1`, `reject-lateral-shuffles = true`, `afternoon-scannable-budget = true`, `first-principles-repro = true`.

---

## Task Graph (`T0..T5`)

### `T0` — Plan Confirmation & Nix + Rust Project Skeleton
- **Status:** `MERGED` (`00e66ef`)
- **Review Tier:** `tier-2-human-gated` (`Cargo.toml`, `flake.nix`, `src/main.rs`)
- **LOC Cap:** `<= 250` authored LOC (excluding generated `Cargo.lock` / `flake.lock`)
- **Dependencies:** Confirmed by human (`ouroboros-specialties.7`, atomic sub-slices, `T4` tier split).
- **Scope:**
  - Initialize `Cargo.toml` with the locked minimal crate budget (`toml_edit`, `serde`, `ratatui`, `crossterm`, `clap`, `clap_mangen`), `.gitignore`, and minimal `src/main.rs` CLI skeleton (`init`, `edit`, `validate`, `launch`, `--generate man`).
  - Initialize reproducible `flake.nix` (`nixpkgs-unstable`) supporting `x86_64-linux`, `aarch64-linux`, `aarch64-darwin` with `devShells` (`rustc`, `cargo`, `clippy`, `rustfmt`, `mandoc`), `packages.default`, and `checks` (`cargo test`, `clippy -D warnings`, `fmt --check`).
- **Verification Oracle:** Standard 4 commands + `nix develop -c cargo run -- --help`.

### `T0b` — Arbitrator Config Spec & Public Accountability Ledger
- **Status:** `IN_PROGRESS`
- **Review Tier:** `tier-2-human-gated` (`orchestrator.toml`)
- **LOC Cap:** `<= 250` authored LOC
- **Dependencies:** `T0` merged (needs `flake.nix` oracle + `T0` merge SHA for `LEDGER.md`).
- **Scope:**
  - Update `orchestrator.toml` with the `[arbitrator]` section (Blessed One Path `arbitrator` vs `turbo` pole; `[arbitrator.backpressure]` where `0` is a `turbo`-only hotfix/fast-forward escape valve; structured `[[arbitrator.expertise.domains]]` [`id`, `summary`, `can-review`, `slow-down-on`, `notes`]; dismissible `[arbitrator.learning]` coach replacing static `comfort`; `[arbitrator.evidence]`; public-figure emulation thesis), with plain-English baby-step doc comments explaining every table, field, and option value (`dnscrypt-proxy.toml` style).
  - Initialize root-level `LEDGER.md` with `T0` baseline snapshot.
- **Verification Oracle:** Standard 4 commands + strict TOML syntax parse check.

### `T1` — Core Schema, Strict Validator & `toml_edit` Comment-Preserving Layer
- **Status:** `PENDING`
- **Review Tier:** `tier-2-human-gated` (`src/**`, `flake.nix`, `Cargo.toml`)
- **LOC Cap:** `<= 250` authored LOC per atomic sub-slice (`T1a`, `T1b`)
- **Dependencies:** `T0` and `T0b` merged.
- **Atomic Sub-Slices:**
  - **`T1a` (`<= 250` LOC) — Strict Schema & Validator (`src/schema.rs`, `src/validate.rs`, `src/main.rs`):**
    - `#![forbid(unsafe_code)]`, `#![deny(clippy::unwrap_used, clippy::expect_used)]` (non-test `src/`), types/ADTs locked first.
    - `serde` schema for `orchestrator.toml` with `#[serde(rename_all = "kebab-case", deny_unknown_fields)]` covering all sections including `[arbitrator]` (`mode`, `throttle`, `backpressure`, `expertise.domains` [`id`, `summary`, `can-review`, `slow-down-on` accepting catalog slugs or inline `{ slug = "description" }` single-entry maps, optional `notes`], `learning` [`enabled`, `style`, `challenge-questions`, `require-mental-model-card`, `dismissed-topics`], exhaustive `Verification` / `Lane` enums).
    - Semantic & budget checks (`schema == 1`, known specialty/overlay slugs, pole consistency including **rejecting `max-pending-dockets == 0` or `max-unreviewed-loc == 0` under `mode = "arbitrator"`**, single-entry kebab-case validation on inline topic maps, `max-cleanup-passes <= 1`, `max-rounds <= 2`, non-empty verification commands) wired into `ouroboros validate [PATH]` with actionable errors and clean exit codes.
  - **`T1b` (`<= 250` LOC) — `toml_edit` Comment-Preserving Mutator & Flake Polish (`src/doc.rs`, `flake.nix`):**
    - `toml_edit::DocumentMut` wrapper supporting targeted mutations (`name`, `specialty`, `overlays`, `[arbitrator]` poles/backpressure/domains, `[model]`, `[planning]`, `[sub-skills]`) while preserving 100% of `#` comments, blank lines, section banners, and commented-out examples (`#max-concurrent-workers = 2`).
    - Verify `flake.nix` builds cleanly offline inside Nix sandbox via `Cargo.lock` across all 3 target systems' attribute evaluation (`nix flake check`).
- **Verification Oracle:** Standard 4 commands + `nix develop -c cargo run -- validate ./orchestrator.toml` (self-hosting dogfood check) + 1-line sabotage receipt.

### `T2` — Embedded Specialty Catalog, Blessed One Path Scaffolder & `ratatui` TUI
- **Status:** `PENDING`
- **Review Tier:** `tier-2-human-gated` (`src/**`)
- **LOC Cap:** `<= 250` authored LOC per atomic sub-slice (`T2a`, `T2b`, `T2c`)
- **Dependencies:** `T1` merged.
- **Atomic Sub-Slices:**
  - **`T2a` (`<= 250` LOC) — Embedded Specialty Catalog (`src/catalog.rs`):**
    - Single source of truth for the **5 Promoted Core Pillars** (`lang-compilers`, `infra-security`, `systems-perf`, `product-ux`, `data-ml-verify`), **Extended Gamut 6–12** (`embedded-hardware`, `graphics-games`, `mobile-native`, `devex-cli-sdk`, `formal-crypto`, `legacy-migration`, `research-poc`), plus `custom` and `overlays`, with suggested starter expertise domains and built-in topic slug definitions (shared with `ouroboros-specialties(7)`).
    - Per-specialty default sub-skill ticks (`logic-bug-gate` ON for all serious specialties; OFF for `research-poc` with quarantine-and-burn note; `craft-audit-panel` ON for user-facing/devex specialties) and starter `[review-spectrum]` / `[prompts]`.
  - **`T2b` (`<= 250` LOC) — Blessed One Path Scaffolder (`src/scaffold.rs`):**
    - Renders richly commented `dnscrypt-proxy.toml`-style `orchestrator.toml` (defaulting to the **Blessed One Path: `arbitrator`**, with `turbo` explicitly selectable), concise `README.md`, initial `PLAN.md`, terse `LEDGER.md`, and optional ~15-line `.agents/agents/orchestrator.md` shim.
    - Opt-in sandbox seed fallback strictly when user chooses "no project ready yet". Non-clobbering writes by default.
  - **`T2c` (`<= 250` LOC) — Interactive `ratatui` + `crossterm` TUI (`src/tui.rs`, `src/main.rs`):**
    - Safe TTY lifecycle guard (raw mode + alternate screen with `Drop` and panic hook restoration on Linux/macOS; clean resize handling).
    - `ouroboros init`: Pole selector (`arbitrator` Blessed One Path vs `turbo`) -> 5 Core Pillars / Extended Gamut + overlays -> `[sub-skills]` checkboxes -> guided per-domain checklist Q&A (`summary`, `can-review`, auto-seeded `slow-down-on`, optional `notes`) -> `[arbitrator.learning]` coach settings -> project path & `T1..T3` slice (or opt-in sandbox fallback).
    - `ouroboros edit`: loads existing `orchestrator.toml` via `T1b`, edits poles, sub-skills, expertise checklists, and includes a live-dismissible learning coach pane (`L` toggle, `x` dismiss topic into `dismissed-topics`), preserving 100% of comments and blank lines.
- **Verification Oracle:** Standard 4 commands + headless `ratatui::backend::TestBackend` render/keyflow tests + `ouroboros init`/`edit` smoke checks.

### `T3` — Automated Rust Test Suite & Round-Trip / Malformed Input Coverage
- **Status:** `PENDING`
- **Review Tier:** `tier-0-auto-verified` (`tests/**`, `fixtures/**` only; any bug found in `src/**` is split into a Tier-2 fix via `[prompts].reproduce-bug`)
- **LOC Cap:** `<= 250` authored LOC per test slice (`T3a`, `T3b` if needed)
- **Dependencies:** `T2` merged.
- **Scope:**
  - `toml_edit` round-trip preservation tests against `./orchestrator.toml` and rich fixtures asserting 100% preservation of `#` comments, blank lines, and commented-out examples across all mutations.
  - Strict kebab-case & `deny_unknown_fields` typo rejection tests with error-message assertions.
  - Malformed / boundary / property-like input tests (empty, huge, invalid TOML, invalid slugs, missing sections, out-of-range budgets) confirming zero panics and non-zero exit codes.
  - Golden snapshot tests for scaffolded `orchestrator.toml`, `README.md`, `PLAN.md`, and `.agents/agents/orchestrator.md`.
- **Verification Oracle:** Standard 4 commands (raw receipts in `INBOX.md`).

### `T4` — Native Man-Page Generation (`1`/`5`/`7`) & `agy` Launcher / Desktop Card
- **Status:** `PENDING`
- **Review Tier:** Split per `[review-spectrum]`:
  - `T4a`: `tier-2-human-gated` (`src/**`, `flake.nix`)
  - `T4b`: `tier-1-spot-check` (`man/**`, `docs/**`)
- **LOC Cap:** `<= 250` authored LOC per sub-slice (`T4a`, `T4b`)
- **Dependencies:** `T2` merged (can run in parallel with `T3` if desired).
- **Atomic Sub-Slices:**
  - **`T4a` (`<= 250` LOC, `tier-2-human-gated`) — `--generate man`, Nix Man Install & `agy` Launcher (`src/man.rs`, `src/launch.rs`, `src/main.rs`, `flake.nix`):**
    - `ouroboros --generate man [--out-dir DIR]`: generates `ouroboros.1` (`clap_mangen`), `orchestrator.toml.5` (from schema), and `ouroboros-specialties.7` (from catalog).
    - Wires `postInstall` in `flake.nix` to install `$out/share/man/man{1,5,7}/` and adds man-page generation + `mandoc -Tlint` smoke check to `checks`.
    - `ouroboros launch [PATH]`: detects `agy` on `PATH` and invokes `agy --agent orchestrator --model <model>`, or prints a clean Desktop launch card with the bootstrap prompt when `agy` is absent.
  - **`T4b` (`<= 250` LOC, `tier-1-spot-check`) — Man-Page Proof & Concise Usage Docs (`docs/**` / `README.md`):**
    - Spot-checked rendering receipts (`mandoc -Tutf8` / `mandoc -Tlint`) and terse CLI + `man` usage section in docs.
- **Verification Oracle:** Standard 4 commands + `nix build && mandoc -Tlint result/share/man/man1/ouroboros.1 result/share/man/man5/orchestrator.toml.5 result/share/man/man7/ouroboros-specialties.7` + `ouroboros launch` smoke output.

### `T5` — Bounded Craft Audit Panel, Human Dogfooding & `v0.1.0`
- **Status:** `PENDING`
- **Review Tier:** `tier-2-human-gated` (`src/**`, `Cargo.toml`, `flake.nix`, `orchestrator.toml`)
- **LOC Cap:** `<= 250` authored LOC (strictly bounded: max 1 cleanup pass, net-simplification required)
- **Dependencies:** `T3` and `T4` merged.
- **Scope:**
  - **Round 1 (`[craft-audit-panel]` parallel read-only lenses):** 4 fresh read-only subagents (`first-time-user`, `api-ergonomics`, `error-clarity`, `bloat-and-complexity`).
  - **Round 2 (single Chair synthesis):** Deduplicated findings + concrete **Human Taste Docket** (`require-human-dogfooding = true`) with runnable commands to test `ratatui` TUI, `edit`, `validate`, `launch`, and `man` pages from scratch (`anti-psychosis-check`).
  - **Bounded Polish Pass (at most 1 pass, `<= 250` LOC):** Address accepted findings only (zero lateral shuffling), bump/tag `v0.1.0`, pass `accept T5` + `[logic-bug-gate]`.
- **Verification Oracle:** Standard 4 commands + `nix build` + Human Taste Docket dogfooding sign-off + `[logic-bug-gate]` PASS.
