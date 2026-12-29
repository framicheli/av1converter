<div align="center">

<img src="docs/logo.png" alt="AV1Converter logo" width="96">

# AV1Converter

**Batch convert your video library to AV1, and delete the original only when the result is proven good.**

[![CI](https://github.com/framicheli/av1converter/actions/workflows/rust.yml/badge.svg)](https://github.com/framicheli/av1converter/actions/workflows/rust.yml)
[![Crates.io](https://img.shields.io/crates/v/av1converter.svg)](https://crates.io/crates/av1converter)
[![Release](https://img.shields.io/github/v/release/framicheli/av1converter)](https://github.com/framicheli/av1converter/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Platforms](https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-lightgrey)

[Quick start](#quick-start) •
[Installation](#installation) •
[Usage](docs/usage.md) •
[Daemon](docs/daemon.md) •
[Disc ripping](docs/disc-ripping.md) •
[Configuration](docs/configuration.md) •
[Changelog](CHANGELOG.md)

<img src="docs/tui.gif" alt="Terminal UI demo: four videos are selected, encoded to AV1 and checked with VMAF, then the space saved is shown" width="820">

</div>

---

AV1Converter is a single Rust binary that uses FFmpeg to convert whole folders to AV1. Manage the queue from a **terminal UI** while a **background daemon** runs the conversions. On first run, it picks the first working hardware encoder (NVENC, QSV or AMF, in that order) or falls back to SVT-AV1.

AV1Converter chooses quality settings from each file's resolution and HDR format. VMAF verification is on by default. It skips remuxes and tone-mapped Dolby Vision profile 5 output.

## Highlights

|                           |                                                                                                                                                 |
| ------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| ⚡ **Hardware first**     | Detects NVIDIA NVENC, Intel QSV and AMD AMF, falls back to SVT-AV1 ([details](docs/usage.md#encoder-detection))                                 |
| 🎯 **VMAF-verified**      | The source is deleted only when the output passes VMAF and nothing else was lost ([details](#when-is-the-source-deleted))                       |
| 🌈 **HDR & Dolby Vision** | Keeps Dolby Vision as AV1 profile 10 or converts to HDR10; profile 5 is tone-mapped on the GPU ([details](docs/usage.md#dolby-vision-handling)) |
| 🎚️ **Smart presets**      | Quality picked per resolution and HDR type, with Low, Medium, High or Custom presets ([details](docs/usage.md#encoding-presets))                |
| 🔎 **Automatic CRF**      | Optionally searches each file's CRF on short samples against the VMAF threshold ([details](docs/usage.md#automatic-crf))                        |
| 🔊 **Track control**      | Auto-selects audio and subtitles by preferred language, and picks up subtitle files next to the video                                           |
| 🎵 **Opus audio**         | Copy audio untouched, or convert any track to Opus at its own channel layout ([details](docs/usage.md#audio-transcoding))                       |
| 📦 **Remux mode**         | Repackage and strip tracks without re-encoding the video                                                                                        |
| 💿 **Disc ripping**       | Imports DVD and Blu-ray titles through MakeMKV, ripping the next title while the previous one encodes ([details](docs/disc-ripping.md))         |
| ✂️ **Crop & deinterlace** | Optional black-bar cropping, deinterlacing and inverse telecine, verified by VMAF ([details](docs/usage.md#cropping-and-deinterlacing))         |
| 🌐 **Headless daemon**    | A persistent queue and conversions that keep running when the terminal closes ([details](docs/daemon.md))                                   |
| 🧪 **AV2 (Experimental)** | Encode SDR video with selected audio and subtitles in MP4. Requires a [patched FFmpeg pair](docs/installation.md#av2-experimental). [Playback and format limits](docs/usage.md#av2-experimental) apply. The original is always kept. |
| 🧪 **Experimental H.266** | Optional SDR and HDR encoding to H.266 / VVC: much slower than AV1, and never deletes the source ([details](docs/usage.md#experimental-h266--vvc)) |
| 🗂️ **Batch anything**     | A single file, a folder, or a whole directory tree recursively                                                                                  |
| 🌍 **Ten languages**      | English, Italian, Spanish, French, German, Chinese, Japanese, Russian, Brazilian Portuguese and [Arabic](docs/configuration.md#interface-language) |

## Quick start

```bash
cargo install av1converter     # or brew, nix, .deb/.rpm: see Installation
av1converter                   # open the terminal UI
```

Opening the terminal UI (TUI) starts or joins the daemon. All terminals share its queue. Analysis, disc rips and conversions continue after you close the last terminal. The TUI asks before quitting only if you would lose unsaved settings, files in review or unconfirmed track choices. On Linux and macOS, you can also [start the daemon at login](docs/daemon.md#starting-at-login). To manage it without opening the TUI:

```bash
av1converter --start           # start in the background on Linux, macOS or Windows
av1converter --stop            # stop gracefully and keep the queue
```

Run `av1converter --start` explicitly for network listeners or, once after upgrading, to resume saved work if the old configuration disabled the daemon. If the port is busy or the configured `browse_root` is unavailable, startup stops before restoring the queue. To [attach over SSH](docs/daemon.md#attaching-the-tui), run `av1converter` on the daemon host as the same user.

> [!IMPORTANT]
> You need `ffmpeg` and `ffprobe` **8.0 or newer** on your `PATH`. See [Prerequisites](#prerequisites) for which FFmpeg features each option needs.

## Prerequisites

`ffmpeg` and `ffprobe` **8.0 or newer** must be on your `PATH` (8.0 added Dolby Vision profile 10 in AV1; the tool is tested against 8.1). The version is not checked at startup. Ripping discs additionally needs [MakeMKV](docs/disc-ripping.md#makemkv).

The Settings screen shows you exactly what is installed: the **Dependencies** view (press `d`) lists every prerequisite below with ✓/✗ and the install command for your platform, copyable with `y`. It installs nothing itself.

Not every FFmpeg build includes every feature. What you need depends on what you use:

| FFmpeg capability                      | Needed for                                                                                                      | Required?                                   |
| -------------------------------------- | --------------------------------------------------------------------------------------------------------------- | ------------------------------------------- |
| Decoders for your sources              | Reading the video you convert: HEVC (H.265), H.264 and VC-1 cover most discs and downloads                      | Yes, for each format you convert            |
| `libsvtav1`                            | Software AV1 encoding; Dolby Vision passthrough (AV1 profile 10)                                                | Yes, unless you only use hardware encoders  |
| `libvmaf`                              | VMAF quality verification (and source auto-deletion, which depends on it)                                       | Optional                                    |
| `libopus`                              | Converting audio tracks to Opus                                                                                 | Optional — only if you transcode audio      |
| `libplacebo` + a working Vulkan driver | Dolby Vision **profile 5** → HDR10 tone-mapping                                                                 | Optional — only for DV profile 5 conversion |
| `av1_nvenc` / `av1_qsv` / `av1_amf`    | Hardware encoding (needs a matching GPU driver: NVIDIA driver, Intel media driver + libvpl, or AMD AMF runtime) | Optional                                    |
| `libsvtav2`, AV2 decoder and MP4 support | [AV2 (Experimental)](docs/usage.md#av2-experimental) | Optional. The daemon tests video and AAC together. |
| `libvvenc` and the `vvc` decoder | [Experimental H.266 encoding](docs/usage.md#experimental-h266--vvc) | Optional; many builds leave `libvvenc` out |

Check what your build supports:

```bash
ffmpeg -version                                  # 8.0+ required for DV passthrough
ffmpeg -codecs | grep -E " (hevc|h264|vc1) "     # Each line must start with D (can decode)
ffmpeg -h encoder=libsvtav1 | grep dolbyvision   # DV passthrough
ffmpeg -filters | grep libvmaf                   # VMAF verification
ffmpeg -encoders | grep libopus                  # Opus audio transcoding
ffmpeg -encoders | grep libvvenc                 # Experimental H.266 encoding
ffmpeg -filters | grep libplacebo                # DV profile 5 tone-mapping
vulkaninfo --summary                             # Vulkan driver (DV profile 5 only)
```

<details>
<summary><b>Platform notes</b> (Arch, Debian/Ubuntu, Fedora, macOS, Windows)</summary>

- **Arch Linux** — `pacman -S ffmpeg` includes all of the above. For DV profile 5 tone-mapping also install your GPU's Vulkan driver (`vulkan-radeon`, `vulkan-intel`, or `nvidia-utils`).
- **Debian/Ubuntu** — the distro `ffmpeg` includes `libsvtav1`, but is often older than 8.0 (no DV passthrough — selecting "keep Dolby Vision" will fail); `libvmaf` and `libplacebo` also vary by release. Verify with the commands above.
- **Fedora** — the preinstalled `ffmpeg-free` cannot decode HEVC or VC-1. Replace it with the full build from RPM Fusion's *free* repository (the *nonfree* one does not contain it), then restart the daemon if it is running (`av1converter --restart`):

  ```bash
  sudo dnf install https://mirrors.rpmfusion.org/free/fedora/rpmfusion-free-release-$(rpm -E %fedora).noarch.rpm
  sudo dnf install ffmpeg --allowerasing
  ```
- **macOS** — `brew install ffmpeg` includes `libsvtav1` and `libvmaf` but **not** `libplacebo`/Vulkan: everything works except DV profile 5 → HDR10 tone-mapping (keeping DV still works for profile 5). A build with `libplacebo` must also find the Vulkan library: if tone-mapping fails with a Vulkan error, start the daemon with `DYLD_FALLBACK_LIBRARY_PATH=/opt/homebrew/lib` set.
- **Windows** — the full builds from [gyan.dev](https://www.gyan.dev/ffmpeg/builds/) or [BtbN](https://github.com/BtbN/FFmpeg-Builds/releases) (GPL variant) include everything.

</details>

## Installation

| Method                         | Command                                                                                                                          |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------- |
| Cargo                          | `cargo install av1converter`                                                                                                     |
| Homebrew (macOS, x86_64 Linux) | `brew tap framicheli/tap && brew install av1converter`                                                                           |
| Nix                            | `nix profile install github:framicheli/av1converter`                                                                             |
| Debian / Ubuntu                | `sudo apt install ./av1converter_VERSION_amd64.deb` from the [release page](https://github.com/framicheli/av1converter/releases) |
| Fedora                         | `sudo dnf install ./av1converter-VERSION-1.x86_64.rpm` (needs RPM Fusion)                                                        |
| Binary or source               | Download from the [release page](https://github.com/framicheli/av1converter/releases), or `cargo build --release`                |

See [docs/installation.md](docs/installation.md) for details and for uninstalling (`av1converter --purge` removes configuration and daemon state). Building from source requires Rust 1.100 or later.

## Usage

Open **Configuration → Appearance → Theme** to try [eight terminal themes](docs/usage.md#terminal-colors). Use `←` / `→` to preview and `s` to save. The default is Tokyo Night. The same section sets [icons, borders and motion](docs/usage.md#icons-borders-and-motion). Your choice is saved locally, not shared through the daemon.

Run `av1converter` to open the TUI: pick a file, a folder or a disc, confirm the tracks for each file, and watch the queue encode and verify. Run `av1converter --help` for the daemon and maintenance options.

Home shows the daemon connection and a live work summary. The [queue dashboard](docs/usage.md#queue-dashboard) keeps active work in view while you inspect a different file with `↑` / `↓`. Every other screen follows the same layout, with the keys you can use listed at the bottom.

Press `?` on any screen to list its keys. From Home, `Esc` returns to the queue while jobs are listed or work is active; from the queue, `Esc` goes back to Home without cancelling anything. In the queue, `Enter` opens a job waiting for track confirmation and `t` edits the highlighted job. `r` retries a failed or cancelled file and `S` skips the file being encoded. When all jobs have finished, `Enter Continue` opens the summary.

- [Usage guide](docs/usage.md) — workflow, encode and remux modes, Dolby Vision, audio, key bindings, presets
- [Daemon](docs/daemon.md) — background service, login autostart, attaching the TUI, security
- [Disc ripping](docs/disc-ripping.md) — MakeMKV setup, staging, known limitations
- [Configuration](docs/configuration.md) — `config.toml` reference, logs and debugging

## When is the source deleted?

Never by default. With `delete_source_on_success` on, a source is deleted only when:

- the file was encoded to AV1 (not remuxed, and not to experimental H.266) and the job was not cancelled,
- both the mean and the minimum sampled-frame VMAF score meet `vmaf_threshold`, and
- nothing besides the video changed: no audio transcoded, no subtitle, attachment, Dolby Vision layer or other stream lost or converted, no chroma or bit depth reduced, the picture not cropped or deinterlaced (unless `delete_processed_source` is on), and no HDR10+ dynamic metadata dropped (unless `delete_hdr10plus_source` is on).

If a check fails, the daemon keeps the source and the TUI shows why. The daemon writes and flushes the deletion record to `deletions.jsonl` before removing the source. If it cannot write the record, it keeps the source. The full list of rules is in [Source deletion](docs/usage.md#source-deletion).

---

<div align="center">

Released under the [MIT License](LICENSE) • Built with Rust on top of [FFmpeg](https://ffmpeg.org/), [SVT-AV1](https://gitlab.com/AOMediaCodec/SVT-AV1) and [VMAF](https://github.com/Netflix/vmaf)

</div>
