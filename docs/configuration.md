# Configuration

Configuration is stored at `$XDG_CONFIG_HOME/av1converter/config.toml` (default `~/.config/av1converter/config.toml`). On Windows it is `%APPDATA%\av1converter\config.toml` unless `XDG_CONFIG_HOME` or `HOME` is set (Git Bash and MSYS2 set `HOME`), in which case the paths above apply.

Use the TUI's Settings screen while the daemon is running. To edit `config.toml` directly, stop the daemon first so a later save cannot overwrite your changes. The first run writes a complete file. The excerpt below leaves out the `[presets.*]` tables, so edit the generated file rather than replacing it with this block.

```toml
language = "en"                # UI language: en, it, es, fr, de, zh, ja, ru, pt, ar (English if omitted)
encoder = "SvtAv1"             # Selected encoder: Nvenc, Qsv, Amf, SvtAv1 (auto-detected on first run, then overridable)
                               # Vvenc writes experimental H.266 and is never picked automatically
                               # SvtAv2 selects AV2 (Experimental) and always writes MP4
quality_preset = "medium"      # Quality preset: low, medium, high, custom (new files get medium; a file without this key loads as custom)

[quality]
vmaf_threshold = 90.0          # Mean and min sampled-frame VMAF must both meet this (0–100; above 0 while delete_source_on_success is on)
vmaf_enabled = true            # Enable/disable VMAF verification after encoding
delete_source_on_success = false  # Delete source when mean and min VMAF both meet the threshold
crf_mode = "fixed"             # fixed: the presets-table value; auto: search the CRF on samples against vmaf_threshold (needs vmaf_enabled)

[performance]
svt_preset = 4             # SVT-AV1 preset: 0 (slowest) – 13 (fastest)
nvenc_preset = "p4"        # NVENC preset: p1 (fastest) – p7 (slowest, best quality)

[vvc]                      # Only with encoder = "Vvenc"
qp = 24                    # Fixed quality: 0 (best) – 63; quality_preset and crf_mode do not change it
preset = 2                 # VVenC preset: 0 (fastest) – 4 (slowest)

[output]
suffix = "_av1"            # Appended to output filenames; the default becomes _vvc for H.266
container = "mkv"          # Output container: mkv, mp4 or webm (anything else falls back to mkv)
same_directory = true      # Write output next to source file
# output_directory = "/path/to/output"  # Existing directory; required when same_directory = false and for disc rips

[tracks]
preferred_audio_languages = ["eng", "ita"]
preferred_subtitle_languages = ["eng"]
select_all_fallback = true # Default: select all tracks if no preferred language is found (set false for first-audio / no-subs fallback)

[audio]
default_mode = "copy"          # What newly queued files start as: "copy" or "opus"
opus_bitrate_per_channel = 64  # kbps per channel (16–256); stereo → 128k, 5.1 → 384k
skip_already_opus = true       # Leave tracks that are already Opus alone

[video]
crop = false                    # Detect black bars and crop them away
deinterlace = false             # Detect interlaced video and deinterlace it (bwdif)
inverse_telecine = false        # With deinterlace: restore telecined film (NTSC DVD) to its original frames
disc_rips_only = false          # Crop and deinterlace only titles ripped from a disc
delete_processed_source = false # Allow source deletion when the output was cropped or deinterlaced
delete_hdr10plus_source = false # Allow source deletion when the source's HDR10+ dynamic metadata is dropped

[daemon]
bind_address = "127.0.0.1" # Loopback by default; see the security notes in docs/daemon.md
port = 8399
browse_root = ""           # Confine the file browser to this directory ("" = whole filesystem; required when binding off-loopback)
auth_token = ""            # API secret (empty or under 32 bytes = regenerate on next start)
allow_insecure_lan = false # Required to bind off-loopback over plain HTTP
behind_proxy = false       # Treat every request as remote; set when a reverse proxy on this host forwards to the daemon

[disc]
# makemkvcon_path = ""      # Unset: PATH, then the platform's MakeMKV install location
# staging_directory = ""    # Where ripped titles wait to be encoded (unset = a private per-user folder under the system temp directory)
```

## Interface language

Open **Configuration → Language**, use `←` / `→` to preview a language and press `s` to save. This changes the interface and daemon messages, not the audio or subtitle preferences under `[tracks]`.

The `language` codes are English (`en`), Italian (`it`), Spanish (`es`), French (`fr`), German (`de`), Chinese (`zh`), Japanese (`ja`), Russian (`ru`), Brazilian Portuguese (`pt`) and Modern Standard Arabic (`ar`). Before downgrading, save a language the older version recognizes, such as English. An unknown code prevents the configuration from loading.

Arabic keeps the same panel order and keys. Use a terminal with Arabic letter shaping and bidirectional text support. If letters appear disconnected or filenames and numbers appear out of order, try another terminal or switch languages.

## Local appearance

