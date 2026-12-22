# 4.0theme — Ratatui redesign plan

Branch: `4.0theme` · Base: local `4.0` at `7493281` · Status: planning only

## Goal and sequencing

Make the queue easy to read at a glance and let users choose a consistent appearance from Settings without restarting. Keep existing keys, translations, terminal minimums, daemon ownership and job behavior. A plain SSH session must remain usable without a patched font.

Use one checklist so that layout work cannot outrun theme coverage. Make exactly one commit per phase (0–7), including that phase's implementation, tests, documentation and roadmap updates. The initial planning commit is separate. Treat work groups below as checklist items, not commits. Verify the build and record results and remaining issues before committing each phase.

| Milestone | Phases | Review question |
| --- | --- | --- |
| Theme system | 0–3 | Can I preview, save and discard a palette everywhere, including dialogs? |
| Dashboard | 4 | Can I tell what is happening and what I can do next at minimum size? |
| Remaining screens | 5 | Is every workflow readable and keyboard-compatible? |
| Appearance controls and release | 6–7 | Does the UI work with different fonts, terminals and motion preferences? |

**First delivery:** a complete theme selector, not a simultaneous rewrite of every layout. Review the dashboard separately before applying its layout patterns elsewhere. Do not merge a partially themed UI into `4.0`.

## 0. Establish the baseline and settle preference scope

- [ ] Start with `git status -sb`. Record the Rust toolchain, `cargo test --all-targets` result and missing external tools. Separate pre-existing failures from regressions.
- [ ] Inventory hardcoded colors, modifiers, border types, glyphs and status formatting in `src/ui/` and any render helpers outside it. Review `src/main.rs` draw order and input dispatch, `src/app.rs` navigation and daemon events, and existing render tests in `src/ui/mod.rs` and `config_screen.rs`.
- [ ] Capture repeatable `TestBackend` fixtures for Home, Queue, Settings and a destructive confirmation. Use synthetic paths and jobs, never personal filenames, logs or credentials. Record the current keys, enabled actions and visible warning text, not just screenshots.
- [ ] **Confirm storage scope before coding.** Recommended: appearance belongs to the TUI user's config directory, not the shared daemon. Two users connected to one daemon may need different contrast and font settings. Two terminals sharing one user directory share saved defaults on next launch, not live previews. Over SSH this means the account running the TUI.

### Storage decision and boundaries

The existing Settings path serializes `AppConfig` into `SettingsSet`; `App::load_daemon_settings` replaces both draft and saved config. Adding colors there by default would make a visual choice a shared daemon setting. Choose **one** path before phase 2:

1. **Recommended, client-only:** agree on a separate UI preference model and `appearance.toml` beside the user's config. Keep UI rows in `CONFIG_ITEMS`, explicitly classified as local, with their own serialization coverage. Preserve the existing `AppConfig`/`SERIALIZED_SETTING_PATHS` coverage for daemon settings. Confirm this separate preference category against the repository's setting checklist before implementation. Never send local preferences to the daemon.
2. **If shared appearance is desired instead:** use the repository's existing setting path throughout: `AppConfig`, `SERIALIZED_SETTING_PATHS` in `src/config/settings.rs`, `CONFIG_ITEMS` and the existing daemon validation/save flow. Document who is affected, test older config files and attached clients, and omit the extra file and split-save logic. Never persist both sources of truth.

The remaining steps assume the first option. No changes to encoding, verification, source deletion, daemon access, queue recovery or API permissions are part of this redesign.

## 1. Build the visual vocabulary without changing navigation

- [ ] Add `src/ui/theme.rs` and register it in `src/ui/mod.rs`. Define stable theme IDs, display names, cycling order and a pure ID-to-palette lookup. Keep serialization names independent of translated labels. Avoid process-global mutable state.
- [ ] Define roles rather than per-screen colors: canvas, panel, border, focused border, primary text, muted text, accent, selected text/background, progress fill/track, information, success, warning, danger and disabled. Preserve the existing progress thresholds in `src/ui/common.rs`; give distinct thresholds explicit roles if needed.
- [ ] Ship Catppuccin Mocha (proposed default), Catppuccin Latte, Tokyo Night, Dracula, Nord, Gruvbox, Monochrome and Terminal Default. Record palette variant, upstream source and any attribution requirements. Terminal Default inherits terminal foreground/background and uses basic ANSI accents. Monochrome relies on labels, borders and modifiers, not color.
- [ ] Separate palette choice from terminal capability. Keep RGB for known truecolor sessions, provide indexed/basic fallbacks, and preserve explicit Terminal Default. Never infer color support solely from SSH. Test capability selection with injected inputs rather than changing global environment in parallel tests.
- [ ] Add shared helpers in `src/ui/common.rs` for frame background, panels, headings, focus, selected rows, messages, progress and key hints. Apply base colors before children; reapply popup surfaces after `Clear`. Do not erase bold, reversed or disabled styles when patching cells.
- [ ] Unit-test unique IDs, stable order, forward/backward wrapping and role mappings. Check contrast for normal and selected text on explicit RGB backgrounds (target at least 4.5:1). Check inherited backgrounds manually on light and dark terminals. Verify a selected error remains identifiable without hue.

