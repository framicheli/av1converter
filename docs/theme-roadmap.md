# 4.0theme — Ratatui redesign plan

Branch: `4.0theme` · Base: local `4.0` at `7493281` · Status: phases 0–6 complete · Next: phase 7 (release checklist)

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

- [x] Start with `git status -sb`. Record the Rust toolchain, `cargo test --all-targets` result and missing external tools. Separate pre-existing failures from regressions.
- [x] Inventory hardcoded colors, modifiers, border types, glyphs and status formatting in `src/ui/` and any render helpers outside it. Review `src/main.rs` draw order and input dispatch, `src/app.rs` navigation and daemon events, and existing render tests in `src/ui/mod.rs` and `config_screen.rs`.
- [x] Capture repeatable `TestBackend` fixtures for Home, Queue, Settings and a destructive confirmation. Use synthetic paths and jobs, never personal filenames, logs or credentials. Record the current keys, enabled actions and visible warning text, not just screenshots.
- [x] **Storage scope: client-only.** Two terminals sharing one user directory share saved defaults on next launch, not live previews. Over SSH this means the account running the TUI.

### Storage decision and boundaries

`save_config` sends `AppConfig` through `SettingsSet`; `App::load_daemon_settings` replaces both draft and saved config. Appearance must survive those replies and must not affect other users. Store it separately in `appearance.toml` beside the TUI user's `config.toml`. Classify local rows explicitly in `CONFIG_ITEMS` and test their own serialized paths. Keep `AppConfig` and `SERIALIZED_SETTING_PATHS` coverage intact for daemon settings. No new daemon field, request or permission is needed.

### Phase 0 review — baseline at `7493281`

- Clean branch. Rust and Cargo 1.100.0 (declared Rust minimum 1.100). FFmpeg, FFprobe and the `libvmaf` filter are present. `makemkvcon` is absent; no physical disc test. Before changes `cargo test --all-targets` passed 684 unit and 14 integration tests, none ignored.
- Styling audit: `rg -o --no-filename 'Color::\w+|Modifier::\w+|Borders::\w+' src/ui | sort | uniq -c` includes tests. 291 color references, dominated by Yellow (124) and DarkGray (68); 41 bold and 6 dim modifiers; 30 full and 10 absent borders, no explicit border type. No Ratatui color or modifier references elsewhere in `src`. The single RGB orange belongs to the VMAF scale (thresholds 95/90/85/80) in `common.rs`, separate from message severity. Preserve both meanings.
- Queue builds three gauges (encoding/search/rip) separately from its status rows. Queue, Finish, Explorer, Home and Dependencies embed symbols such as `▶`, `✓` and `✗` in text. Separate glyphs from localized labels; do not infer state from the paint color.
- Draw order in `main.rs`: process client events and tick notices, clear, draw resize warning or screen, then Track Config's Dolby Vision overlay when applicable, then confirmation even on undersized terminals. Keep confirmation input ahead of Dolby Vision and screen keys. Preserve compact input restrictions and text editing's `q` exception.
- `src/ui/mod.rs` fixtures use synthetic attached sessions. At 50×18 Home shows six menu actions; Down × 4 then Enter opens Settings. At 80×24 Language, Save and Back are visible; clean Esc returns home. Settings requests access and values on entry; `h`/`l` adjust, `s` saves, dirty Esc asks before discarding. Existing `config_screen.rs` tests cover host locks and serialized rows.
- At 60×21 a ready temporary job shows its filename and status. Delete (also `x`) opens a confirmation, not an immediate request. At 80×24 the overlay warns “Remove this job? Its ripped disc file will be deleted.” Enter defaults to No and sends nothing. Existing queue tests cover Continue on finished work only; Home's conditional Esc returns to active work. Preserve both distinct actions.

**Phase 0 verification:** formatting, strict pedantic Clippy, locked all-target check on Rust 1.100.0 and all 700 tests (686 unit + 14 integration) passed. Two regression tests added; no production changes. Live terminal and hardware checks remain manual.

## 1. Build the visual vocabulary without changing navigation