The TUI reads `appearance.toml` beside your user’s `config.toml` when it starts. A missing file uses the defaults below. To create the file, change a setting in [Configuration → Appearance](usage.md#terminal-colors) and press `s`. For example:

```toml
theme = "tokyo-night"
icons = "unicode"     # unicode, ascii or nerd-font
borders = "rounded"   # rounded or plain
motion = true         # Animate work that has no percentage
```

A missing entry uses its default. Valid theme IDs: `tokyo-night`, `catppuccin-mocha`, `catppuccin-latte`, `dracula`, `nord`, `gruvbox`, `monochrome`, `terminal-default`. Do not add these entries to the daemon’s `config.toml`. Over SSH, the account running the TUI owns this file. Clients with the same config directory share saved defaults on their next launch, not live previews.

If the file is invalid or a value is unknown, the TUI warns and uses the default appearance. Correct the file and reopen the TUI, or save your choices again in Settings. The TUI backs up an invalid file as `appearance.toml.unreadable-…` before replacing it. To reset to defaults, rename `appearance.toml` and reopen the TUI. No daemon restart is needed.

If you edit both appearance and daemon settings, `s` saves the appearance first. A local write failure stops the save before anything is sent to the daemon. If the daemon rejects its settings, the appearance stays saved and you can correct and retry the remaining edits.

## Notes

**Unreadable file.** If `config.toml` cannot be read or parsed, the TUI and daemon refuse to start and leave the file untouched. Fix the reported problem or restore a known-good copy, then try again. `--restart` checks the file before stopping a running daemon.

**Quality presets.** Each resolution preset exposes per-encoder quality values (`crf`, `nvenc_cq`, `qsv_quality`, `amf_quality`). `film_grain` synthesis strength is SVT-AV1 only. `quality_preset` controls how those values are managed: `low`, `medium`, and `high` apply built-in values across every tier at once (the `[presets.*]` tables are rewritten whenever the configuration is loaded or saved), while `custom` lets you edit every tier in Settings or `config.toml`. If you switch from `custom` to another preset in Settings, switching back restores your values until you close the TUI. Discarding changes drops only the values entered since the last save.

**CRF selection.** With `crf_mode = "fixed"` every encode uses its tier's value from the presets table. With `"auto"`, that value is only the starting point of a sample search for the highest value that meets `vmaf_threshold` (see [Automatic CRF](usage.md#automatic-crf)). The search applies to whichever encoder is selected, through its own quality value (`crf`, `nvenc_cq`, `qsv_quality` or `amf_quality`). It needs VMAF: with `vmaf_enabled = false`, `auto` behaves like `fixed` and the TUI hides the row.

**Output directory.** When `same_directory` is disabled, `output_directory` is required and must be an existing directory; a leading `~` is expanded. A saved directory that has since disappeared does not block saving other settings: the save goes through with a warning. A new or changed `output_directory` must exist and lie inside `browse_root` even while `same_directory` is on, since disc rips always write there; it cannot be cleared while ripped titles are waiting to encode.

**Daemon startup.** The TUI starts a missing daemon only on loopback. If your old configuration set `daemon.enabled` to `false` and you have a saved queue or backup, run `av1converter --start` once when you're ready to resume. The daemon removes the obsolete key on startup. See [Starting and stopping](daemon.md#starting-and-stopping) for network listeners.

**Settings screen.** The TUI hides rows that do not apply (per-tier values outside `custom`, VMAF options while VMAF is off, the presets and quality values of encoders other than the selected one, picture options that depend on one that is off). Hidden values are kept and saved. `*` marks a setting that differs from the saved one (changes in hidden rows are not marked), and the text below the list describes the highlighted setting. Remote clients see the `[daemon]` and `[disc]` blocks read-only (see [Host-level settings](daemon.md#host-level-settings)). Each time you open Settings, the TUI fetches the daemon's current settings without overwriting unsaved edits.

**AV2 (Experimental).** Set `encoder = "SvtAv2"` at the top level. The default suffix becomes `_av2`. The app preserves `output.container`, AV1 quality preferences and deletion settings for other encoders. AV2 uses fixed CRF 120 and preset 5 and keeps the original. `vmaf_enabled` and `vmaf_threshold` apply; `crf_mode` and `delete_source_on_success` do not. See [requirements](installation.md#av2-experimental).

**Dependencies.** The Dependencies view the Settings screen opens with `d` lists every prerequisite (FFmpeg/FFprobe, the HEVC, H.264 and VC-1 decoders, the SVT-AV1 encoder, VMAF, Opus, libplacebo, MakeMKV, and experimental H.266 in MKV and MP4 as checked by the daemon) with its installed status and the install command for the current platform. The command is copyable (`y`); nothing is installed for you. Prerequisite checks look on `PATH` only — a `makemkvcon_path` outside `PATH` is still found at rip time but shows as missing here.

**When changes apply.** Saving in the TUI updates the running daemon. The daemon reads direct edits to `config.toml` on its next start. Bind-address and port changes take effect after a daemon restart. If you change the encoder to one your FFmpeg build does not include, the save succeeds and Settings warns that encodes will fail. Encoder, quality and output changes update waiting jobs; track defaults apply only to files added after the change.

## Debugging

For encoding, verification and source deletion, check the [daemon log](daemon.md#logs-and-queue-file). For connection problems, check the TUI log. Both default to `info`. Set `AV1_DEBUG` to any nonempty value other than `0` to enable debug logging:

```bash
AV1_DEBUG=1 av1converter
```

The TUI log rolls daily and keeps the last 7 files:

- **macOS/Linux:** `$XDG_DATA_HOME/av1converter/av1converter.log.<date>` (default `~/.local/share/av1converter/`)
- **Windows:** `%LOCALAPPDATA%\av1converter\av1converter.log.<date>`, unless `XDG_DATA_HOME` or `HOME` is set, in which case the macOS/Linux path applies

If the command above starts a new daemon, it inherits `AV1_DEBUG`. If the daemon is already running, only the new TUI gets debug logging. To debug a stopped daemon without opening the TUI, run `AV1_DEBUG=1 av1converter --start-foreground`.
