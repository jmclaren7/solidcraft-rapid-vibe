# SolidCraft Rapid Vibe — Fork Status & Automation Log

This file tracks autonomous bleeding-edge development on **`jmclaren7/solidcraft-rapid-vibe`**, a fork of **`tangency-labs/solidcraft`**.

## Conventions

- **Upstream remote:** `https://github.com/tangency-labs/solidcraft.git` (`main`)
- **Merge strategy:** Merge `upstream/main` into `main` (never force-push `main`). Develop changes on short-lived branches, open a fork PR, and auto-merge into `main` once checks pass.
- **Build & CI Runner (`x2w`):** Heavy Rust builds, clippy, and `cargo xtask` checks run on the self-hosted WSL2 Linux runner **`x2w`** (`[self-hosted, Linux, X64]`, currently configured in WSL2 with `memory=42GB`, `processors=26`) via `.github/workflows/fork-x2w-ci.yml` (automatic on PRs to `main`, or manual via `gh workflow run fork-x2w-ci.yml --ref <branch> -f mode=fast|ci|check|test|probe`) with a persistent incremental `CARGO_TARGET_DIR` on native ext4 + `mold` linker + `sccache`. Avoid slow full-workspace cold Rust builds inside ephemeral AI cloud VMs; push to a PR branch and verify on `x2w` instead.
- **GitHub Actions Workflows (keep tidy):** Only fork-owned workflows (currently **`Fork CI (x2w)`** / `.github/workflows/fork-x2w-ci.yml`) should remain enabled in this fork. All upstream workflows target upstream's `blacksmith-*` runners or upstream release/store/mirror destinations and must stay **disabled in GitHub Actions** (`gh workflow disable <id> -R jmclaren7/solidcraft-rapid-vibe`) rather than deleting their `.github/workflows/*.yml` files — keeping the files avoids recurring modify/delete merge conflicts on `upstream/main` syncs and keeps `xtask` checks (such as `xtask/src/fast.rs` reading `.github/workflows/ci.yml`) green. After every `upstream/main` sync or workflow edit, always audit `gh workflow list --all -R jmclaren7/solidcraft-rapid-vibe` and disable any newly introduced or re-enabled non-fork workflows.
- **GitHub Labels (on `jmclaren7/solidcraft-rapid-vibe`):**
  - `fork-goal` — Custom goals/features for this fork (highest priority for the builder).
  - `upstream-pr` — Harvested or evaluated upstream PRs.
  - `upstream-issue` — Fixes/features addressing valid upstream issues.
  - `automated` — PRs or issues created/handled by scheduled automation.
  - `blocked` — Blocked on conflicts, failing checks, or needing human review.

## Upstream Sync State

- **Last synced upstream commit:** `f83ff97644bf289c3ba528a03b7b541eb57eb850` (`Merge #29133: Edit feature: keep the profile when a sketch pattern has grown (#29098)`)
- **Last synced date:** 2026-12-08
- **Sync method:** Merge sync `upstream/main` into `main` (+3,552 upstream commits from `e73866e26c`)

## Harvested Upstream PRs

> Status values: `merged` (pulled into fork ahead of upstream), `superseded-by-upstream` (now in `upstream/main`), `skipped` (evaluated and passed over — avoid retrying unless updated), `blocked`.

| Upstream PR | Title | Fork PR | Status | Date | Notes |
|---|---|---|---|---|---|
| _None yet_ | — | — | — | — | Synced to upstream `f83ff97644` |

## Addressed Issues (Fork & Upstream)

