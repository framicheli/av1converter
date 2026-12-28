# Experimental H.266 and AV2: design and delivery plan

**Decision:** Offer both codecs for real encodes. H.266 produces a movie. AV2 exports just the video to IVF. AV1 remains the default and the only codec eligible for automatic selection, disc conversions or source deletion.

**Status:** Option A selected. The scope and safeguards below are proposed for review. These are milestones, not features available in the current release.

## Approaches

- **A. Support both through FFmpeg now (selected).** Users with the required builds can try either encoder. AV2 needs a patched build and a separate video-only confirmation. The daemon still owns every job, subprocess and output.
- **B. Ship H.266 and wait for AV2 movie support.** This avoids special handling for IVF but gives users no way to try AV2. A disabled placeholder would not meet the goal.

No bundled FFmpeg, standalone encoder pipeline or automatic installation. The two integrations can ship independently after the shared safeguards are in place.

## What the user sees

| Target in Settings | Encoder | Output with default naming | Quality check |
| --- | --- | --- | --- |
| AV1 | Existing software and hardware choices | `Movie_av1.mkv` by default | Unchanged |
| H.266 / VVC (Experimental) | VVenC (`libvvenc`) | `Movie_vvc.mkv` or `Movie_vvc.mp4` | Existing optional VMAF |
| AV2 (Experimental) | SVT-AV2 (`libsvtav2`) | `Movie_av2.ivf` only | None; always marked unverified |

Show unavailable targets with the reason reported by the daemon. Never silently change encoders. Keep the experimental label in Settings, job confirmation, queue and results. Start with **SDR files only** for both experiments. Reject HDR, Dolby Vision and staged disc inputs with an explanation rather than dropping metadata or tone-mapping automatically.

Before confirming AV2, replace the track choices with a summary like this:

```text
AV2 (Experimental) → Movie_av2.ivf
Video only. No audio, subtitles, chapters or attachments.
No VMAF check. The original will be kept.
[Cancel]  [Export video only]
```

A successful export means the encoder finished and wrote a structurally valid IVF file. It does not mean the video was decoded, scored or proven playable.

## Milestone 1 — Prove the tools work

Run two independent checks outside the app with short, generated SDR footage containing audio. Record the FFmpeg and ffprobe versions, build options, exact commands and observed output for the installation guide. Use a matching tool pair on the daemon host; do not replace the user's normal installation.

