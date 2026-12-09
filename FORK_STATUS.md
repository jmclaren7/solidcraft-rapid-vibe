# SolidCraft Rapid Vibe — Fork Status & Automation Log

This file tracks autonomous bleeding-edge development on **`jmclaren7/solidcraft-rapid-vibe`**, a fork of **`tangency-labs/solidcraft`**.

## Conventions

- **Upstream remote:** `https://github.com/tangency-labs/solidcraft.git` (`main`) — strictly read-only (never push, open PRs/issues, or comment on upstream).
- **Full Fork Autonomy:** Scheduled automations operate aggressively and completely autonomously on `jmclaren7/solidcraft-rapid-vibe` without waiting for user input. Automations have full authority on the fork repo to force-push feature/sync branches, rebase/rescue/close stale or superseded PRs, fix broken `main` or `Fork CI (x2w)` issues directly, make UX/default/engineering choices, and auto-merge verified PRs.
- **Merge strategy:** Merge `upstream/main` into `main` so fork history stays intact. Develop changes on short-lived branches, verify on `x2w`, and auto-merge into `main` (`delete_branch_on_merge` enabled).
- **Build & CI Runner (`x2w`):** Heavy Rust builds, clippy, and `cargo xtask` checks run on the self-hosted WSL2 Linux runner **`x2w`** (`[self-hosted, Linux, X64]`, currently configured in WSL2 with `memory=42GB`, `processors=26`) via `.github/workflows/fork-x2w-ci.yml` (automatic on PRs to `main`, or manual via `gh workflow run fork-x2w-ci.yml --ref <branch> -f mode=fast|ci|check|test|probe`) with a persistent incremental `CARGO_TARGET_DIR` on native ext4 + `mold` linker + `sccache`. Avoid slow full-workspace cold Rust builds inside ephemeral AI cloud VMs; push to a PR branch and verify on `x2w` instead.
  - Known `x2w` exclusions in `fork-x2w-ci.yml` (`fast` mode): `gpu_integer_relative_fast_paths_match_ordered_rounding` (`x2w` `llvmpipe LLVM 22.1.2` CPU Vulkan subnormal bug) and temporary skip for upstream `#29844` nightly regression `offset_rows_keep_mains_facts` (remove once `tangency-labs/solidcraft#29921` lands).
- **GitHub Actions Workflows (keep tidy):** Only fork-owned workflows (currently **`Fork CI (x2w)`** / `.github/workflows/fork-x2w-ci.yml`) should remain enabled in this fork. All upstream workflows target upstream's `blacksmith-*` runners or upstream release/store/mirror destinations and must stay **disabled in GitHub Actions** (`gh workflow disable <id> -R jmclaren7/solidcraft-rapid-vibe`) rather than deleting their `.github/workflows/*.yml` files — keeping the files avoids recurring modify/delete merge conflicts on `upstream/main` syncs and keeps `xtask` checks (such as `xtask/src/fast.rs` reading `.github/workflows/ci.yml`) green. After every `upstream/main` sync or workflow edit, always audit `gh workflow list --all -R jmclaren7/solidcraft-rapid-vibe` and disable any newly introduced or re-enabled non-fork workflows.
- **GitHub Labels (on `jmclaren7/solidcraft-rapid-vibe`):**
  - `fork-goal` — Custom goals/features for this fork (highest priority for the builder).
  - `upstream-pr` — Harvested or evaluated upstream PRs.
  - `upstream-issue` — Fixes/features addressing valid upstream issues.
  - `automated` — PRs or issues created/handled by scheduled automation.
  - `blocked` — Temporary marker for genuine unresolvable technical failures (next run must attempt to self-heal/rescue before starting new work).

## Upstream Sync State