**Exit:** render a small sample panel with every palette in `TestBackend`; assert representative cell styles and unchanged text. No input or job changes.

## 2. Make every existing screen theme-aware

- [ ] Pass the effective theme from the current `App` through the render entry points, including `render_too_small` and overlay helpers that do not currently take `App`. Resolve the theme once per draw where practical. Use synthetic app state in tests before exposing the selector.
- [ ] Group A: migrate `common.rs`, `mod.rs`, `home.rs`, `config_screen.rs` (including Dependencies) and `queue.rs`. Keep layout and key hints intact so color regressions are easy to isolate.
- [ ] Group B: migrate `explorer.rs`, `disc.rs`, `file_confirm.rs`, `track_config.rs`, `dv_dialog.rs`, `confirm_dialog.rs` and `finish.rs`. Check warnings, selected/focused combinations, disabled controls and empty lists individually.
- [ ] Audit `rg 'Color::|\.fg\(|\.bg\(' src/ui`. Explain any production color literals outside palette definitions. Check blank cells, gutters, scrolling lists and areas previously covered by dialogs for stale styles.
- [ ] Render two independent apps with different themes in the same test. Switch dark → light → monochrome in one backend and close an overlay. Assert the other app is unaffected and no old background remains.

**Exit:** all routes, including startup errors and resize warnings, can render under every theme without changing the meaning of any key or status.

## 3. Add Settings → Appearance → Theme

### Preferences and state

- [ ] Implement typed defaults, stable TOML IDs and a version-tolerant read path. Reuse existing directory and safe-write conventions. A missing file uses defaults. A malformed file or unknown theme must produce a visible localized warning and preserve the original before any replacement. A write failure must not mark the draft saved.
- [ ] Maintain saved and draft appearance separately from `app.config` and `saved_config`. Render from the draft. Load once at TUI startup, not on every draw or snapshot. Keep daemon configuration dirtiness separate from combined unsaved UI state: an appearance edit must not block a pending `load_daemon_settings` response.
- [ ] Extend the existing quit/discard checks to cover both drafts. Accepting discard restores the saved appearance immediately; cancelling keeps the preview. Navigating to Dependencies and back must not silently save or discard. Verify reconnect, stale snapshots and daemon restart do not reset a preview.

### Controls and feedback

- [ ] Add an Appearance group near Language in `src/ui/config_screen.rs`. Update field definitions, visibility, labels, value rendering, hints, grouping and selection bounds. Keep local rows editable on remote attach without unlocking protected host rows. Preserve the existing serialized-setting coverage test; add equivalent coverage for local fields.
- [ ] Use existing `handle_config_key` and `adjust_config_value` in `src/main.rs`: Left/Right or `h`/`l` cycle with wraparound; Up/Down or `k`/`j` navigate; `s` saves; Esc follows discard confirmation. The entire screen previews immediately. No network request or disk write per arrow press.
- [ ] Show sample status labels, selected row and progress bar when space permits. At 80×24 prioritize the active setting, current value, help, save feedback and unsaved state over a separate sample panel. Keep preview content non-interactive and clearly illustrative.
- [ ] Local-only save writes preferences without `SettingsSet`. Daemon-only save preserves existing behavior, including blank-token handling. For mixed edits, save the local draft first; if that fails, skip daemon submission and leave both dirty. If daemon save fails after a local success, explicitly report which part succeeded and retain the unsaved daemon draft. Do not let an old acknowledgment overwrite a newer draft or claim everything was saved.
- [ ] Use `Msg` and `t` in `src/i18n/mod.rs` for all new user-facing text, all six translations, matching placeholders and coverage entries. Keep palette names stable. Document defaults, save scope, preview/discard, troubleshooting and recovery in `README.md`, `docs/configuration.md`, `docs/usage.md` and the current `CHANGELOG.md` section.

**Exit tests:** old config with no appearance file; exact write/reload of every ID; corrupt input and failed write; preview/cancel/discard/save/relaunch; mixed-save partial failure; pending settings response during preview; reconnect; two clients; remote host locks. Demonstrate that changing only a theme produces zero daemon writes and never alters a job.

## 4. Redesign Home and Queue as a dashboard