- **H.266:** Use [FFmpeg with libvvenc](https://ffmpeg.org/ffmpeg-codecs.html#libvvenc). Try `yuv420p10le`, fixed `-qp` and `-preset`. Test MKV and MP4 separately. Probe for `vvc`, decode the file and run the project's VMAF comparison with libvmaf available. Check audio, subtitles and duration on a multi-track sample.
- **AV2:** Start from the [SVT-AV2 v0.1 FFmpeg integration](https://github.com/AOMediaCodec/SVT-AV2/blob/v0.1/ffmpeg_plugin/README.md) for FFmpeg `n9.0`. Do not assume the patches apply to 9.1. Test `-c:v libsvtav2 -f ivf` with 8-bit SDR, a supported CRF and preset. Check `DKIF`, the `AV02` codec tag, dimensions and nonempty packet data. Compare FFmpeg progress with source video duration, including a sample where audio outlasts video. Do not equate packet and displayed frame counts.

**Exit:** Each path has a reproducible working example or a specific blocker. A failed container check blocks that container, not the other codec. The inspected Homebrew FFmpeg 9.1 has neither encoder; a missing dependency is not a passing encode test.

## Milestone 2 — Establish the shared queue and safety rules

1. **Configuration.** Keep `encoder` as the stored selection and derive the codec from it. Let the TUI present codec and encoder without saving conflicting values. Keep AV1 detection, existing names, presets and custom suffixes compatible. Use codec-specific fixed quality and speed settings; leave AV1's preset tables, automatic CRF search and retry values untouched. Update `src/config/`, `src/main.rs` and `src/ui/config_screen.rs` together, including `SERIALIZED_SETTING_PATHS` and `CONFIG_ITEMS`.
2. **Availability.** Extend `src/config/encoder_detect.rs` and `src/utils/deps.rs`. An encoder listing or the current one-frame null output is insufficient. Run bounded, cancellable sample probes on the daemon outside the queue lock, clean their scratch files and expose results through daemon snapshots. Check the actual muxer and, for VVC, the decoder. Missing VMAF is distinct from a missing encoder. Recheck before starting a job if capabilities changed.
3. **Consent.** In `src/daemon/api.rs`, validate the experimental target explicitly in `POST /api/job/tracks`. Require a matching confirmation for each experimental job; do not inherit one from AV1, a stale client or “apply to remaining”. Persist the confirmed target in `src/queue/job.rs`. Old queue entries imply AV1, never consent to an experiment. A job returning to AV1 from an experiment also needs confirmation before AV1 deletion rules can apply.
4. **Lifecycle.** On target changes, return affected waiting jobs to `AwaitingConfig`, recompute remux defaults and output paths, and leave running and finished jobs alone. In `src/queue/state.rs` and `src/daemon/mod.rs`, check approval again on retry, recovery and dispatch. A changed source invalidates approval. Keep unique names, custom suffixes, configured directories and browse-root checks. An AV1 input targeting either experiment must be decoded and encoded, not automatically copied. Disable remux for experimental jobs in this first release.
5. **Source safety.** Enforce the experimental exclusion in `src/encoder/mod.rs` before deletion can run, regardless of global settings or scores. Keep AV1's existing checks and ledger intact. Reject disc ripping into an experimental target and prevent pending or restored staged jobs from entering experimental workers. Do not treat refusal as success in `src/disc/staging.rs`.

**Exit:** Tests cover old and new `config.toml` and `queue.json` round trips, corrupt-file handling, stale API requests, settings changes, restart, retry and staged files. With deletion enabled, both experimental sources survive success, cancellation and errors, including passing VVC scores. No experimental job reaches a source removal operation. Existing AV1 remux and deletion tests still pass.

## Milestone 3 — Deliver H.266 movie encoding

- Add VVenC arguments in `src/encoder/command_builder.rs` using the proven pixel format, QP and speed range. Do not send SVT-AV1 parameters or run AV1's automatic CRF search.
- Enable only the MKV and MP4 combinations that pass their checks. Reject WebM. Reuse existing audio, subtitle, chapter and attachment handling where the container supports it. Keep VMAF optional, with the existing low-score and verification-failure outcomes.
- Test real output in `src/encoder/end_to_end.rs` for each supported container, including an AV1 input. Check codec, streams, decoding, VMAF and preservation of the original with deletion enabled.

**Exit:** A user can select VVC, confirm a movie, run it through the daemon and see its actual verification outcome. An unavailable build gives an actionable explanation without starting a conversion.

## Milestone 4 — Deliver AV2 video-only export

- Force IVF without changing saved movie-container preferences. In `src/daemon/mod.rs` and `src/encoder/command_builder.rs`, select only the primary video (`0:V:0`), omit sidecar inputs, disable chapter and metadata copying, and exclude all other streams. Reject conflicting API options. Use AV2's own CRF scale and preset range, not AV1's. Start with the tested 8-bit SDR format.
- Bypass VMAF, quality search and automatic re-encoding. In `src/encoder/ffmpeg.rs`, check the IVF partial before publishing, retaining cancellation, short-output detection and exclusive publication. Test how IVF timing behaves before relying on ffprobe duration. Reject malformed, empty or truncated output; never label a structural check as quality verification.
- Carry the export target through `src/queue/worker.rs`, snapshots and `src/ui/` results. Show the output size but exclude video-only exports from movie savings totals, including after clearing the queue. Do not count omitted audio as compression savings.

**Exit:** A patched build produces an actual AV2 IVF file from a multi-track source. No audio, subtitle, sidecar, chapter or attachment is included. The UI reports an unverified export and the source remains byte-for-byte unchanged. Negative tests cover invalid IVF, unavailable encoder, cancelled export, collision and restart.

## Release checks for each codec

- Exercise Settings → daemon request → snapshot → confirmation → queue → result in `src/ui/workflow_tests.rs`, including an attached client with different local dependencies. Keep daemon authentication, root confinement and remote read-only restrictions unchanged.
- Add `Msg` entries to `ALL_MESSAGES` and every language. Update `README.md`, `CHANGELOG.md` and the relevant installation, configuration, usage, daemon and disc-ripping pages as each feature ships. Document the tested toolchain and limitations, not just the encoder names.
- Run formatting, pedantic Clippy, all-target tests and the locked minimum-Rust check from [the Rust workflow](../../../.github/workflows/rust.yml). Run the stock-build failure cases and the real encode tests on capable builds. Report skips separately; a skipped real encode does not qualify a codec for release.

Exact quality defaults, probe timeouts and supported container combinations depend on the first milestone. Defer HDR support, disc workflows, automatic deletion and AV2 movie containers rather than guessing at their safety.