| Source | Issue | Title | Fork PR | Status | Date | Notes |
|---|---|---|---|---|---|---|
| upstream | [tangency-labs/solidcraft#28843](https://github.com/tangency-labs/solidcraft/issues/28843) | Sketch: infinite line requires length dimension | #8 | merged | 2026-12-08 | Model unconstrained defining endpoints of infinite lines as 1D normal-only variables during post-solve freedom/rank/redundancy/determined analysis (`PointVar::Normal`, `analysis_layout`), skip `Length` on infinite lines in `sketch.auto_constrain`, refuse single-line length/H/V dimensions on infinite lines in `sketch.dimension`, and add regression tests in `degenerate_line_tests.rs` and `sketch_infinite_tests.rs`; merged into `main` |
| upstream | [tangency-labs/solidcraft#28744](https://github.com/tangency-labs/solidcraft/issues/28744) | timeline.add: a shell added from its recorded definition keeps its face pick as a fixed point ("no face at" after a parameter change), while solid.shell's follows the face | #7 | superseded-by-upstream | 2026-12-08 | Fork PR #7 merged into `main`, then superseded by upstream `#28766` (`c8fd6466b6`, `capture_pick_names` in `script.rs` & `script_tests.rs`) |
| upstream | [tangency-labs/solidcraft#28326](https://github.com/tangency-labs/solidcraft/issues/28326) | Mirror inside a placed component: the origin YZ plane shown while picking is not the plane the mirror uses, so the copy lands far away | #4 | superseded-by-upstream | 2026-12-08 | Fork PR #4 merged into `main`, then superseded by upstream `#28415` (`8394a9811a` for `shown_origin_plane_for`, `mirror_meets`, and `preselect_tests.rs` / `patterns_tests.rs`); retained `eval.rs` `store_combined` placed-combine ownership/frame fix & regression test |
| upstream | [tangency-labs/solidcraft#28085](https://github.com/tangency-labs/solidcraft/issues/28085) | Sketch: a point on an arc and a line draws a stray dashed line to the arc's end | #3 | superseded-by-upstream | 2026-12-08 | Fork PR #3 merged into `main`, then superseded by upstream `910d11b4dd` / `2590a5bf94` (`virtual_corners` + `arc_extension` + polyline joining in `view.rs`); adapted `sketch_corner_tests.rs` and kept `degenerate_and_extreme_arc_virtual_corners_do_not_panic_or_emit_nonfinite` in `virtual_corner_tests.rs` |
| upstream | [tangency-labs/solidcraft#27928](https://github.com/tangency-labs/solidcraft/issues/27928) | Chamfer: a chamfer whose stored edge names no longer resolve now takes 7.7 s instead of 0.3 s to fail (62 edges, likely since #26875) | #1 | merged | 2026-12-07 | Cached blend edge name lookups (`BlendEdgeCache`, `successor_edge_filtered`, `blend_edges_by_name`, dialog refill); merged into `main` |

## Recent Automation Runs

_(Keep the most recent ~20 entries; archive or trim older ones as needed.)_

- **2026-12-08 — Upstream Sync:** Merged `upstream/main` `e73866e26c` -> `f83ff97644` (+3,552 commits); resolved conflicts in favour of upstream's merged `#28085` (`model.rs`, `view.rs`, `virtual_corner_tests.rs`), `#28415` (`#28326` in `features.rs`, `patterns_tests.rs`, `dialogs.rs`, `preselect_tests.rs`), and `#28766` (`#28744` in `script.rs`, `script_tests.rs`) while retaining fork `#27928` (`#1`), `#28843` (`#8`), `eval.rs` placed-combine ownership (`#4`), and `fork-x2w-ci.yml` cached `solidcore/upstream` `TestFiles` prep.
- **2026-12-08 — Issue Builder (`#28843`):** Selected upstream issue [tangency-labs/solidcraft#28843](https://github.com/tangency-labs/solidcraft/issues/28843), implemented normal-only analysis variables (`PointVar::Normal`, `analysis_layout`) in `crates/sketch/src/solver.rs` so unconstrained along-line motion of infinite line endpoints adds no DOF, updated `sketch.auto_constrain` and `sketch.dimension`, added unit and engine regression tests, and opened PR #8.
- **2026-12-08 — Issue Builder (`#28744`):** Selected upstream issue [tangency-labs/solidcraft#28744](https://github.com/tangency-labs/solidcraft/issues/28744), updated `timeline.add` (`cmd/script.rs`) to capture missing persistent `face_names`, `edge_names`, and `edge_refs` using shared helpers from `cmd/features.rs`, added regression tests in `cmd/script_tests.rs`, and opened PR #7.
- **2026-12-07 — Workflow cleanup:** Audited all 25 workflows in `.github/workflows/`, disabled the 16 still-active upstream workflows in GitHub Actions (leaving only `Fork CI (x2w)` enabled), cancelled 17 stuck queued runs, and documented the permanent workflow hygiene policy in `FORK_STATUS.md`.
- **2026-12-07 — Issue Builder (`#28326`):** Selected upstream issue [tangency-labs/solidcraft#28326](https://github.com/tangency-labs/solidcraft/issues/28326), fixed `Kind::Mirror` world vs component origin plane mapping & Edit Feature refill (`dialogs.rs`), world-space `Session::mirror_meets` (`features.rs`), and combined placed-mirror ownership/frame preservation (`eval.rs`), added regression tests, and opened PR #4.
- **2026-12-07 — Issue Builder (`#28085`):** Selected upstream issue [tangency-labs/solidcraft#28085](https://github.com/tangency-labs/solidcraft/issues/28085), fixed arc handling in `Sketch::virtual_corners` / `virtual_corner_polylines` and `view::sketch_lines_in`, added unit and engine regression tests, opened PR #3.
- **2026-12-07 — Runner upgraded to `x2w` (WSL2 Linux):** Replaced Windows runner `x2` with WSL2 Linux runner `x2w` (`fork-x2w-ci.yml`, persistent ext4 `CARGO_TARGET_DIR`, `mold` + `sccache`).
- **2026-12-07 — Issue Builder (`#27928`):** Selected upstream issue [tangency-labs/solidcraft#27928](https://github.com/tangency-labs/solidcraft/issues/27928), implemented O(N) blend edge lookup caching + regression tests in PR #1 (subsequently merged into `main`).
- **2026-12-06 — Initial setup:** Enabled fork GitHub Issues, created tracking labels (`fork-goal`, `upstream-pr`, `upstream-issue`, `automated`, `blocked`), fast-forwarded `main` to upstream `e73866e26c`, and initialized `FORK_STATUS.md`.
