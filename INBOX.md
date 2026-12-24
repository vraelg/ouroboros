# Ouroboros Inbox (`INBOX.md`)

Worker handoffs, diff statistics, raw verification oracle receipts, human review
decisions (`accept T<n>`), and `[logic-bug-gate]` adversarial review verdicts.

> **Governance (`orchestrator.toml`):**
> - Every worker handoff must include `git diff --stat`, authored LOC count (`<= 250`), and **raw** command output for all 4 `[verification]` commands (never prose summaries).
> - `tier-2-human-gated` tasks (`flake.nix`, `Cargo.toml`, `src/**`, `orchestrator.toml`) **never** merge to `master` until:
>   1. Human replies `accept T<n>`, **AND**
>   2. A fresh, read-only `[logic-bug-gate]` subagent returns `PASS`.

---

## Status Summary

| Task | Tier | Worker Branch | Authored LOC | Oracle | Human Gate | Logic Bug Gate | Merged |
| :--- | :--- | :--- | :---: | :---: | :---: | :---: | :---: |
| `T0` | Tier-2 | In progress | — | — | Pending (`T0` plan confirmed) | — | No |
| `T1a` | Tier-2 | — | — | — | Pending | — | No |
| `T1b` | Tier-2 | — | — | — | Pending | — | No |
| `T2a` | Tier-2 | — | — | — | Pending | — | No |
| `T2b` | Tier-2 | — | — | — | Pending | — | No |
| `T2c` | Tier-2 | — | — | — | Pending | — | No |
| `T3` | Tier-0 | — | — | — | Auto (oracle) | N/A | No |
| `T4a` | Tier-2 | — | — | — | Pending | — | No |
| `T4b` | Tier-1 | — | — | — | Spot-check | N/A | No |
| `T5` | Tier-2 | — | — | — | Pending | — | No |

---

## Handoff Log

*(No worker handoffs yet — awaiting human confirmation of `T0` and `PLAN.md` before dispatching the `T0` worker.)*

<!--
### Template: `T<n>` Handoff
- **Tier:** `tier-2-human-gated` | `tier-1-spot-check` | `tier-0-auto-verified`
- **Worker / Branch:** `<subagent-id> / <branch>`
- **Touched Paths:** `...`
- **Diff Stats:** `X files changed, Y insertions(+), Z deletions(-)` (Authored LOC: `<= 250`)
- **Verification Oracle Receipts (Raw Output):**
  ```text
  $ nix flake check
  ...
  $ nix develop -c cargo test
  ...
  $ nix develop -c cargo clippy -- -D warnings
  ...
  $ nix develop -c cargo fmt --check
  ...
  ```
- **Human Review:** `PENDING` (reply `accept T<n>` to trigger `[logic-bug-gate]`)
- **Logic Bug Gate (Fresh Read-Only Reviewer):** `PENDING` | `PASS` | `BLOCK`
- **Merge Commit:** `—`
-->