- [x] Add `src/ui/theme.rs` and register it in `src/ui/mod.rs`. Define stable theme IDs, display names, cycling order and a pure ID-to-palette lookup. Keep serialization names independent of translated labels. Avoid process-global mutable state.
- [x] Define roles rather than per-screen colors: canvas, panel, border, focused border, primary text, muted text, accent, selected text/background, progress fill/track, information, success, warning, danger and disabled. Preserve the existing progress thresholds in `src/ui/common.rs`; give distinct thresholds explicit roles if needed.
- [x] Define Catppuccin Mocha (default until phase 6), Catppuccin Latte, Tokyo Night (default since phase 6), Dracula, Nord, Gruvbox, Monochrome and Terminal Default. Record palette variant, upstream source and any attribution requirements. Terminal Default inherits terminal foreground/background and uses basic ANSI accents. Monochrome relies on labels, borders and modifiers, not color.
- [x] Separate palette choice from terminal capability. Keep RGB for known truecolor sessions, provide indexed/basic fallbacks, and preserve explicit Terminal Default. Never infer color support solely from SSH. Test capability selection with injected inputs rather than changing global environment in parallel tests.
- [x] Add shared helpers in `src/ui/common.rs` for frame background, panels, headings, focus, selected rows, messages, progress and key hints. Apply base colors before children; reapply popup surfaces after `Clear`. Do not erase bold, reversed or disabled styles when patching cells.
- [x] Unit-test unique IDs, stable order, forward/backward wrapping and role mappings. Check contrast for normal and selected text on explicit RGB backgrounds (target at least 4.5:1). Verify a selected error remains identifiable without hue.

**Exit:** render a small sample panel with every palette in `TestBackend`; assert representative cell styles and unchanged text. No input or job changes.

### Phase 1 review

