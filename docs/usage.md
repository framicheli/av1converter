# Usage

- [Command line](#command-line)
- [Terminal colors](#terminal-colors)
- [Icons, borders and motion](#icons-borders-and-motion)
- [Workflow](#workflow)
- [Queue dashboard](#queue-dashboard)
- [Modes](#modes)
- [Dolby Vision handling](#dolby-vision-handling)
- [HDR10+ sources](#hdr10-sources)
- [Audio transcoding](#audio-transcoding)
- [Source deletion](#source-deletion)
- [Keyboard controls](#keyboard-controls)
- [Encoding presets](#encoding-presets)
- [Encoder detection](#encoder-detection)

## Command line

With no arguments `av1converter` starts or joins the persistent daemon and opens the TUI. All clients share the same queue. Quitting closes only your TUI. Cancelling an encode stops the current job and marks all jobs ready to encode as cancelled, even those added from another terminal. The options control the daemon and maintenance tasks:

```
Usage: av1converter [OPTION]

  (no option)          start the interactive TUI
  --start              start the daemon in the background without opening the TUI
  --start-foreground   start the daemon in the foreground, logging to stdout
  --restart            stop the daemon gracefully, then start it again
  --stop               stop the background daemon
  --status             show whether the daemon is running
  --install-service    start the daemon at login (Linux/macOS)
  --uninstall-service  stop starting the daemon at login
  --scan-discs         list optical drives and the titles on the loaded disc
  --purge              delete configuration and daemon state after confirmation
  --help               show this help
  --version            show the version

Legacy aliases: --daemon is --start; --daemon-foreground is --start-foreground
```

`-h` and `-V` are short for `--help` and `--version`. An unknown option, or any extra argument, prints the usage and exits with status 2; a near-miss such as `--stpo` also gets a suggestion.

`--scan-discs` is a diagnostic: it prints what MakeMKV reported, so a disc that lists oddly can be seen rather than guessed at.

## Terminal colors

Open **Configuration** from the main menu and select **Theme** in the **Appearance** group. Press `←` / `→` or `h` / `l` to cycle through Tokyo Night (default), Catppuccin Mocha, Catppuccin Latte, Dracula, Nord, Gruvbox, Monochrome and Terminal Default. The whole screen changes immediately. Terminals at least 30 rows high also show sample statuses and a progress bar; this is not a running job.

Press `s` to save, or `Esc` and confirm discard to restore your previous appearance and discard other unsaved changes. Declining discard keeps the preview. Changing only the appearance writes [your local appearance file](configuration.md#local-appearance), not daemon settings.

Monochrome uses text and emphasis without color accents. Terminal Default uses the terminal’s own foreground and background with ANSI accents. For the other six themes, each TUI uses RGB when `COLORTERM` is `truecolor` or `24bit`, or `TERM` ends in `-direct`. Otherwise a `TERM` containing `256color` selects the indexed palette. Other terminals, including `TERM=dumb`, keep their own foreground and background with basic ANSI accents. SSH alone does not determine color support.

If the colors look different over SSH or in a terminal multiplexer, check `TERM` and `COLORTERM` in the session running `av1converter`. After correcting the terminal settings, reopen the TUI. The daemon does not need to restart.

### Icons, borders and motion

These settings are in the same **Appearance** group. They preview, save and discard with the theme.

- **Icons** — Unicode (default) works with most terminal fonts. ASCII is for fonts or consoles that show boxes or question marks; it also draws borders, bars, arrows and shortened names with plain characters, including those characters inside displayed filenames. Files are never renamed, and accented or Chinese text is unchanged. Nerd Font needs a [patched font](https://www.nerdfonts.com/) selected in your terminal; AV1Converter does not detect or install one. If its icons look wrong, press `←` to go back.
- **Borders** — Rounded (default) or Plain. ASCII icons use `+`, `-` and `|` for both.
- **Animate activity** — A small spinner marks work that has no percentage, such as analysis, verification and disc scanning. It stops while the daemon is unreachable. Turn it off for a still screen, for example over a slow SSH connection. Progress bars never move by themselves.

## Workflow

1. **Home menu** — Open a single file, a folder, or a folder recursively; rip a DVD or Blu-ray; or go to Configuration. Encodes and analysis use the saved configuration; edits on the Configuration screen take effect once saved.
2. **Selection** — Navigate with arrow keys, or press `/` to search the open folder. Hidden files and folders are listed only after you press `.`. For a file, `Enter` picks it; to add several, mark them with `Space`, then `Enter` on any file continues with only the marked ones. For a folder, `Enter` opens it and `Space` selects the highlighted subfolder, or the open folder when the cursor is on `..` or a file. For a disc, pick the drive (skipped when there is only one), or open a disc folder or `.iso` image, then toggle titles with `Space`; extraction feeds the same steps below.
3. **File review** — Confirm the list of files found (multiple files or a folder only; a single file skips this step). `x` takes the highlighted file off the list.
4. **Analysis** — Each file is probed for its streams, resolution and HDR format.
5. **Track configuration** — Select audio and subtitle tracks to include (see [Subtitle files](#subtitle-files)), and switch the per-file mode (encode or demux/remux) with `r`. Encoding starts as soon as the first file is confirmed. Configure the others while it runs, or apply your choices to all waiting files with `A`. It asks first and says how many of those files have other tracks, since tracks are matched by position. `Esc` returns to the queue and leaves unconfirmed jobs waiting. Choices you have not confirmed are kept in this terminal while you visit other files or screens, until the TUI or the daemon restarts; a file already confirmed encodes with its confirmed choices.
6. **Encoding and VMAF verification** — Watch progress in the queue or press `a` to add more files, folders or a disc. Cancel the disc rip with `D`, the analysis with `A` or the encode with `E`. `S` stops only the file being encoded and continues with the next one. Each asks for confirmation. `r` runs a failed or cancelled file again and `R` runs all of them. A file that has not changed keeps its track choices; any other is analysed again. A file cannot be retried if its source is missing or was deleted, if it is already waiting in the queue again, or if it is a disc title that was not completely ripped and analysed. `Esc` goes back to Home and cancels nothing. Cancelling analysis leaves files already analysed in the queue. The daemon can [delete the source](#source-deletion) only if both the mean and minimum sampled-frame VMAF scores pass.
7. **Finish** — Review conversions, skipped files and space saved. Select a file to see its errors, scores, output path and whether its source was deleted or kept. Press `y` to copy the output path, or `r` or `R` to retry as in the queue. Press `Esc` to return to the queue. Press `Enter` and confirm to return home and clear finished jobs from the shared queue. If any of those jobs still have staged rips, the TUI asks separately before deleting those files.

When analysis or encoding finishes, the TUI can switch automatically between Queue, Track configuration and Finish. Other screens stay open.

### Queue dashboard

Home shows connection status, a queue summary and the encoder and VMAF settings. Press `Esc` to return to the queue when jobs are listed or work is active. The queue shows encoding, disc extraction and analysis separately when they overlap. A disconnected client keeps its last snapshot, not live progress.

- **Session** shows the completed count and total for the encode session. During encoding, its percentage and estimated time remaining refer to the session, not the highlighted file. `--:--` means a time estimate is not available.
- **Files** lists each job’s stage. Long filenames are shortened in the middle to keep extensions and episode numbers visible. Move with `↑` / `↓` or `k` / `j` without changing the running job.
- **Selected file** shows the highlighted file’s progress, available media information or result. Use `PgUp` / `PgDn` for long errors. The pane sits beside the list at 108 columns or more and below it on narrower terminals.

The footer shows the available actions, and `?` lists every key of the current screen. Track configuration keeps its less common keys, such as `r` and `d`, in that list only. Other screens use the same layout: connection status and messages at the top, keys that apply to the current row at the bottom. While the daemon is unreachable, only navigation, searching the open folder, `?`, `Esc` and `q` are offered. Disc titles and Finish also place details beside the list at 108 columns or more. Track configuration places audio and subtitles side by side at 120 columns or more.

On the queue, `Enter` confirms pending tracks or opens the summary once all jobs have finished and work has stopped.

### Subtitle files

Subtitle files next to the source are listed as extra subtitle tracks, titled with their file name:

- Files named `<name>.<ext>`, `<name>.<lang>.<ext>` or `<name>.<lang>.forced.<ext>`.
- When the source is the only video in its folder, every subtitle file there, such as `English.srt`, `ara.srt` or `Brazilian.por.srt`, with the language taken from the last code or English language name in the file name. `.txt` files are left out of this case.

`<ext>` is `srt`, `ass`, `ssa`, `vtt`, `sup`, `idx` (with its `.sub`), `sub` (MicroDVD), `smi`, `sami` or `txt`. A file with no subtitle stream in it is ignored, and subtitle files are never deleted.

## Modes

Each file in the queue is processed in one of two modes, chosen per file on the track configuration screen and toggled with `r`. Files already encoded in AV1 default to demux/remux; everything else defaults to encode.

### Encode (video → AV1)

The video stream is re-encoded to AV1 using the detected hardware or software encoder, with parameters chosen from the resolution and HDR format (see [Encoding presets](#encoding-presets)). Selected subtitle tracks are copied when the output container supports their format, otherwise compatible text subtitles are converted; audio tracks are copied unless you convert them to Opus. Output is written to the configured container (`mkv`, `mp4` or `webm`) with the configured suffix (default `_av1`), and the result is verified with VMAF before the source can be deleted. MKV output keeps attachments such as embedded fonts; cover art is not carried into any container, so a source with cover art is kept. Subtitles the container cannot hold (bitmap subtitles in WebM, bitmap subtitles other than DVD in MP4) are left out, and WebM output converts any audio that is not already Opus or Vorbis to Opus.

### AV2 (Experimental)

Choose **AV2 (Experimental)** in Settings after checking the [FFmpeg requirements](installation.md#av2-experimental). The daemon never chooses AV2 automatically. Confirm each file in track configuration. Changing encoders requires confirming waiting files again.

- A file such as `Movie.mkv` becomes `Movie_av2.mp4` by default. Your custom suffix still applies. AV2 always uses MP4 and leaves your saved container preference intact.
- Select audio tracks to copy or convert to Opus as usual. Compatible subtitles and text sidecars follow the existing MP4 rules. Some audio formats cannot be copied to MP4. Fonts, cover art and unsupported subtitles are omitted.
- Only SDR file encodes are supported. Output is 8-bit 4:2:0 at fixed CRF 120 and preset 5. HDR, Dolby Vision, remuxes and disc titles are refused. SVT-AV2 v0.1 does not write the color description or HDR metadata into the video, so an HDR film could not be told apart from an SDR one. Encoding can be very slow.
- After encoding, the daemon inspects the streams and decodes the video and selected audio before publishing the file. This can take time after progress reaches 100%. There is no CRF search. **The original is always kept.**
- With VMAF on, the daemon then scores the output like any other SDR encode, if the same FFmpeg build includes `libvmaf`. Without it the job finishes as “Verification failed” and keeps the file. The AV2 decoder uses one thread, so scoring a long film takes a while. A low score never triggers a second encode and a passing score never deletes the original.

Playback may require the same experimental build. Test a short clip first. The tested 1080p and 4K samples were two-second synthetic clips at 24 fps. Other resolutions, rates and feature-length films remain unqualified. The MP4 patch refuses some common formats as soon as the first frame is written: in a test DVD video, 720p at 24 fps, 1080p at 50 or 60 fps and 4K at 60 fps failed, while 720p at 60 fps, 1080p up to 30 fps and 4K at 24 fps worked.

### Experimental H.266 / VVC

Choose **H.266 / VVC (experimental)** as the encoder in Settings to write H.266 instead of AV1. It is never selected automatically. AV1 remains the better choice for most libraries: H.266 is far slower, few players support it, and the files are only sometimes smaller.

In a small test (three 1080p SDR clips, VVenC preset 2 against SVT-AV1 preset 4 on an Apple M1 Max), H.266 took 10 to 20 times as long. At a similar average VMAF it was about 20% smaller on two clips, though on one of them its worst frame scored lower. At near-perfect quality one clip came out larger than AV1, and the third clip was inconclusive. Your results will differ.

On 150 frames of one 4K PQ film clip on the same Mac, H.266 at the default settings encoded about 1 frame per second, five times slower than AV1 at its 4K Dolby Vision preset. The file was 4% smaller, but its average VMAF was lower (96.5 against 97.7).

- **FFmpeg.** The daemon's FFmpeg needs `libvvenc` and the `vvc` decoder. At startup the daemon encodes and decodes a four-frame sample in MKV and in MP4. **Dependencies** (press `d` in Settings) shows the results. A container that failed cannot be selected. After installing another FFmpeg, run `av1converter --restart` to check again.
- **Quality.** `vvc.qp` is one fixed value for every resolution, 24 by default. Low, Medium and High, automatic CRF and film grain apply to AV1 only.
- **Files.** SDR and HDR, in MKV or MP4. Disc titles and remuxes are refused, and discs cannot be ripped while H.266 is selected. The output always uses limited range, so a full-range source is converted.
- **HDR.** FFmpeg cannot write Dolby Vision or HDR10+ metadata to H.266, so both are dropped. Track configuration says so before you confirm:

  | Source | H.266 output |
  | --- | --- |
  | HDR10 | HDR10, with its mastering display and light levels |
  | HDR10+ | HDR10 |
  | HLG | HLG |
  | Dolby Vision profile 8.1 | HDR10 |
  | Dolby Vision profile 8.4 | HLG |
  | Dolby Vision profile 5 | HDR10, tone-mapped on the GPU and not checked with VMAF. Needs `libplacebo` and Vulkan |
  | Other Dolby Vision, including profile 7 (UHD Blu-ray) and 8.2 | Refused: use AV1 |

- **Confirmation.** Each file is confirmed on its own. If you change between AV1 and H.266, files that have not started ask for their tracks again. A running encode is not affected.
- **Source.** It is always kept, whatever `delete_source_on_success` says. VMAF still checks the output when it is on and FFmpeg has `libvmaf`.

### Demux/remux (copy video)

A fast, lossless repackaging mode that copies the video, audio, and subtitle streams without recompression. Use it to drop unwanted audio/subtitle tracks or clean up files that are already AV1. The output keeps the source file's container extension and uses the `_remux` suffix. VMAF verification is skipped.

Audio is the one exception: tracks you convert to Opus are re-encoded even here, so an already-AV1 file with an oversized lossless track can be shrunk without touching the video.

## Cropping and deinterlacing

DVDs are often interlaced or telecined, and many films carry black bars. The **Picture** section in Settings controls cropping and deinterlacing (`[video]` in `config.toml`). Every option is off by default.

- **Crop black bars** (`crop`) decodes a short stretch at eight points across the video with FFmpeg's `cropdetect` and crops to the area that any of them showed as picture. A dark scene therefore never loses picture another sample saw. No crop is applied when fewer than half the samples show a picture, or when the crop would keep less than a quarter of the width or height.
- **Deinterlace** (`deinterlace`) samples the same points with `idet`. When at least a fifth of the frames are interlaced, the video is deinterlaced with `bwdif`, one output frame per source frame, in the field order found. A stream ffprobe reports as progressive is never deinterlaced.
- **Inverse telecine** (`inverse_telecine`, needs `deinterlace`) treats video with the repeated fields of 3:2 pulldown as telecined film. Instead of deinterlacing it, `fieldmatch` and `decimate` restore the original 23.976 fps frames.
- **Crop/deinterlace disc rips only** (`disc_rips_only`) applies all of the above only to titles ripped from a disc.

Detection runs when each encode starts. Its result, such as "cropped to 720×432, deinterlaced" or "inverse telecined", is shown on the job's queue row and on the Finish screen. Remuxes, encodes that keep Dolby Vision, and tone-mapped profile 5 encodes are never cropped or deinterlaced. If detection fails, the file is encoded unchanged and the log says why.

VMAF scores the output against the source cropped and deinterlaced in exactly the same way. Frames are paired by nearest timestamp. After inverse telecine they are paired by position instead, since the dropped frames change the timestamps. A passing score shows that the encode matches the processed picture. It cannot show that the crop or deinterlace itself was right, so such a source is kept unless `delete_processed_source` is on (see [Source deletion](#source-deletion)).

## Dolby Vision handling

When a Dolby Vision source is queued for encoding with SVT-AV1, a dialog asks how to convert it (reopen it anytime with `d`). Hardware encoders (NVENC, QSV, AMF) cannot write the RPU, so with them the output is HDR10 without asking.

1. **AV1 with Dolby Vision (profile 10)** — the DV dynamic metadata (RPU) is carried into the AV1 stream. For cross-compatible profiles (7/8) the HDR10 base layer is preserved, so players without DV support still get correct HDR10 playback.
2. **AV1 with true HDR10** — the DV layer is dropped and the HDR10 static metadata (mastering display, MaxCLL/MaxFALL) from the source is written into the AV1 stream when encoding with SVT-AV1. Hardware encoders still convert to PQ HDR10 color tags, but do not currently re-attach mastering/CLL SEI.

**Profile 5** sources (IPT-PQ-c2, no HDR10-compatible base layer) are special: converting to HDR10 tone-maps the video on the GPU via `libplacebo` (requires Vulkan), while keeping DV produces output that only plays correctly on DV-capable players. HDR10 conversion is the recommended default for profile 5; keeping DV is recommended for profiles 7/8. VMAF verification is skipped for tone-mapped profile 5 output, since the pixels are intentionally changed. Sources that carry Dolby Vision side data without a readable `dv_profile` are rejected at analysis so a missing profile cannot skip tonemap and produce wrong colors.

## HDR10+ sources

HDR10+ dynamic metadata (SMPTE ST 2094-40) is not carried into the AV1 output: FFmpeg's AV1 encoders do not pass it through. Everything else about the HDR carries forward as usual: an HDR10+ source becomes HDR10, with its static mastering display and MaxCLL/MaxFALL metadata (on SVT-AV1) and PQ color tags. A Dolby Vision source that also carries HDR10+ follows its [Dolby Vision choice](#dolby-vision-handling): **Keep Dolby Vision** still writes AV1 with Dolby Vision, and only the HDR10+ layer is lost.

AV1Converter reads the first frame of every HDR10 and Dolby Vision source to find HDR10+; a source whose first frame cannot be read fails analysis. Such a file is labelled **HDR10+** (or **Dolby Vision + HDR10+**) on its queue row and in Track configuration, which warns that the dynamic metadata will be dropped. A remux copies the video untouched and keeps HDR10+.

The source of an HDR10+ encode is kept even after a passing VMAF score, unless `delete_hdr10plus_source` is on (see [Source deletion](#source-deletion)).

## Audio transcoding

Audio tracks are copied untouched by default. Any track can instead be converted to Opus, per track: a file can keep its lossless track and shrink the commentary, or the other way round.

The channel count and order are preserved (uncommon layouts use independent Opus mapping instead of being silently downmixed), and the bitrate follows the channel count, at 64 kbps per channel by default:

| Source track | Opus output |
|--------------|-------------|
| Mono | 64 kbps |
| Stereo | 128 kbps |
| 5.1 | 384 kbps |
| 7.1 | 512 kbps |

Set the allowance per channel with `opus_bitrate_per_channel` (16–256 kbps) to shift the whole table at once. Tracks that are already Opus are left alone rather than re-encoded, unless you turn `skip_already_opus` off.

Press `o` on a track in the track configuration screen (`O` applies it to every selected track); the row shows the resulting bitrate, e.g. `[~] 0: eng (DTS 5.1) → OPUS 384k`. To reopen Track configuration, highlight a waiting job in the queue and press `t`. `audio.default_mode` sets the initial audio choice for new files. The daemon waits for track confirmation before encoding them.

**Object-based audio does not survive.** Converting a TrueHD Atmos or DTS:X track to Opus keeps the channel bed and discards the object metadata. Copy those tracks if you want them intact.

## Source deletion

With `delete_source_on_success` on, the source is deleted only when the job encoded to AV1, was not cancelled, and both the mean and the minimum sampled-frame VMAF score meet `vmaf_threshold`.

VMAF compares video only, so the source is also kept whenever something besides the video changes. That covers jobs that:

- transcode audio, including WebM output converting audio that is not Opus or Vorbis;
- lose Dolby Vision that was set to be kept (hardware encoders cannot write it and convert to HDR10);
- convert or leave out a selected subtitle (bitmap subtitles in MP4/WebM, ASS styling turned into `mov_text` or WebVTT);
- drop cover art or attachments (every container except MKV drops attachments; cover art is dropped everywhere);
- drop streams that cannot be selected (a second video stream, data streams such as timecode or GPS tracks, a Dolby Vision profile 7 enhancement layer);
- reduce the source's chroma or bit depth (everything is encoded as 4:2:0 10-bit, so 4:2:2, 4:4:4, RGB, alpha and 12-bit sources lose detail VMAF does not measure);
- crop or deinterlace the picture, unless `delete_processed_source` is on (see [Cropping and deinterlacing](#cropping-and-deinterlacing));
- drop HDR10+ dynamic metadata, unless `delete_hdr10plus_source` is on (see [HDR10+ sources](#hdr10-sources)).

A kept source says why: in the queue and Finish screens, and in the log.

**Every deletion decision is written down.** With `delete_source_on_success` on, each VMAF-verified job appends one JSON line to `$XDG_DATA_HOME/av1converter/deletions.jsonl` (default `~/.local/share/av1converter/deletions.jsonl`), holding the time (seconds since the Unix epoch), the source and output paths and sizes, the mean and minimum VMAF scores, the threshold, whether the source was `deleted` or `kept`, and the reason it was kept. The line is written and flushed before the source is removed: when the ledger cannot be written, the source is kept.

## Keyboard controls

| Key | Where | Action |
|-----|-------|--------|
| `↑` / `k`, `↓` / `j` | Everywhere | Navigate |
| `Enter` | Everywhere | Select / Confirm; on the queue, configure the highlighted waiting job or the first job waiting for tracks. `Enter Continue` opens the summary only when the queue is nonempty, all jobs have finished and no work is active |
| `a` | Disc titles | Select every title, or clear them |
| `Space` | Selection, disc titles, track config | Select the highlighted or open folder, toggle a disc title, toggle the highlighted track |
| `?` | Everywhere, except while typing | List every key the current screen accepts. `?`, `Esc`, `q` or `Enter` closes the list |
| `Esc` | Everywhere | Go back; on the queue, open Home without cancelling anything |
| `Home` / `End` | File browser, file review, disc drives and titles, queue, finish, Configuration, Dependencies | First / last row |
| `PgUp` / `PgDn` | File browser, file review | Move 10 rows |
| `/` | File browser | Search the open folder by name. `↑` / `↓` go to the previous / next match, `Enter` ends the search on the current row and `Esc` returns to where it started |
| `.` | File browser | Show or hide hidden files and folders until you close the TUI |
| `x` / `Delete` | File review | Take the highlighted file off the list |
| `PgUp` / `PgDn` | Queue, finish, disc titles | Scroll the detail pane |
| `K` | Queue | Move the highlighted waiting job up |
| `a` | Queue | Add files, folders or a disc (opens Home; `Esc` returns to the queue while jobs are listed or work is active, even before the first disc title arrives) |
| `t` | Queue | Edit tracks for the highlighted job if it is awaiting confirmation or ready to encode |
| `x` / `Delete` | Queue | Remove the highlighted waiting, finished or cancelled job, also while another file is encoding (a ripped title asks first) |
| `C` | Queue | Clear finished jobs while nothing runs |
| `D` / `A` / `E` | Queue | Cancel the disc rip / the analysis / the encode (asks first) |
| `S` | Queue | Skip the file being encoded and continue with the next one (asks first) |
| `r` / `R` | Queue, finish | Retry the highlighted failed or cancelled file / all of them |
| `y` | Finish | Copy the output path, or show it when no clipboard tool is available |
| `Tab` / `Shift+Tab` | Track config | Cycle focus forward / backward: audio → subtitles → Continue |
| `←` / `h`, `→` / `l` | Track config | Previous / next file |
| `r` | Track config | Switch mode: encode ↔ demux/remux |
| `d` | Track config | Change Dolby Vision handling (DV sources) |
| `a` / `s` | Track config | Toggle all audio / subtitle tracks |
| `o` | Track config, audio focused | Toggle Opus for the highlighted audio track |
| `O` | Track config | Convert all selected audio tracks to Opus; press again to undo |
| `A` | Track config | Apply these choices to every file still waiting, matching tracks by order (asks first) |
| `←` / `h`, `→` / `l` | Configuration | Adjust the value or preview the previous / next theme, icon set or border |
| `Enter` | Configuration | Edit a text field or type a number (`Enter` commits, `Esc` aborts). The VMAF threshold takes decimals |
| `Tab` / `Shift+Tab` | Configuration | Go to the next / previous section |
| `b` | Configuration | Pick the output, browse-root or staging folder in the file explorer; the path opens for editing, and `Enter` commits it |
| `s` | Configuration | Save configuration |
| `1` / `2` | Dolby Vision dialog | Pick an option; `↑`/`↓` or `Tab` then `Enter` also work. `Esc` keeps the current choice, or applies the recommended one when there is none yet |
| `y` / `n` | Confirmation dialogs | Answer yes / no |
| `←` / `h`, `→` / `l`, `Enter` | Confirmation dialogs | Highlight Yes or No, then answer with the highlighted one (No unless changed) |
| `q`, `Ctrl+C` | Everywhere | Close this client. It asks first only if you would lose unsaved settings, files in review or track choices you have not confirmed. Changes you have just confirmed are sent before it closes; if that takes a while, `Ctrl+C` stops waiting. Active work continues, and a message after closing says so. `q` is ordinary text while you edit a setting or search. |

## Encoding presets

Presets are selected automatically based on resolution and HDR format. Classification uses the short and long sides (so portrait 1080×1920 matches landscape 1920×1080):

- **SD** — below HD (e.g. 854×480)
- **HD** — long ≥ 1280 or short ≥ 720, and not yet Full HD (e.g. 1280×720, 1280×800, 1366×768)
- **Full HD** — long ≥ 1920 or short ≥ 1080, up to (but not including) UHD; **1440p / QHD uses the 1080p preset matrix**
- **UHD** — long ≥ 3000 or short ≥ 1800
- **Above 4K** — long ≥ 4097 or short ≥ 2161 (uses the 4K presets)

| Resolution | HDR | Preset | VMAF Model |
|------------|-----|--------|------------|
| SD (e.g. 480p/576p) | Any | **SD** | vmaf_v0.6.1 (HDR: vmaf_v0.6.1neg) |
| HD (720p, laptop 16:10, …) | Any | **HD** | vmaf_v0.6.1 (HDR: vmaf_v0.6.1neg) |
| 1080p / 1440p | No | **1080p SDR** | vmaf_v0.6.1 |
| 1080p / 1440p | Yes (HDR10/HLG) | **1080p HDR** | vmaf_v0.6.1neg |
| 1080p / 1440p | Dolby Vision | **1080p DV** | vmaf_v0.6.1neg |
| 4K | No | **4K SDR** | vmaf_4k_v0.6.1 |
| 4K | Yes (HDR10/HLG) | **4K HDR** | vmaf_4k_v0.6.1neg |
| 4K | Dolby Vision | **4K DV** | vmaf_4k_v0.6.1neg |

The 4K VMAF models are used when the longer side is at least 3840 pixels (portrait 2160×3840 included); narrower 4K-tier sources use the 1080p models. Dolby Vision counts as HDR for model selection. VMAF scores every 10th frame (`n_subsample=10`).

### Automatic CRF

**CRF selection** in the settings (`crf_mode` in the configuration file) chooses how each encode's CRF is picked. **Fixed**, the default, uses the presets table above. **Automatic** searches for it before the encode:

1. Short samples of the source are taken: the whole file when it is 30 seconds or shorter, otherwise one 10-second sample per ten minutes of running time, between two and five, spread evenly.
2. The samples are encoded at a candidate value and scored with VMAF against the same stretch of the source, cropped and deinterlaced like the encode. A value passes when the samples' mean score is at least one point above `vmaf_threshold` and their worst frame meets it.
3. The search starts at the presets-table value and bisects up to 12 values either side of it, keeping the highest value that passes, which gives the smallest file that still meets the threshold. It takes about five rounds of sample encodes.
4. The whole file is encoded at that value and verified as usual. If the full output still misses the threshold, it is removed and encoded once more, 4 lower, and that result is verified and used. When no value in the range passed on the samples, the file is encoded once at the lowest value tried and not redone.

The queue shows **Finding CRF...** with its progress during the search, and the CRF each encode uses appears on the queue row and on the Finish screen. A search that cannot run (for example when the source duration is unknown) falls back to the presets-table value. Automatic mode needs VMAF; with VMAF off, and for remuxes and tone-mapped Dolby Vision profile 5 encodes, the presets table is used.

## Encoder detection

On first run (when no `config.toml` exists yet) the tool encodes one test frame with each hardware AV1 encoder, in this order, and picks the first that succeeds. A test encode that takes longer than 10 seconds counts as a failure. Change the encoder in Settings afterwards. [H.266](#experimental-h266--vvc) is never picked automatically:

1. **NVIDIA NVENC** (`av1_nvenc`), e.g. RTX 40/50 series
2. **Intel Quick Sync** (`av1_qsv`), e.g. Arc GPUs
3. **AMD AMF** (`av1_amf`), e.g. RX 7000 series
4. **SVT-AV1** (`libsvtav1`), the software fallback when no hardware encoder works (always on macOS)
