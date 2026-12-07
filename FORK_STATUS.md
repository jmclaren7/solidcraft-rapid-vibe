# SolidCraft Rapid Vibe — Fork Status & Automation Log

This file tracks autonomous bleeding-edge development on **`jmclaren7/solidcraft-rapid-vibe`**, a fork of **`tangency-labs/solidcraft`**.

## Conventions

- **Upstream remote:** `https://github.com/tangency-labs/solidcraft.git` (`main`)
- **Merge strategy:** Merge `upstream/main` into `main` (never force-push `main`). Develop changes on short-lived branches, open a fork PR, and auto-merge into `main` once checks pass.
- **Build & CI Runner (`x2`):** Heavy Rust builds, clippy, and `cargo xtask` checks run on the self-hosted Windows runner **`x2`** via `.github/workflows/fork-x2-ci.yml` (automatic on PRs to `main`, or manual via `gh workflow run fork-x2-ci.yml --ref <branch> -f mode=fast|ci|check|test|probe`) with a persistent incremental `CARGO_TARGET_DIR` (`D:\GHRunner\_work\solidcraft-x2-target`). Avoid slow full-workspace cold Rust builds inside ephemeral AI cloud VMs; push to a PR branch and verify on `x2` instead.
- **GitHub Labels (on `jmclaren7/solidcraft-rapid-vibe`):**
  - `fork-goal` — Custom goals/features for this fork (highest priority for the builder).
  - `upstream-pr` — Harvested or evaluated upstream PRs.
  - `upstream-issue` — Fixes/features addressing valid upstream issues.
  - `automated` — PRs or issues created/handled by scheduled automation.
  - `blocked` — Blocked on conflicts, failing checks, or needing human review.

## Upstream Sync State

- **Last synced upstream commit:** `e73866e26c6aaaa7bc4f1f26bdd104d3e2a02707` (`Merge #27684: Kernel layer: geom's knot splits, span search, tensor point, fill solves and interpolation come from cad-nurbs`)
- **Last synced date:** 2026-12-06
- **Sync method:** Fast-forward baseline catch-up (+5,134 commits from `e5d8528d1d`)

## Harvested Upstream PRs

> Status values: `merged` (pulled into fork ahead of upstream), `superseded-by-upstream` (now in `upstream/main`), `skipped` (evaluated and passed over — avoid retrying unless updated), `blocked`.

| Upstream PR | Title | Fork PR | Status | Date | Notes |
|---|---|---|---|---|---|
| _None yet_ | — | — | — | — | Baseline synced to upstream `e73866e26c` |

## Addressed Issues (Fork & Upstream)

| Source | Issue | Title | Fork PR | Status | Date | Notes |
|---|---|---|---|---|---|---|
| upstream | [tangency-labs/solidcraft#27928](https://github.com/tangency-labs/solidcraft/issues/27928) | Chamfer: a chamfer whose stored edge names no longer resolve now takes 7.7 s instead of 0.3 s to fail (62 edges, likely since #26875) | #1 | blocked | 2026-12-07 | Cached blend edge name lookups (`BlendEdgeCache`, `successor_edge_filtered`, `blend_edges_by_name`, dialog refill); blocked on `x2` runner missing `rustup`/`cargo`/`MSVC` on PATH under `NT AUTHORITY\NETWORK SERVICE` |

## Recent Automation Runs

_(Keep the most recent ~20 entries; archive or trim older ones as needed.)_

- **2026-12-07 — Issue Builder (`#27928`, blocked on `x2` toolchain):** Selected upstream issue [tangency-labs/solidcraft#27928](https://github.com/tangency-labs/solidcraft/issues/27928), implemented O(N) blend edge lookup caching + regression tests in PR #1 (`rustfmt --edition 2024 --check` passed locally), but `Fork CI (x2)` failed at `Verify Rust toolchain from rust-toolchain.toml` (`cargo not found on PATH on runner x2` under `NT AUTHORITY\NETWORK SERVICE`). Left PR #1 open as draft labeled `blocked`.
- **2026-12-06 — Initial setup:** Enabled fork GitHub Issues, created tracking labels (`fork-goal`, `upstream-pr`, `upstream-issue`, `automated`, `blocked`), fast-forwarded `main` to upstream `e73866e26c`, and initialized `FORK_STATUS.md`.