- Color references: [Catppuccin community, Mocha and Latte](https://catppuccin.com/palette/), [Enkia, Tokyo Night (Night)](https://github.com/enkia/tokyo-night-vscode-theme), [Dracula team, Classic](https://draculatheme.com/contribute), [Arctic Ice Studio, Nord](https://www.nordtheme.com/docs/colors-and-palettes), [morhetz, Gruvbox Dark Medium](https://github.com/morhetz/gruvbox). These are adapted color combinations, not bundled themes. No upstream source files, logos, fonts or runtime dependencies are redistributed. Preserve upstream license notices if importing assets in future. Monochrome and Terminal Default use Ratatui terminal colors.
- The six explicit palettes have independent RGB and xterm-256 swatches. Some status colors differ from upstream to meet 4.5:1 on both surfaces. The contrast test caught Latte's original indexed caution swatch at 3.70:1 on its panel; index 88 passes. Terminal Default and basic fallback preserve terminal surfaces, while Monochrome uses no color accents.
- Formatting, pedantic Clippy, locked all-target check on Rust 1.100.0 and all 705 tests passed (691 unit, 14 integration). Five new tests cover serialized IDs, capabilities, roles, contrast and a `TestBackend` panel redrawn across all eight palettes. The active UI still uses its existing colors. In phase 2 remove the transitional `dead_code` expectations as consumers land and replace the legacy color wrappers with resolved palette methods.
- [ ] After screen integration, manually verify inherited foreground/background on real light and dark terminals. The in-memory backend verifies Reset and Reverse, not the user's terminal colors.

## 2. Make every existing screen theme-aware

- [x] Pass the effective theme from the current `App` through the render entry points, including `render_too_small` and overlay helpers that do not currently take `App`. Resolve the theme once per draw where practical. Use synthetic app state in tests before exposing the selector.
- [x] Group A: migrate `common.rs`, `mod.rs`, `home.rs`, `config_screen.rs` (including Dependencies) and `queue.rs`. Keep layout and key hints intact so color regressions are easy to isolate.
- [x] Group B: migrate `explorer.rs`, `disc.rs`, `file_confirm.rs`, `track_config.rs`, `dv_dialog.rs`, `confirm_dialog.rs` and `finish.rs`. Check warnings, selected/focused combinations, disabled controls and empty lists individually.
- [x] Audit `rg 'Color::|\.fg\(|\.bg\(' src/ui`. Explain any production color literals outside palette definitions. Check blank cells, gutters, scrolling lists and areas previously covered by dialogs for stale styles.
- [x] Render two independent apps with different themes in the same test. Switch dark → light → monochrome in one backend and close an overlay. Assert the other app is unaffected and no old background remains.

**Exit:** all routes, including startup errors and resize warnings, can render under every theme without changing the meaning of any key or status.

### Phase 2 review

- `App` resolves the default palette once per client using `TERM` and `COLORTERM`. `ui::render` paints the canvas, then the active screen or resize notice, then overlays in the original order. Pre-TUI CLI errors remain plain text. No input, daemon or encoding behavior changed.
- Audit: no literal drawing colors remain outside `theme.rs`. The only production `Color::Reset` in `common.rs` checks whether selection needs reverse video on inherited surfaces. The only remaining transitional dead-code expectation covers selector metadata until phase 3.
- `TestBackend` checks all ten routes under all eight palettes at minimum width, with an overlay, and one column below minimum. A second test verifies dark → light → monochrome redraws, modal dismissal and independent clients. Real terminal color reproduction, including SSH, remains a manual check.
- Formatting, pedantic Clippy, locked all-target check on Rust 1.100.0 and all 707 tests passed (693 unit, 14 integration). Updated the README, usage guide and changelog.

## 3. Add Settings → Appearance → Theme

### Preferences and state

- [x] Implement typed defaults, stable TOML IDs and a version-tolerant read path. Reuse existing directory and safe-write conventions. A missing file uses defaults. A malformed file or unknown theme must produce a visible localized warning and preserve the original before any replacement. A write failure must not mark the draft saved.
- [x] Maintain saved and draft appearance separately from `app.config` and `saved_config`. Render from the draft. Load once at TUI startup, not on every draw or snapshot. Keep daemon configuration dirtiness separate from combined unsaved UI state: an appearance edit must not block a pending `load_daemon_settings` response.
- [x] Extend the existing quit/discard checks to cover both drafts. Accepting discard restores the saved appearance immediately; cancelling keeps the preview. Navigating to Dependencies and back must not silently save or discard. Verify reconnect, stale snapshots and daemon restart do not reset a preview.

### Controls and feedback

- [x] Add an Appearance group near Language in `src/ui/config_screen.rs`. Update field definitions, visibility, labels, value rendering, hints, grouping and selection bounds. Keep local rows editable on remote attach without unlocking protected host rows. Preserve the existing serialized-setting coverage test; add equivalent coverage for local fields.
- [x] Use existing `handle_config_key` and `adjust_config_value` in `src/main.rs`: Left/Right or `h`/`l` cycle with wraparound; Up/Down or `k`/`j` navigate; `s` saves; Esc follows discard confirmation. The entire screen previews immediately. No network request or disk write per arrow press.
- [x] Show sample status labels, selected row and progress bar when space permits. At 80×24 prioritize the active setting, current value, help, save feedback and unsaved state over a separate sample panel. Keep preview content non-interactive and clearly illustrative.
- [x] Local-only save writes preferences without `SettingsSet`. Daemon-only save preserves existing behavior, including blank-token handling. For mixed edits, save the local draft first; if that fails, skip daemon submission and leave both dirty. If daemon save fails after a local success, explicitly report which part succeeded and retain the unsaved daemon draft. Do not let an old acknowledgment overwrite a newer draft or claim everything was saved.
- [x] Use `Msg` and `t` in `src/i18n/mod.rs` for all new user-facing text, all six translations, matching placeholders and coverage entries. Keep palette names stable. Document defaults, save scope, preview/discard, troubleshooting and recovery in `README.md`, `docs/configuration.md`, `docs/usage.md` and the current `CHANGELOG.md` section.

**Exit tests:** old config with no appearance file; exact write/reload of every ID; corrupt input and failed write; preview/cancel/discard/save/relaunch; mixed-save partial failure; pending settings response during preview; reconnect; two clients; remote host locks. Demonstrate that changing only a theme produces zero daemon writes and never alters a job.

### Phase 3 review — theme selector milestone

- **Configuration → Appearance → Theme** previews immediately. The sample panel appears at 30 rows or more. At 80×24 the selector, unsaved marker and save/back controls are tested in all six languages.
- `src/config/appearance.rs` stores stable IDs in the TUI user's `appearance.toml` via the existing private TOML write and backup machinery. `src/app/settings.rs` separates local and daemon drafts, handles partial failures and keeps one outstanding daemon save so late replies cannot silently discard newer changes. No daemon fields or API changes.
- The 13 new tests cover durable local preferences, bad input and failed writes, per-client preview, remote access, navigation, quit/discard, reconnect, delayed replies, mixed saves and local field coverage. Formatting, strict pedantic Clippy, locked all-target check on Rust 1.100.0 and all 720 tests passed (706 unit, 14 integration).
- Manual review still needed on real terminals: try Mocha, Latte, Monochrome and Terminal Default; confirm readability of inherited colors and check SSH/tmux capability detection. The automated terminal tests cannot verify a physical display.

## 4. Redesign Home and Queue as a dashboard

- [x] Sketch compact and wide layouts using real `App` and snapshot fields. Review the compact version first. Do not add decorative tabs, fake metrics or shortcuts without working destinations. Keep Home as the entry point and Queue as the detailed work view.
- [x] `home.rs`: retain existing actions and focus order. Show connection state and a concise work summary when available. Preserve the conditional Esc shortcut back to the queue. Never hide a reconnect, unreadable-queue or unsaved-settings warning behind the summary.
- [x] `queue.rs`: preserve the Continue eligibility fix at `7493281`. Prioritize current stage, filename, progress and actionable messages. Show speed, ETA and media details only when provided and meaningful for that stage. Use an explicit unknown state rather than a misleading zero. Do not confuse selected and active jobs or imply that all work is sequential.
- [x] Give the remaining height to a scrollable queue with clear selection, status text and per-job progress. Keep the selected job visible while events arrive. Reserve the footer for currently valid actions. Drop optional columns before truncating status or hiding controls.
- [x] Use available width for a secondary detail pane only when both panes fit their content. Collapse to stacked/compact rows on resize. Truncate filenames by terminal display width, preserving distinguishing suffixes where possible. Test long translated labels, wide characters and combining marks.
- [x] Test empty, waiting for configuration, analyzing, ripping, encoding, verifying, failed, cancelled, completed and disconnected states using existing fixtures. Exercise selection while jobs disappear, confirmation over active work, and resize while progress updates. Keep the current daemon request paths and confirmations intact.

**Exit:** compare before/after renders at Home 50×18, Queue 60×21, 80×24 and 120×40. Review one dark, one light and one monochrome example. No new polling, duplicate commands, replacement daemon or invented telemetry.

### Phase 4 review

- Compact Home stacks the menu over the work summary. At 50×18 the previous multi-job fixture clipped both the VMAF threshold and Quit shortcut; the new layout keeps them visible. Wider terminals place the menu and summary alongside each other if the translated labels fit.
- Queue shows concurrent activity and session timing above the job list. At 60×21 and 80×24 the selected file is below the list; at 120×40 it is on the right. The split starts at 108 columns. Only visible queue rows are formatted. The current snapshot has no live encoding FPS or speed, so neither is estimated or displayed.
- Compared synthetic renders before and after the change. Seven dashboard tests cover Mocha, Latte and Monochrome; all six languages at minimum sizes; grapheme-aware filenames; job removal, resizing and cancellation; blocked and empty states; and stage changes. No daemon API or keybinding changes. Physical terminal checks are still pending.
- Formatting, pedantic Clippy, locked all-target check on Rust 1.100.0 and all 727 tests passed (713 unit, 14 integration). Updated the README, usage guide and changelog.

## 5. Bring the other workflows into the same layout

| Task | Files under `src/ui/` | Acceptance checks |
| --- | --- | --- |
| [x] Source selection | `explorer.rs`, `disc.rs`, `file_confirm.rs` | Long paths, inaccessible folders, empty drives, title selection, multi-file counts and cancellation remain clear. Preserve browse limits. |
| [x] Track selection | `track_config.rs`, `dv_dialog.rs` | Focus, selected tracks, unavailable choices and apply-to-remaining are distinct. Dolby Vision warnings and consequences remain readable. |
| [x] Settings polish | `config_screen.rs` | Section navigation, dynamic rows, inline cursor, scrolling, read-only host hints, dependency failures and preview work together. |
| [x] Confirmations and results | `confirm_dialog.rs`, `finish.rs` | Keep safe default choices, exact action wording, verification failures, source retention/deletion outcomes and per-job errors visible. Never imply success just because progress reached 100%. |

- [x] Reuse the same panel, focus, footer and overlay helpers. Avoid extra borders when they cost a required row. Preserve translations and use text plus a symbol or modifier for important states.
- [x] Run keyboard workflows from source selection through confirmation, queue and results with synthetic data. Test Esc/back at each stage. Never use valuable source files for visual checks.

### Phase 5 review

- All screens except Home share `dashboard::page` for the header, notices and footer. Lists format only visible rows, details scroll no further than their last line, and dialogs size themselves to their text. The full-screen borders around titles are gone.
- Footers list only the actions the current row, focus and connection accept. No key bindings, requests or daemon behavior changed.
- Results come from one renderer for single and multiple files. The overall heading is a success only when every job is Done; an unfinished or unverified job names its stage. A failed verification states that the source was kept and never invents a reason.
- Settings headings now follow the visible rows. Previously Picture had no heading and Rate factors lost its heading with hardware encoders.
- At 80×24 a Track configuration notice yields rows to the file details, both track panels and Continue. A long "not included" subtitle reason can be shortened from its end.
- Eleven workflow tests cover all six languages at minimum sizes, long and wide-character names, blocked and locked states, every confirmation, each result outcome and Esc at each stage from file selection to results. Physical terminal and disc checks are still pending.
- Formatting, pedantic Clippy, locked all-target check on Rust 1.100.0 and all 738 tests passed (724 unit, 14 integration). Updated the README, usage guide and changelog.

## 6. Add optional appearance refinements

- [x] Icons: Unicode by default, ASCII for compatibility, Nerd Font only by explicit opt-in. Centralize glyphs, reserve display width and keep text labels. Never require fonts or try to install them.
- [x] Borders: rounded by default, plain as an alternative. Apply consistently to dialogs and preview. Verify no layout shifts or clipped corners.
- [x] Motion: add an on/off preference for indeterminate work only. Use existing redraw timing, a deterministic test clock and a static alternative. Never animate a fake percentage. Verify idle redraws and daemon traffic do not increase.
- [x] Implement and test each control separately within the phase, reusing phase 3 persistence, translations, save/discard tests and docs. Confirm defaults for old theme-only files. Keep the theme selector usable if these refinements are deferred.
- [x] Defer CPU/GPU charts, bitrate history, custom palette files and new navigation tabs. Treat any additional telemetry or daemon protocol change as a separate proposal.

### Phase 6 review

- Tokyo Night is the default and comes first in the cycle. A saved theme is kept; a missing file or `theme` entry now gives Tokyo Night.
- `src/ui/icons.rs` holds every status and file symbol in all three sets. The resolved palette carries the icon set, border type and animation step, so screens need no extra state. ASCII mode finishes each frame by replacing borders, bars and punctuation cell for cell. This also affects those characters in displayed names, never the names themselves.
- Motion defaults to on. `App::animate` derives a 250 ms step from elapsed time at the existing redraw. It adds no timer, polling or requests. Encoding, CRF search and ripping report percentages and never animate; a disconnected snapshot stays still.
- Tests cover one-cell glyphs, distinct stages, layouts of all ten routes and a dialog in every icon and border set, ASCII-only output, a fixed clock, save, discard, relaunch and theme-only or invalid files.
- Formatting, pedantic Clippy, locked all-target check on Rust 1.100.0 and all 747 tests passed (733 unit, 14 integration).
- [ ] Check Nerd Font symbols, rounded corners and the spinner in real terminals during phase 7.
- CPU/GPU charts, bitrate history, custom palettes and new tabs remain deferred.

## 7. Release checklist

- [ ] Render every screen at its minimum and one column or row below it. Current minimums from `src/ui/mod.rs`: Home 50×18; Track Config and Configuration 80×24; Finish 70×24; remaining screens 60×21. Check localized too-small messages, resize recovery and overlay dismissal. Also test 80×24 and 120×40.
- [ ] Automated: all eight palettes on representative normal, selected, disabled, warning and error cells; all six languages for affected labels and hints. Prefer targeted assertions on text, styles and actions over large brittle full-screen snapshots.
- [ ] Manual: truecolor dark and light, limited-color terminal, SSH or tmux, no Nerd Font, motion disabled. Change theme while attached to active work, save, reopen, discard a second change and confirm queue continuity. Record terminal, dimensions and any untested environments.
- [ ] Review `git diff 4.0...HEAD` for scope, docs and test coverage. Verify no new daemon permissions, encoding flags, deletion behavior, token exposure or queue format changes.
- [ ] Follow `.github/workflows/rust.yml` and `AGENTS.md` for Rust commits: `cargo fmt`, `cargo fmt -- --check`, `cargo clippy --all-targets -- -W clippy::pedantic -D warnings`, `cargo test --all-targets`, and `cargo +<rust-version> check --locked --all-targets` using the version in `Cargo.toml`. Record failures and skipped checks; do not hide baseline drift in UI commits.
- [ ] Review each milestone locally before continuing. Keep commits on `4.0theme`; no push or merge without explicit instruction.
