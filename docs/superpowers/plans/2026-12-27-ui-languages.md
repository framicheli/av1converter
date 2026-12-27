# Ten UI Languages Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship Japanese, Russian, Brazilian Portuguese and Modern Standard Arabic together, with one source file per language.

**Architecture:** Keep `t(Language, Msg) -> &'static str` as the sole public lookup. Dispatch to ten private Rust modules, each with an exhaustive `match msg`. The existing Settings, config and daemon paths continue to use `Language`.

**Tech Stack:** Rust 1.101 minimum, Serde, TOML, Ratatui 0.30.2 and Crossterm 0.29. No new dependencies.

**Spec:** [Ten interface languages in one release](../specs/2026-12-27-ui-languages-design.md) (proposal for approval before implementation).

## Global Constraints

- One release. The two commits below separate code movement from new translations, not the rollout.
- Keep `en, it, es, fr, de, zh` unchanged. Append `ja, ru, pt, ar` in that order. Default to English only when the setting is absent.
- Preserve the original strings, keybindings, screen minimums, daemon restrictions and track preferences. Keep IDs, paths, flags and placeholder names literal.
- Run the repository's Rust checks below before each code commit. Commit locally on the current branch; do not push.

## Review Focus

1. Shared match arms and multiline literals can disappear during extraction. Compare every old result, not just key counts.
2. A translation can introduce a placeholder even when English has none. Compare both directions, including duplicates.
3. An unsupported code must not silently reset the configuration. Exercise file loading and daemon settings.
4. Wide glyphs and long labels must leave warnings, the selected answer and help keys visible at minimum sizes.
5. Arabic with Latin filenames, digits and punctuation must be readable on a real terminal as well as intact in the buffer.

---

### Task 1: Split the six existing catalogs without changing output

**Files:** Modify `src/i18n/mod.rs`. Create `src/i18n/en.rs`, `it.rs`, `es.rs`, `fr.rs`, `de.rs` and `zh.rs` in that directory.

**Interfaces:** Keep `pub fn t(lang: Language, msg: Msg) -> &'static str` and `pub fn quality_description(lang: Language, score: f64) -> &'static str`. Each catalog exposes only `pub(super) fn t(msg: Msg) -> &'static str`.

- [ ] **Capture the baseline.** Run `git status --short` and `cargo test i18n::`. In the inline tests temporarily collect the original results in a deterministic order using `ALL_MESSAGES` and `Language::ALL`:

```rust
let mut rows = Vec::new();
for &msg in ALL_MESSAGES {
    for lang in Language::ALL {
        rows.push(format!("{lang:?} {msg:?} {:?}", t(lang, msg)));
    }
}
assert_eq!(rows.len(), 456 * 6);
```

- [ ] **Save the comparison fixture outside Git.** Write `rows.join("\n")` to a fresh temporary file in the baseline run. Switch the temporary test to `assert_eq!(rows.join("\n"), std::fs::read_to_string(path).unwrap());` and run it before changing the lookup. If the key count has grown, reconcile the enum and `ALL_MESSAGES` first.
- [ ] **Extract by key.** Use the original resolved strings, including combined language arms, combined message arms and block literals. Keep message order consistent across files. In `mod.rs`, declare the modules and replace the nested lookup with one exhaustive `match lang`. Leave the public enum, VMAF thresholds and callers alone. No generated files at build time.
- [ ] **Prove parity.** Run `cargo test i18n::`. Require all 2,736 original pairs to match exactly. Remove the temporary test and fixture after comparison. Run the Rust checks below.
- [ ] **Commit only the split:** `style: split existing translations by language (src/i18n)`.

### Task 2: Add all four languages and validate them together

**Files:** Create `src/i18n/ja.rs`, `src/i18n/ru.rs`, `src/i18n/pt.rs`, `src/i18n/ar.rs`. Modify `src/i18n/mod.rs`, tests in `src/config/mod.rs`, `src/daemon/api.rs` and `src/ui/workflow_tests.rs`, plus `README.md`, `docs/configuration.md`, `CHANGELOG.md` and the translation checklist in `AGENTS.md`.

