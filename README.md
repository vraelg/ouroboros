# ouroboros

A minimal **Rust + Nix** CLI/TUI (`ratatui`, `clap`, `toml_edit`, `--generate man`)
and self-documenting TOML configuration standard for running **frontier-model
orchestrators** in Google Antigravity.

- **Single source of truth:** [`orchestrator.toml`](./orchestrator.toml) (kebab-case, richly commented `dnscrypt-proxy.toml` style, zero build step; `toml_edit` preserves every comment on TUI edits).
- **Scannable in an afternoon:** Minimal crate budget, zero async runtime bloat, plain Git + Markdown state (`PLAN.md`, `INBOX.md`).
- **Blessed One Path:** Start orchestrating a real first vertical slice immediately — sandbox demos are optional fallbacks.
- **100% Nix-managed:** All Rust toolchain, test, lint, binary, and `man(1/5/7)` packaging runs through `flake.nix` on Linux and macOS.

> [!NOTE]
> **REMINDER (Hardened Parallel Isolation):** By default, this project uses
> zero-ceremony Antigravity subagent `branch` workspaces. If you later want
> kernel-sandboxed, air-gapped parallel sidecar repos with zero shared `.git/`
> state, set up the Git-bundle airlock workflow — it applies cleanly to any
> Git repo independently.

---

## Bootstrap Prompt (Paste Into Antigravity Turn 1)

Open this directory in Antigravity with your preferred frontier model selected,
then paste the prompt below verbatim:

~~~text
Read @orchestrator.toml and @HANDOFF.md in full, then act strictly as the
orchestrator defined by @orchestrator.toml.

Operating rules:
1. Respect `[planning]`, `[review-spectrum]`, `[sub-skills]`, `[logic-bug-gate]`,
   `[craft-audit-panel]`, `[guardrails]`, and `[prompts]` verbatim.
2. Start at `T0`: project name (`ouroboros`) and Rust + Nix stack (`toml_edit`,
   `ratatui`, `clap`, `clap_mangen` + `--generate man`) are locked in. Propose
   `PLAN.md` (`T0..T5`, each tagged with review tier, verification oracle, and
   `<= 250` LOC cap) and initialize `INBOX.md`, then confirm `T0` with me
   before writing code.
3. Dispatch isolated workers in `branch` workspaces (respecting `planning.max-concurrent-workers`
   if set).
4. Never merge a `tier-2-human-gated` task to `master` until I reply `accept T<n>`
   AND a fresh, read-only adversarial reviewer (`[logic-bug-gate]`) returns PASS.
~~~

---

## Optional: Native Antigravity Agent Shim

If you also want to invoke this orchestrator via `agy --agent orchestrator`
without pasting the prompt above, place the unchanging 15-line shim below at
`.agents/agents/orchestrator.md` (zero build step — you still only ever edit
`orchestrator.toml`):

~~~markdown
---
name: orchestrator
description: Frontier-model orchestrator governed directly by ./orchestrator.toml.
model: inherit
mainAgent: true
subagent: false
---

Read `./orchestrator.toml` at the repository root on session start and obey every
section (`[planning]`, `[sub-skills]`, `[review-spectrum]`, `[verification]`,
`[logic-bug-gate]`, `[craft-audit-panel]`, `[guardrails]`, `[prompts]`) strictly.
Keep `PLAN.md` and `INBOX.md` updated in plaintext. Never merge a Tier-2 task
until the human replies `accept T<n>` AND a fresh read-only adversarial subagent
returns PASS under `[logic-bug-gate]`.
~~~
