# AV1Converter

One Rust binary drives FFmpeg through a shared pipeline. The terminal UI (TUI) starts or joins a persistent daemon. Only the daemon owns conversions, queue recovery and staging cleanup.

## Non-negotiable invariants

**When in doubt, keep the source.** Auto-deletion requires `delete_source_on_success`, an uncancelled encode and both mean and minimum sampled-frame VMAF scores at or above `vmaf_threshold`. A passing score alone is insufficient. Preserve the stream, picture and metadata checks and their explicit opt-ins in [Source deletion](docs/usage.md#source-deletion).

In `src/encoder/mod.rs`, `decide_deletion` checks preservation, file identities and output durability. `record_and_delete` writes and flushes `deletions.jsonl` before removing the source. If any check or ledger write fails, keep the source.

**Protect the daemon.** Default to loopback. Require a bearer token of at least 32 characters for API access. Non-loopback binds require `allow_insecure_lan` and a nonempty `browse_root`. Confine request paths and restored jobs to the configured root, including through symlinks. See `src/daemon/api.rs` (`within_root`, `confined_path`) and [daemon access rules](docs/daemon.md).

## Working principles

For questions and reviews, inspect and report without editing. For changes:

- Check `git status`, relevant callers, tests and any related plans in `.claude/plans/` if present. Preserve unrelated work and avoid duplicating planned work.
- Make the smallest complete change. Reuse existing patterns and dependencies. Keep unrelated refactors out of the diff. Ask before irreversible actions or ambiguous product decisions.
- For bugs, reproduce the failure and fix its cause. For features, identify affected interfaces and acceptance criteria. For refactors, verify behaviour before and after.

## Architecture map

Source paths are relative to `src/`. Run `cargo run` for the TUI or `cargo run -- --start-foreground` for the daemon. Set `AV1_DEBUG=1` for debug logs. See [Prerequisites](README.md#prerequisites) for FFmpeg features and MakeMKV.

- Pipeline: `analyzer/` → `queue/job.rs` → `queue/worker.rs` → `encoder/mod.rs`. `encoder/command_builder.rs` builds FFmpeg arguments, `encoder/ffmpeg.rs` runs them and `verifier/vmaf.rs` scores the output.
- TUI: `main.rs` handles keys, `app.rs` owns state, `ui/` renders screens and `daemon/client.rs` connects attached sessions.
- Daemon: `daemon/mod.rs` coordinates workers, `daemon/server.rs` routes requests and `daemon/api.rs` handles them.
- Disc: `disc/` stages MakeMKV titles for the normal queue.

## Change checklist

| When changing… | Check in the same change |
| --- | --- |
| UI features | Use daemon requests and snapshots from input to rendering. Never start a replacement on reconnect. Remote clients have read-only access to `daemon.*`, `disc.*` and autostart. |
| Adding a setting | Update `AppConfig`, `SERIALIZED_SETTING_PATHS` in `config/settings.rs` and `CONFIG_ITEMS` in `ui/config_screen.rs`. |
| User-facing text | Use `Msg` and `t` in `i18n/mod.rs`. Add the variant to `ALL_MESSAGES` and translate it in every `i18n/<language>.rs` file with matching placeholders. |
| Deletion or daemon safeguards | Test failure paths. Assert that the source survives or that access is denied. |
| `queue.json` or `config.toml` | Write, reload and assert exact values. Corrupt the file and verify error reporting or backup recovery, not silent defaulting. |

## Testing and verification

Use inline `#[cfg(test)]` modules and sentence-like test names. Run `cargo test <substring>` while iterating. Test shipped functions at boundaries and on errors. Assert exact values or variants with `assert_eq!` or `assert!(matches!(…))`. Would the test fail if the behaviour were removed or inverted? Never weaken assertions to pass.

Poll for conditions instead of sleeping or asserting elapsed time. `encoder/end_to_end.rs` uses real FFmpeg; skip only for missing dependencies or features. Unix disc tests use the fake `makemkvcon` in `disc/testing.rs`.

Before committing Rust changes, follow `.github/workflows/rust.yml` from the repository root:

```bash
cargo fmt
cargo fmt -- --check
cargo clippy --all-targets -- -W clippy::pedantic -D warnings
cargo test --all-targets
```

Run `cargo check --locked --all-targets` with the minimum Rust version declared in `Cargo.toml` (`rust-version`), not just the default toolchain. For documentation-only changes, verify claims, paths and links against the repository instead.

## Documentation and commits

- For user-visible changes, add a user-facing entry under the current version in `CHANGELOG.md` (Added, Changed or Fixed). Flag incompatible CLI or configuration changes under Breaking changes too.
- For behaviour, keybinding, CLI or setting changes, update the `README.md` overview and the relevant `docs/` page in the same commit.
- Describe code with doc comments on items and short `//` comments. Put rationale in commit messages, not comments. Omit history and agent markers.
- Commit locally on the current branch. Never push. Use one logical change per commit: `feat|fix|docs|style: <plain description> (<files touched>)`. Commit pre-existing formatting drift separately as `style:` without staging unrelated work.

## Completion criteria

Review the diff against the applicable checklist rows and the request. Report what changed, checks actually run, failures, skipped checks and remaining risks.