**Interfaces:** Task 1's catalog function; `Language::{Japanese, Russian, Portuguese, Arabic}`, `Language::ALL`, `display_name(self) -> &'static str`, `cycle(self, forward: bool) -> Self`. Reuse `AppConfig::save_to_path`, `AppConfig::load_from_file` and `merged_settings`.

- [ ] **Test selector order and wraparound.** Add `language_choices_wrap_in_both_directions` to `src/i18n/mod.rs`. Run `cargo test language_choices_wrap_in_both_directions` and confirm it fails on the six-choice list.

```rust
assert_eq!(Language::ALL.map(Language::display_name).as_slice(), &[
    "English", "Italiano", "Español", "Français", "Deutsch", "中文",
    "日本語", "Русский", "Português (Brasil)", "العربية",
]);
for (i, lang) in Language::ALL.into_iter().enumerate() {
    assert_eq!(lang.cycle(true), Language::ALL[(i + 1) % 10]);
    assert_eq!(lang.cycle(false), Language::ALL[(i + 9) % 10]);
}
```

- [ ] **Test persistence and rejection.** Keep the omitted-language assertion in `language_defaults_and_round_trips`. In `config_save_round_trips_privately_without_leaving_a_temp_file`, make `cfg` mutable. For each `Language::ALL` entry paired with `["en", "it", "es", "fr", "de", "zh", "ja", "ru", "pt", "ar"]`, set `cfg.language`, call `cfg.save_to_path(&path).unwrap()` and assert:

```rust
assert!(std::fs::read_to_string(&path).unwrap().lines()
    .any(|line| line == format!("language = \"{code}\"")));
assert_eq!(AppConfig::load_from_file(&path).unwrap(), cfg);
```

  After the existing file-permission checks, write `language = "xx"` and assert `AppConfig::load_from_file(&path).is_err()`. Keep the existing unreadable-file backup test.
- [ ] **Test the daemon boundary.** In `src/daemon/api.rs` alongside `a_partial_settings_body_keeps_the_live_values`, run the following for `local` in `[true, false]` and `code` in `["ja", "ru", "pt", "ar"]`. Confirm valid new codes are rejected before implementation.

```rust
let current = live();
let merged = merged_settings(&json!({"language": code}), &current, local).unwrap();
assert_eq!(serde_json::to_value(merged.language).unwrap(), json!(code));
assert_eq!(merged.daemon, current.daemon);
assert_eq!(merged.disc, current.disc);
assert!(merged_settings(&json!({"language": "xx"}), &current, local).is_err());
```

- [ ] **Tighten coverage.** In `placeholders_survive_every_translation`, remove the `continue` for empty English placeholder lists. Retain sorted multiset equality. Add `ブラウザ`, `браузер` and `متصفح` to `no_message_points_to_a_browser`; it already checks `navegador`.
- [ ] **Translate and register.** Add all four variants with the spec's Serde codes and selector labels, append them to `ALL`, and dispatch to their modules. Translate every `Msg` from the English catalog in context (456 per language today, 1,824 new entries). Keep logical Unicode order, the same placeholders, technical names and shortcut letters. Do not copy English as a fallback. Review deletion, cancellation, proxy lockout and source-retention messages against their English meanings.
- [ ] **Extend the explicit UI fixture.** In `the_autostart_hint_says_it_applies_immediately`, add the following independent expectations for the closing sentence of `Msg::CfgDaemonAutostartHint`:

```rust
(Language::Japanese, "保存せずにすぐ反映されます。"),
(Language::Russian, "Действует сразу, без сохранения."),
(Language::Portuguese, "Entra em vigor imediatamente, sem salvar."),
(Language::Arabic, "يسري فورا دون حفظ."),
```

- [ ] **Check the UI.** Run `cargo test i18n::`, `cargo test config::`, `cargo test daemon::api::tests::settings`, `cargo test workflow_tests` and `cargo test descriptions_fit_the_minimum_size`. Confirm each filter runs tests. Existing `Language::ALL` loops must pass for all ten languages, particularly Settings at 80×24 and `the_skip_dialog_shortens_a_long_name` at 60×21. Check that `-S02E09.mkv`, both choices and the selected No survive substitution. Shorten wording without losing consequences; do not relax assertions or enlarge minimums.
- [ ] **Check real terminals before release.** With a disposable config and matching daemon/TUI builds, select each new language, save, restart the daemon and reattach. Check Settings, Help, the queue and a cancellation prompt without confirming it. In a terminal with Arabic support check connected letters, word order, `film-S02E09.mkv`, `95%`, `Shift+Tab` and punctuation after a resize. Record terminal, version, font and results. If unreadable, stop and revisit the rendering decision for the whole release. Never reverse stored strings or paths.
- [ ] **Document and verify.** List ten choices in `README.md`, the exact codes, downgrade guidance and observed Arabic terminal limitations in `docs/configuration.md`, and all four additions under `4.0.0` → `Added` in `CHANGELOG.md`. Update `AGENTS.md` to require every catalog and the `ALL_MESSAGES` list instead of a fixed count. Run the checks below and review the diff for unrelated files.
- [ ] **Commit one feature:** `feat: add Japanese, Russian, Portuguese and Arabic (i18n, config, daemon, UI tests, docs)`.

### Rust checks before each code commit

```sh
cargo fmt
cargo fmt -- --check
cargo clippy --all-targets -- -W clippy::pedantic -D warnings
cargo test --all-targets
cargo +1.101.0 check --locked --all-targets
git diff --check
```

Require successful exits. Report missing toolchains, dependency skips, unreviewed translations or unavailable terminal checks explicitly. Automated tests cannot certify linguistic accuracy or Arabic shaping.
