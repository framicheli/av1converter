# Ten interface languages in one release

**For review.** The requested scope is one file per language and a single release for Japanese, Russian, Portuguese and Arabic. The regional choices and Arabic presentation below are proposals.

## What users get

Keep the six existing choices in order, then append these four in Settings. English remains the default when `language` is absent. The choice applies to the interface and translated daemon messages, not audio or subtitle preferences.

| Setting | Selector | Translation |
| --- | --- | --- |
| `ja` | 日本語 | Japanese |
| `ru` | Русский | Russian |
| `pt` | Português (Brasil) | Brazilian Portuguese, one Portuguese option |
| `ar` | العربية | Modern Standard Arabic |

Use the existing Settings save path. A saved choice must survive a daemon restart and reattach. Old configurations must load unchanged. Older binaries may reject new codes, so users should select an original language before downgrading.

## Approaches

- **One Rust module per language (recommended).** Move the strings to `src/i18n/{code}.rs`. Each module matches every `Msg` explicitly. Rust flags missing entries at build time and the binary still runs without external files.
- **One data file per language.** Easier for translators unfamiliar with Rust, but needs parsing and key validation to retain the same guarantees. No runtime language packs are requested.

Keep `Language`, `Msg`, `t`, `quality_description` and coverage tests in `src/i18n/mod.rs`. No new dependencies, runtime loading, wildcard fallbacks or changes to callers. Preserve every existing translation byte for byte. All 456 current keys need translations in all four additions, including warnings, errors and help. Include any new keys added before implementation.

## Arabic and terminal support

Keep the current panel order, keybindings and navigation. Store Arabic in logical Unicode order. Use the terminal's text rendering rather than reversing strings or modifying filenames. Verify joined letters and mixed-direction text on a real terminal with Arabic support. Document the tested terminal and limitations. A mirrored layout and a custom text renderer are outside this proposal.

## Release decision

Ship all four together only when the ten catalogs pass coverage, placeholder, persistence and minimum-size UI checks. Review the meaning of deletion, cancellation and remote-access warnings in each new language. A passing buffer test alone does not establish Arabic readability. If the real-terminal check fails, bring back the failing example and revisit rendering before release, rather than silently dropping Arabic or shipping it unreadable.
