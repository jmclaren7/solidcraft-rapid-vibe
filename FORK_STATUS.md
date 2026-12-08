# SolidCraft Rapid Vibe — Fork Status & Automation Log

This file tracks autonomous bleeding-edge development on **`jmclaren7/solidcraft-rapid-vibe`**, a fork of **`tangency-labs/solidcraft`**.

## Conventions

- **Upstream remote:** `https://github.com/tangency-labs/solidcraft.git` (`main`)
- **Merge strategy:** Merge `upstream/main` into `main` (never force-push `main`). Develop changes on short-lived branches, open a fork PR, and auto-merge into `main` once checks pass.
- **Build & CI Runner (`x2w`):** Heavy Rust builds, clippy, and `cargo xtask` checks run on the self-hosted WSL2 Linux runner **`x2w`** (`[self-hosted, Linux, X64]`) via `.github/workflows/fork-x2w-ci.yml` (automatic on PRs to `main`, or manual via `gh workflow run fork-x2w-ci.yml --ref <branch> -f mode=fast|ci|check|test|probe`) with a persistent incremental `CARGO_TARGET_DIR` on native ext4 + `mold` linker + `sccache`. Avoid slow full-workspace cold Rust builds inside ephemeral AI cloud VMs; push to a PR branch and verify on `x2w` instead.
- **GitHub Labels (on `jmclaren7/solidcraft-rapid-vibe`):**
  - `fork-goal` — Custom goals/features for this fork (highest priority for the builder).
  - `upstream-pr` — Harvested or evaluated upstream PRs.
  - `upstream-issue` — Fixes/features addressing valid upstream issues.
  - `automated` — PRs or issues created/handled by scheduled automation.
  - `blocked` — Blocked on conflicts, failing checks, or needing human review.

## Upstream Sync State

- **Last synced upstream commit:** `eebb152d0ac69dd6af9eb291e954bdbc77e1a6a6` (`Merge #27564: Web on iPad: a mirrored Pencil touch no longer sends a stray move, so short taps select`)
- **Last synced date:** 2026-12-07
- **Sync method:** Merge commit from `upstream/main` (+1,543 commits from `e73866e26c`)

## Harvested Upstream PRs

> Status values: `merged` (pulled into fork ahead of upstream), `superseded-by-upstream` (now in `upstream/main`), `skipped` (evaluated and passed over — avoid retrying unless updated), `blocked`.

| Upstream PR | Title | Fork PR | Status | Date | Notes |
|---|---|---|---|---|---|
| _None yet_ | — | — | — | — | Baseline synced to upstream `eebb152d0a` |

## Addressed Issues (Fork & Upstream)

| Source | Issue | Title | Fork PR | Status | Date | Notes |
|---|---|---|---|---|---|---|
| upstream | [tangency-labs/solidcraft#28085](https://github.com/tangency-labs/solidcraft/issues/28085) | Sketch: a point on an arc and a line draws a stray dashed line to the arc's end | #3 | superseded-by-upstream | 2026-12-07 | Fork PR #3 merged into `main`, then superseded by upstream `910d11b4dd` / `2590a5bf94` (`virtual_corners` + `arc_extension` + polyline joining in `view.rs`); fork regression tests adapted and retained in `virtual_corner_tests.rs` and `sketch_corner_tests.rs` |
| upstream | [tangency-labs/solidcraft#27928](https://github.com/tangency-labs/solidcraft/issues/27928) | Chamfer: a chamfer whose stored edge names no longer resolve now takes 7.7 s instead of 0.3 s to fail (62 edges, likely since #26875) | #1 | merged | 2026-12-07 | Cached blend edge name lookups (`BlendEdgeCache`, `successor_edge_filtered`, `blend_edges_by_name`, dialog refill); merged into `main` |

## Recent Automation Runs

_(Keep the most recent ~20 entries; archive or trim older ones as needed.)_

- **2026-12-07 — Upstream Sync:** Synced `upstream/main` `e73866e26c` -> `eebb152d0a` (+1,543 commits); resolved conflicts in `crates/sketch/src/model.rs`, `crates/engine/src/view.rs`, and `crates/sketch/src/virtual_corner_tests.rs` in favour of upstream's `#28085` fix (`910d11b4dd` / `2590a5bf94`) while keeping adapted fork regression tests.
- **2026-12-07 — Issue Builder (`#28085`):** Selected upstream issue [tangency-labs/solidcraft#28085](https://github.com/tangency-labs/solidcraft/issues/28085), fixed arc handling in `Sketch::virtual_corners` / `virtual_corner_polylines` and `view::sketch_lines_in`, added unit and engine regression tests, opened PR #3.
- **2026-12-07 — Runner upgraded to `x2w` (WSL2 Linux):** Replaced Windows runner `x2` with WSL2 Linux runner `x2w` (`fork-x2w-ci.yml`, persistent ext4 `CARGO_TARGET_DIR`, `mold` + `sccache`).
- **2026-12-07 — Issue Builder (`#27928`):** Selected upstream issue [tangency-labs/solidcraft#27928](https://github.com/tangency-labs/solidcraft/issues/27928), implemented O(N) blend edge lookup caching + regression tests in PR #1 (subsequently merged into `main`).
- **2026-12-06 — Initial setup:** Enabled fork GitHub Issues, created tracking labels (`fork-goal`, `upstream-pr`, `upstream-issue`, `automated`, `blocked`), fast-forwarded `main` to upstream `e73866e26c`, and initialized `FORK_STATUS.md`.