- [ ] Sketch compact and wide layouts using real `App` and snapshot fields. Review the compact version first. Do not add decorative tabs, fake metrics or shortcuts without working destinations. Keep Home as the entry point and Queue as the detailed work view.
- [ ] `home.rs`: retain existing actions and focus order. Show connection state and a concise work summary when available. Preserve the exact condition for showing Continue, including the base branch fix at `7493281`. Never hide a reconnect, unreadable-queue or unsaved-settings warning behind the summary.
- [ ] `queue.rs`: prioritize current stage, filename, progress and actionable messages. Show speed, ETA and media details only when provided and meaningful for that stage. Use an explicit unknown state rather than a misleading zero. Do not confuse selected and active jobs or imply that all work is sequential.
- [ ] Give the remaining height to a scrollable queue with clear selection, status text and per-job progress. Keep the selected job visible while events arrive. Reserve the footer for currently valid actions. Drop optional columns before truncating status or hiding controls.
- [ ] Use available width for a secondary detail pane only when both panes fit their content. Collapse to stacked/compact rows on resize. Truncate filenames by terminal display width, preserving distinguishing suffixes where possible. Test long translated labels, wide characters and combining marks.
- [ ] Test empty, waiting for configuration, analyzing, ripping, encoding, verifying, failed, cancelled, completed and disconnected states using existing fixtures. Exercise selection while jobs disappear, confirmation over active work, and resize while progress updates. Keep the current daemon request paths and confirmations intact.

**Exit:** compare before/after renders at Home 50×18, Queue 60×21, 80×24 and 120×40. Review one dark, one light and one monochrome example. No new polling, duplicate commands, replacement daemon or invented telemetry.

## 5. Bring the other workflows into the same layout

| Task | Files under `src/ui/` | Acceptance checks |
| --- | --- | --- |
| [ ] Source selection | `explorer.rs`, `disc.rs`, `file_confirm.rs` | Long paths, inaccessible folders, empty drives, title selection, multi-file counts and cancellation remain clear. Preserve browse limits. |
| [ ] Track selection | `track_config.rs`, `dv_dialog.rs` | Focus, selected tracks, unavailable choices and apply-to-remaining are distinct. Dolby Vision warnings and consequences remain readable. |
| [ ] Settings polish | `config_screen.rs` | Section navigation, dynamic rows, inline cursor, scrolling, read-only host hints, dependency failures and preview work together. |
| [ ] Confirmations and results | `confirm_dialog.rs`, `finish.rs` | Keep safe default choices, exact action wording, verification failures, source retention/deletion outcomes and per-job errors visible. Never imply success just because progress reached 100%. |

- [ ] Reuse the same panel, focus, footer and overlay helpers. Avoid extra borders when they cost a required row. Preserve translations and use text plus a symbol or modifier for important states.
- [ ] Run keyboard workflows from source selection through confirmation, queue and results with synthetic data. Test Esc/back at each stage. Never use valuable source files for visual checks.

## 6. Add optional appearance refinements

- [ ] Icons: Unicode by default, ASCII for compatibility, Nerd Font only by explicit opt-in. Centralize glyphs, reserve display width and keep text labels. Never require fonts or try to install them.
- [ ] Borders: rounded by default, plain as an alternative. Apply consistently to dialogs and preview. Verify no layout shifts or clipped corners.
- [ ] Motion: add an on/off preference for indeterminate work only. Use existing redraw timing, a deterministic test clock and a static alternative. Never animate a fake percentage. Verify idle redraws and daemon traffic do not increase.
- [ ] Implement and test each control separately within the phase, reusing phase 3 persistence, translations, save/discard tests and docs. Confirm defaults for old theme-only files. Keep the theme selector usable if these refinements are deferred.
- [ ] Defer CPU/GPU charts, bitrate history, custom palette files and new navigation tabs. Treat any additional telemetry or daemon protocol change as a separate proposal.

## 7. Release checklist

- [ ] Render every screen at its minimum and one column or row below it. Current minimums from `src/ui/mod.rs`: Home 50×18; Track Config and Configuration 80×24; Finish 70×24; remaining screens 60×21. Check localized too-small messages, resize recovery and overlay dismissal. Also test 80×24 and 120×40.
- [ ] Automated: all eight palettes on representative normal, selected, disabled, warning and error cells; all six languages for affected labels and hints. Prefer targeted assertions on text, styles and actions over large brittle full-screen snapshots.
- [ ] Manual: truecolor dark and light, limited-color terminal, SSH or tmux, no Nerd Font, motion disabled. Change theme while attached to active work, save, reopen, discard a second change and confirm queue continuity. Record terminal, dimensions and any untested environments.
- [ ] Review `git diff 4.0...HEAD` for scope, docs and test coverage. Verify no new daemon permissions, encoding flags, deletion behavior, token exposure or queue format changes.
- [ ] Follow `.github/workflows/rust.yml` and `AGENTS.md` for Rust commits: `cargo fmt`, `cargo fmt -- --check`, `cargo clippy --all-targets -- -W clippy::pedantic -D warnings`, `cargo test --all-targets`, and `cargo +<rust-version> check --locked --all-targets` using the version in `Cargo.toml`. Record failures and skipped checks; do not hide baseline drift in UI commits.
- [ ] Review each milestone locally before continuing. Keep commits on `4.0theme`; no push or merge without explicit instruction.