- **Last synced upstream commit:** `56e72183d5ad1514925e941aa2d99aa2c5ff7cb6` (`Merge #29461: feat(i18n): completa traducao pt-BR do SolidCraft`)
- **Last synced date:** 2026-12-09
- **Sync method:** Merge commit `upstream/main` into `main` (+8,266 commits from `e73866e26c`, superseding sync PRs #5 & #10)

## Harvested Upstream PRs

> Status values: `merged` (pulled into fork ahead of upstream), `superseded-by-upstream` (now in `upstream/main`), `skipped` (evaluated and passed over — avoid retrying unless updated), `blocked`.

| Upstream PR | Title | Fork PR | Status | Date | Notes |
|---|---|---|---|---|---|
| _None yet_ | — | — | — | — | Synced to upstream `56e72183d5` |

## Addressed Issues (Fork & Upstream)

| Source | Issue | Title | Fork PR | Status | Date | Notes |
|---|---|---|---|---|---|---|
| upstream | [tangency-labs/solidcraft#29561](https://github.com/tangency-labs/solidcraft/issues/29561) | Default thread length reaches a separate hole on the same axis through solid material | #13 | superseded-by-upstream | 2026-12-09 | Upstream `#29620` (`4fac609e76`) merged; fork `thread_tests.rs` integration test retained |
| upstream | [tangency-labs/solidcraft#29323](https://github.com/tangency-labs/solidcraft/issues/29323) | Tool cards: in German, the footer cuts off the first of three buttons (Abbrechen in Fillet) | #12 | merged | 2026-12-09 | Preserved across upstream sync in `crates/ui-kit/src/{actions,panel,panel_tests}.rs` (`stacked_footer_height_for`, `bounded_anchor`) |
| upstream | [tangency-labs/solidcraft#29215](https://github.com/tangency-labs/solidcraft/issues/29215) | Constraints applied to points added with "Include 3D Geometry" will apply to their projection instead | #11 | superseded-by-upstream | 2026-12-09 | Upstream `#29395` (`1a6c16d769` / `d99bd6ac87`) merged into `upstream/main` |
| upstream | [tangency-labs/solidcraft#29075](https://github.com/tangency-labs/solidcraft/issues/29075) | A plugin dialog stays open when starting a sketch, and its face pick is lost | #9 | merged | 2026-12-10 | Step already-open plugin entry dialogs aside (`aside_for_sketch`, suppressing UI and live preview while picking a sketch plane or sketching), ignore Escape propagated from closing `Kind::Sketch`, keep still-valid `Sel` picks via `pick_exists` within the same `document_id` (clearing with warning if invalidated), and resume `Kind::PluginPick` viewport picking when returning; regression tests in `plugin_menu_tests.rs` |
| upstream | [tangency-labs/solidcraft#28843](https://github.com/tangency-labs/solidcraft/issues/28843) | Sketch: infinite line requires length dimension | #8 | superseded-by-upstream | 2026-12-08 | Upstream `#29327` (`93407139a3`) merged |
| upstream | [tangency-labs/solidcraft#28744](https://github.com/tangency-labs/solidcraft/issues/28744) | timeline.add: a shell added from its recorded definition keeps its face pick as a fixed point ("no face at" after a parameter change), while solid.shell's follows the face | #7 | superseded-by-upstream | 2026-12-08 | Upstream `#28766` (`c8fd6466b6`) merged |
| upstream | [tangency-labs/solidcraft#28549](https://github.com/tangency-labs/solidcraft/issues/28549) | Circular Pattern: picking Extrude features in the Browser or timeline does nothing while Object type is Bodies | #6 | superseded-by-upstream | 2026-12-08 | Upstream `#28606` (`1bcc3bf758`) merged into `upstream/main` |
| upstream | [tangency-labs/solidcraft#28326](https://github.com/tangency-labs/solidcraft/issues/28326) | Mirror inside a placed component: the origin YZ plane shown while picking is not the plane the mirror uses, so the copy lands far away | #4 | superseded-by-upstream | 2026-12-07 | Upstream `#28415` (`8394a9811a`) merged; fork `crates/doc/src/eval.rs` `store_combined` placed-combine fix & `patterns_tests.rs` test retained; superseded `preselect_tests.rs` test dropped |
| upstream | [tangency-labs/solidcraft#28085](https://github.com/tangency-labs/solidcraft/issues/28085) | Sketch: a point on an arc and a line draws a stray dashed line to the arc's end | #3 | superseded-by-upstream | 2026-12-07 | Upstream `910d11b4dd` merged; `sketch_corner_tests.rs` tests adapted to `virtual_corners()` and retained |
| upstream | [tangency-labs/solidcraft#27928](https://github.com/tangency-labs/solidcraft/issues/27928) | Chamfer: a chamfer whose stored edge names no longer resolve now takes 7.7 s instead of 0.3 s to fail (62 edges, likely since #26875) | #1 | superseded-by-upstream | 2026-12-07 | Upstream `#29377` (`f124c2a380`) merged (`named_blend_edges`) |

## Recent Automation Runs

_(Keep the most recent ~20 entries; archive or trim older ones as needed.)_

- **2026-12-10 — Automation Audit & Self-Heal:** Fixed `Fork CI (x2w)` (`llvmpipe` GPU test skip + temporary upstream `#29844` goldens skip), enabled `delete_branch_on_merge` / `allow_update_branch`, upgraded both scheduled automations for aggressive full fork autonomy, closed superseded PRs (#5, #10, #6, #11), and unblocked upstream sync PR #15.
- **2026-12-09 — Upstream Sync (`56e72183d5`):** Merged `upstream/main` (`e73866e26c` -> `56e72183d5`, +8,266 commits); marked `#27928`, `#28085`, `#28326`, `#28744`, `#28843`, and `#29561` as `superseded-by-upstream` in favour of upstream's merged fixes; preserved `#29323` (`crates/ui-kit`), `store_combined` (`crates/doc/src/eval.rs`), adapted regression tests, and `.github/workflows/fork-x2w-ci.yml` (with cached `solidcore/upstream` `TestFiles` prep).
- **2026-12-09 — Issue Builder (`#29561`):** Selected upstream issue [tangency-labs/solidcraft#29561](https://github.com/tangency-labs/solidcraft/issues/29561), updated `pieces_span` (`crates/doc/src/eval_thread.rs`) and `cylinder_chart_with_side` (`crates/doc/src/sheet_surface_convert.rs`) so coaxial bores and shafts do not merge across solid barriers or shaft gaps while preserving cross-hole-split bores, added unit and engine regression tests, and opened PR #13.
- **2026-12-09 — Issue Builder (`#29323`):** Selected upstream issue [tangency-labs/solidcraft#29323](https://github.com/tangency-labs/solidcraft/issues/29323), updated `Panel::feature_contents` / `Panel::bounded_anchor` (`crates/ui-kit/src/panel.rs`) and `stacked_footer_height_for` (`crates/ui-kit/src/actions.rs`) to stack tool card footer actions when translated labels do not fit in one row, added regression tests in `crates/ui-kit/src/panel_tests.rs`, and opened PR #12.
- **2026-12-08 — Issue Builder (`#29075`):** Selected upstream issue [tangency-labs/solidcraft#29075](https://github.com/tangency-labs/solidcraft/issues/29075) (park/hide open plugin dialogs while sketching and preserve valid `Sel` picks across `sketch.*` doc updates); opened fork PR `#9` on branch `fix/upstream-29075-plugin-dialog-sketch`.
- **2026-12-08 — Issue Builder (`#28843`):** Selected upstream issue [tangency-labs/solidcraft#28843](https://github.com/tangency-labs/solidcraft/issues/28843), implemented normal-only analysis variables (`PointVar::Normal`, `analysis_layout`) in `crates/sketch/src/solver.rs` so unconstrained along-line motion of infinite line endpoints adds no DOF, updated `sketch.auto_constrain` and `sketch.dimension`, added unit and engine regression tests, and opened PR #8.
- **2026-12-08 — Issue Builder (`#28744`):** Selected upstream issue [tangency-labs/solidcraft#28744](https://github.com/tangency-labs/solidcraft/issues/28744), updated `timeline.add` (`cmd/script.rs`) to capture missing persistent `face_names`, `edge_names`, and `edge_refs` using shared helpers from `cmd/features.rs`, added regression tests in `cmd/script_tests.rs`, and opened PR #7.
- **2026-12-07 — Workflow cleanup:** Audited all 25 workflows in `.github/workflows/`, disabled the 16 still-active upstream workflows in GitHub Actions (leaving only `Fork CI (x2w)` enabled), cancelled 17 stuck queued runs, and documented the permanent workflow hygiene policy in `FORK_STATUS.md`.
- **2026-12-07 — Issue Builder (`#28326`):** Selected upstream issue [tangency-labs/solidcraft#28326](https://github.com/tangency-labs/solidcraft/issues/28326), fixed `Kind::Mirror` world vs component origin plane mapping & Edit Feature refill (`dialogs.rs`), world-space `Session::mirror_meets` (`features.rs`), and combined placed-mirror ownership/frame preservation (`eval.rs`), added regression tests, and opened PR #4.
- **2026-12-07 — Issue Builder (`#28085`):** Selected upstream issue [tangency-labs/solidcraft#28085](https://github.com/tangency-labs/solidcraft/issues/28085), fixed arc handling in `Sketch::virtual_corners` / `virtual_corner_polylines` and `view::sketch_lines_in`, added unit and engine regression tests, opened PR #3.
- **2026-12-07 — Runner upgraded to `x2w` (WSL2 Linux):** Replaced Windows runner `x2` with WSL2 Linux runner `x2w` (`fork-x2w-ci.yml`, persistent ext4 `CARGO_TARGET_DIR`, `mold` + `sccache`).
- **2026-12-07 — Issue Builder (`#27928`):** Selected upstream issue [tangency-labs/solidcraft#27928](https://github.com/tangency-labs/solidcraft/issues/27928), implemented O(N) blend edge lookup caching + regression tests in PR #1 (subsequently merged into `main`).
- **2026-12-06 — Initial setup:** Enabled fork GitHub Issues, created tracking labels (`fork-goal`, `upstream-pr`, `upstream-issue`, `automated`, `blocked`), fast-forwarded `main` to upstream `e73866e26c`, and initialized `FORK_STATUS.md`.
