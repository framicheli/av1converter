# Changelog

## [4.0.0] - Unreleased

### Added

- **AV2 (Experimental)** writes SDR movies with selected audio and subtitles to MP4 using a [compatible FFmpeg build](docs/installation.md#av2-experimental). Playback support is limited. VMAF can score the result if that build includes `libvmaf`. The original is always kept.
- Choose Japanese, Russian, Brazilian Portuguese or Arabic for the interface and daemon messages. Arabic needs a terminal that supports Arabic letter shaping and bidirectional text.
- The daemon starts in the background on Windows too: `--start` detaches a console-free child that outlives the launching terminal, and `--stop` and `--restart` shut it down gracefully through a per-run stop event recorded in the PID file. A daemon started by an older release has no stop event and is reported as unstoppable instead of being force-killed.
- The terminal UI reports, once per daemon run, where the saved queue was kept when the daemon could not read it.
- Choose from eight themes under **Configuration → Appearance → Theme**. Preview with the arrow keys and save the choice to your own `appearance.toml` without changing daemon settings.
- Choose Unicode, ASCII or Nerd Font icons and rounded or plain borders, and turn the activity spinner on or off, under **Configuration → Appearance**. These are saved with the theme for your user only.
- A file that your FFmpeg cannot decode now stops at analysis with the reason and, where available, the install command, instead of failing when the encode starts. **Dependencies** lists the HEVC, H.264 and VC-1 decoders, and on Fedora its command replaces `ffmpeg-free` with the full build. AV1 files copied without re-encoding are unaffected.
- Track configuration warns when a file has audio tracks but none is selected.
- Encode SDR, HDR10 and HLG files to H.266 / VVC with the experimental VVenC encoder, if the daemon's FFmpeg includes it. Dolby Vision profiles 5, 8.1 and 8.4 are converted to HDR10 or HLG; other profiles are refused. It is much slower than AV1 and only sometimes smaller, is never selected automatically and never deletes the source. Set its quality and speed under `[vvc]` or in Settings. See [Experimental H.266 / VVC](docs/usage.md#experimental-h266--vvc).
- Press `?` on any screen to list every key it accepts. Track configuration now shows its less common keys only there, so its footer stays short.
- Press `/` in the file browser to search the open folder by name. `↑` and `↓` move between matches.
- Press `x` or `Delete` in file review to take a file off the list before adding the rest.
- Press `r` in the queue or results to retry a failed or cancelled file, or `R` to retry all of them. Files that have not changed keep their track choices.
- Press `S` in the queue to skip the file being encoded without cancelling the others.
- Results show the full path of each output. Press `y` to copy it.
- Press `Enter` on a number in Settings to type it. The VMAF threshold takes decimals, such as `93.25`; the other numbers must be whole.
- Settings describes the highlighted setting below the list.
- `Tab` and `Shift+Tab` in Settings go to the next or previous section.
- `Home` and `End` jump to the first or last row of file, disc, queue, result, Settings and Dependencies lists. `PgUp` and `PgDn` move 10 rows in the file browser and file review.

### Changed

- Home and Queue now show connection status and concurrent work. The queue keeps active jobs visible above the list while you inspect another file, with details alongside the list on wide terminals or below it on smaller screens.
- File and disc selection, Track configuration, Settings, dialogs and Finish use the same layout as the dashboard. Warnings and long names stay readable on small terminals, and the footer lists only keys that work for the current row.
- Finish puts failures and what happened to the source before file sizes, and shows the highlighted file's details beside the list on wide terminals.
- The terminal UI defaults to Tokyo Night with rounded borders across screens and dialogs on truecolor and 256-color terminals. Basic terminals keep their own foreground and background colors.
- Saving a newly selected encoder that FFmpeg does not include now shows a warning.
- Quitting asks for confirmation only if you would lose unsaved settings, files in review or unconfirmed track choices. It waits for changes you have just confirmed to reach the daemon. If work is still running, a message after closing says that it continues.
- `A` in Track configuration asks before applying your choices to the other waiting files, and says how many of them have different tracks.
- Results with both converted and failed files are headed **Finished with errors** instead of **Errors**.
- Going up in the file browser highlights the folder you left. If the daemon refuses a folder, the current one stays open.
- The file browser no longer lists hidden files and folders. Press `.` to show or hide them.
- Settings shows only the preset and quality values of the selected encoder. The values of the others are kept.
- Settings lines up its values, marks unsaved changes with `*` and shows `‹ ›` around a value that `←` and `→` change.
- Settings warns that turning on **Behind a reverse proxy** makes the Daemon and Disc settings read-only in the terminal too, and says how to undo it.
- Settings says that **Run at Startup** applies immediately, without saving.
- All terminal sessions share the daemon’s queue. Leaving track configuration keeps the job waiting, and closing a terminal leaves staged rips intact.
- Building from source now requires Rust 1.100.
- `av1converter --start`, `--status` and `--install-service` print the bare listening address; no printed URL carries the access token any more.

### Fixed

- VMAF no longer compares frames with their neighbours when the source and output store timestamps differently, such as an MP4 source converted to MKV, or when automatic CRF scores a sample of a 23.976 fps film. Good encodes scored too low, which caused false quality warnings, kept sources whose encodes should have passed and made automatic CRF choose larger files than needed.
- Cycling **Quality Preset** in Settings no longer replaces your custom values. Returning to Custom restores them until you close the terminal UI.
- Track choices you have not confirmed are kept when you switch files, return to the queue or the daemon refuses them. Before, the next update from the daemon discarded them.
- In the file picker, `Enter` adds only the files marked with `Space`. It no longer adds the highlighted file as well.
- Returning to the queue keeps the highlighted file instead of jumping to the first one. After Track configuration, the file you were on is highlighted.
- Empty settings say what they mean, such as **Automatic** or **All tracks**, instead of showing a dash.
- Settings can no longer be changed while the daemon is unreachable.
- The file browser no longer offers `Enter Proceed` and `Space Toggle` on folders.
- When you add several files and the daemon refuses one, the others are still added and the message names the refused file.
- File review shows the total size only if it knows the size of every file.
- Moving up in Settings and Dependencies moves the cursor before the list scrolls.
- Finish no longer reports success for a job that is still running, and says that the source was kept when verification fails.
- Settings always shows the Picture and Rate factors headings, whichever encoder is selected.
- The Dolby Vision dialog no longer offers `Esc Use recommended` when `Esc` keeps an earlier choice.
- Forced subtitles are marked once, in the interface language, in Track configuration.
- Scrolling the details of a disc title or result stops at the last line.
- The queue shows `Enter Continue` only when the Finish summary is available.
- `Esc` on Home returns to an active disc rip even before the first title reaches the queue.
- Queue `Enter` skips already confirmed jobs when another job needs track confirmation. Use `t` to edit the highlighted job.
- Quitting from Dependencies or the settings folder browser now warns about unsaved settings, even during a conversion.
- The Nix package and development shell now pick a compiler from the pinned `nixpkgs` that meets the minimum Rust version, and stop with an explanation when it has none.
- `x` and `Delete` remove finished and cancelled jobs from the queue while another file is encoding.
- Selecting a folder with no videos no longer leaves the file explorer waiting for results.
- Concurrent launches now wait for one daemon to initialize. `--status` reports when it is still starting. A busy port, invalid configuration or unavailable `browse_root` no longer triggers queue recovery or staging cleanup.
- On Windows, a script or pipe that reads the output of `--start` or `--restart` no longer waits until the daemon exits.
- On Windows, `--stop` and `--restart` check that the stop event still belongs to the selected daemon before signalling it.
- The error for an output file that appears during an encode uses the interface language on filesystems without hard links too.

### Breaking changes

- `Esc` in the queue goes back to Home and no longer cancels work. Use `D` to cancel the disc rip, `A` for the analysis and `E` for the encode.
- Opening the TUI starts or joins a persistent daemon. Closing the last client no longer stops conversions. Use `av1converter --stop` to shut it down. Login autostart remains optional.
- Removed `daemon.enabled`. If it was false and a queue or backup exists, run `av1converter --start` once to resume. Network listeners require an explicit start or login service.
- Daemon startup now rejects invalid settings instead of silently substituting defaults. A configured `browse_root` must resolve to a directory at startup.
- The embedded web UI is gone. The routes `GET /`, `/style.css`, `/app.js`, `/favicon.png`, `/api/status`, `/api/queue`, `GET /api/job/tracks`, `/api/settings/deps` and `/api/strings` now answer a JSON 404, and `GET /api/settings/access` answers only `{"local": bool}`. Scripts that drove the dashboard must use the TUI or the retained snapshot and action routes.

## [3.3.0] - Unreleased

### Added

- A **Dependencies** view in the settings of both UIs (TUI: `d` on the Settings screen; web UI: top of the Settings tab). It lists every prerequisite — FFmpeg/FFprobe, the SVT-AV1 encoder, VMAF, Opus, libplacebo and MakeMKV — with its installed status and the install command for the current platform, copyable with `y` or a Copy button. It installs nothing itself; prerequisites outside `PATH` (a custom `makemkvcon_path`, for instance) can show as missing here while still working.

## [3.2.0] - Unreleased

### Added

- Optional cropping of black bars and deinterlacing, aimed at DVD rips, in a new Picture section of the TUI and web settings. Every option is off by default. **Crop black bars** samples the video at eight points and crops to the area any sample showed as picture. **Deinterlace** detects interlaced video and deinterlaces it with `bwdif`. **Inverse telecine** restores the original film frames of telecined NTSC DVDs instead of deinterlacing them. **Crop/deinterlace disc rips only** limits all of this to titles ripped from a disc. VMAF scores the output against the source cropped and deinterlaced the same way.
- A cropped or deinterlaced output keeps its source, even after a passing VMAF score, unless **Delete cropped/deinterlaced sources** is turned on. VMAF cannot show that the crop or deinterlace itself was right. Encodes that keep Dolby Vision are never cropped or deinterlaced.
- Both UIs show what was applied to each file, such as "cropped to 720×432, deinterlaced". It appears on the queue row from the start of the encode, and on the Finish screen.
- Automatic CRF selection, a new **CRF selection** setting in the Quality section of the TUI and web settings (`crf_mode` in the configuration file). **Fixed**, the default, keeps using the presets table. **Automatic** encodes short samples of each file at several CRF values, scores them with VMAF and encodes the file at the highest value that meets the VMAF threshold. If the full encode still misses it, the file is encoded once more at a lower CRF. The queue shows a **Finding CRF...** phase with its progress. Automatic mode needs VMAF to be on.
- The CRF each encode used is shown on the queue row and on the Finish screen in both UIs.
- HDR10+ sources are recognised. Both UIs label them **HDR10+** (or **Dolby Vision + HDR10+**), and Track configuration warns that the HDR10+ dynamic metadata is not carried into the AV1 output. A Dolby Vision source encoded with **Keep Dolby Vision** still keeps its Dolby Vision.
- An HDR10+ source keeps its source file, even after a passing VMAF score, unless the new **Delete HDR10+ sources** setting (`delete_hdr10plus_source`) is turned on. Before, such a source was deleted and its HDR10+ metadata was lost.

### Fixed

- The terminal UI exits when its terminal window closes, even when started with `nohup` or with hang-ups otherwise ignored; before, it kept running in the background and used a full CPU core. An attached TUI leaves the daemon's encode running; a standalone one stops its encode, as closing the window always did.
- Correction to the 3.0.0 notes: MKV output keeps attachments such as embedded fonts, but not cover art. Cover art is dropped from every container, and a source that has it is never deleted automatically.

## [3.1.1] - Unreleased

### Fixed

- 3.1.1 is published to Homebrew and crates.io, which never received 3.1.0. The Homebrew formula now installs the prebuilt release binary instead of building from source, so it needs no Rust toolchain.

## [3.1.0] - 2026-11-02

### Added

- The daemon refuses to start while the TUI is encoding.
- Running `av1converter` while the daemon is running opens the TUI attached to it: the same screens and keys act on the daemon's queue, disc runs and settings, and quitting leaves the encode running.
- A TUI attached to the daemon opens Track configuration when the daemon finishes analysing files that need it, and reports when an add queued nothing.
- A standalone TUI started before the daemon refuses to encode while the daemon runs and asks you to restart it so it attaches.
- Subtitle files next to a video (`Movie.srt`, `Movie.en.ass`, `Movie.en.forced.srt`) appear as extra subtitle tracks in Track configuration, in the TUI and the web UI, and selected ones are written into the output with their language and forced flag. SRT, ASS/SSA, WebVTT (`.vtt`), Blu-ray PGS (`.sup`), DVD VobSub (`.idx` + `.sub`, one track per language) and older text formats (MicroDVD `.sub`, SAMI `.smi`, `.txt`) are read. When the video is the only one in its folder, every subtitle file there is listed, including ones named only by language (`English.srt`, `ara.srt`, `Brazilian.por.srt`, `SDH.eng.HI.srt`). MKV output converts the older text formats to SRT, which keeps the source. The subtitle files themselves are never deleted.

### Fixed

- An attached TUI follows a daemon that was restarted, even one that runs under the same process id, closes dialogs about queue jobs and discards a track selection in progress, and stops with a version message when the new daemon is a different release.
- An attached TUI picks up a changed `daemon.auth_token` from config.toml, and says so when the daemon rejects its token instead of reporting it unreachable.
- Adding a large folder recursively from an attached TUI waits for the daemon's scan instead of failing silently after 5 seconds, and other actions such as cancelling are answered while it scans.
- On Windows, two different files with the same size and timestamps are both queued; before, the second was skipped as already queued. The check that a source is unchanged before it is deleted also tells such files apart.

## [3.0.0] - 2026-09-19

Changes since 2.6.1. This release adds disc ripping through MakeMKV, login autostart, and matching settings in the TUI and the web UI. It also hardens the daemon and the encode pipeline. Read **Breaking changes** before upgrading a daemon that is reachable from the network.

### Breaking changes

- A daemon bound outside loopback no longer starts over plain HTTP unless `allow_insecure_lan = true` is set under `[daemon]`. It also needs a non-empty `browse_root`. Both are checked when settings are saved and when the daemon starts; 2.6.1 only printed a warning.
- The web UI reads the access token from `#token=…` instead of `?token=…`, so old `?token=` links no longer log in. `av1converter --status` prints the new link.
- An `auth_token` shorter than 32 characters is replaced with a generated one when the daemon starts. A replacement entered in either settings page must have at least 32 characters, all printable ASCII without spaces.
- `output.container` accepts only `mkv`, `mp4` and `webm`; any other value loads as `mkv`.
- With `quality_preset` set to `low`, `medium` or `high`, the `[presets.*]` tables are rewritten from the preset whenever the configuration is loaded or saved. Set `quality_preset = "custom"` to keep hand-edited per-tier values.
- `disc.makemkvcon_path` must name a file called `makemkvcon` or `makemkvcon64` (with or without `.exe`). A wrapper script, such as one for a Flatpak install, has to be named `makemkvcon`.
- The command line takes a single option. Extra arguments print the usage and exit with status 2.

### Changed

- `--start` and `--start-foreground` replace `--daemon` and `--daemon-foreground`, which remain as aliases.
- Stopping or restarting the daemon keeps the running and queued jobs for the next start instead of marking them cancelled; the file that was encoding starts over, and files being analysed are analysed again.
- The terminal UI now always writes its daily log file, at level `info`, so an encode that deletes a source leaves a record. `AV1_DEBUG` raises it to `debug`, and `AV1_DEBUG=0` (or an empty value) no longer counts as enabled.
- Log lines about a queued file now carry its job id and path (`job{id=3 file=…}`), including the lines FFmpeg and VMAF failures produce; disc lines carry the drive or folder being read.
- The macOS login agent no longer discards its output: it writes the rolling `daemon.log.<date>` in the data directory, and `daemon-startup.log` holds what it prints before that log is open. Re-run `--install-service` (or turn Run at Startup off and on) to update an installed agent.
- Log files are bounded: both the terminal UI and the daemon roll their log daily and keep the last 7 files. A daemon started with `--start` writes `daemon.log.<date>` itself instead of having its stdout appended to an ever-growing `daemon.log`; what it prints before the log is open goes to `daemon-startup.log`, rewritten at every start.

### Added

- `--restart`, which stops a running daemon cleanly and starts it again.
- A deletion ledger: every VMAF-verified job with source deletion on appends one JSON line to `deletions.jsonl` in the data directory, recording the source, the output, their sizes, the scores, the threshold and whether the source was deleted or kept. A source whose decision cannot be written to the ledger is kept.
- **Disc ripping.** Import titles straight from a DVD or Blu-ray through MakeMKV, from the TUI (`Rip DVD / Blu-ray` on the home menu) or the web UI (`+ Disc`). Titles are extracted to a staging directory and then analyzed, track-configured and encoded exactly like a file opened by hand.
  - Ripping and encoding overlap: the next title reads from the disc while the previous one encodes, so peak disk use stays at one rip plus one encode input.
  - A rip appears in the queue as a job of its own, with progress and cancellation in the same place as everything else.
  - Staging files are deleted once their encode succeeds, kept when it fails, comes in under the VMAF threshold or cannot be VMAF-checked, and swept at startup when a rip was cut short.
  - Output files are named after the disc label (`<label>_t<NN>_av1.mkv`) rather than MakeMKV's `title_t00.mkv`.
  - Rips from a `BDMV` or `VIDEO_TS` folder are named after the folder above it, and rips from a disc image drop the `.iso` extension.
  - The default staging folder is private to the user (`av1converter-staging-<uid>`, mode 0700 on Unix), and a staging directory is only ever deleted from under the staging root.
  - A disc swapped between the scan and the rip is caught before extraction, by drive id, drive name and disc label and by each title's id, name, length and size.
  - A rip can be cancelled at any point, including while drives are being listed; cancelling stops `makemkvcon` and its children without waiting for them.
  - A rip cut short by a crash is cleaned up the next time the TUI or the daemon starts.
  - A failure is reported with MakeMKV's closing messages, and a run it reports as "… titles saved, 1 failed" is refused even when it exits cleanly and leaves a file behind. Titles a stopped run never reached are skipped with that error.
  - A title with no output directory configured is reported as an error instead of waiting in the queue.
  - On Windows, MakeMKV is found under `C:\Program Files (x86)\MakeMKV\` and `C:\Program Files\MakeMKV\`.
- `--scan-discs`, a diagnostic that prints the drives and the titles MakeMKV reports.
- `--purge`, which deletes configuration and daemon state after confirmation. Refuses while the daemon is running.
- **Run at Startup.** A Settings toggle (and `--install-service` / `--uninstall-service`) installs a systemd user unit on Linux or a launchd agent on macOS so the web UI comes up at login. Not stored in `config.toml`; `--status` reports whether it is installed. `--purge` removes the unit too.
- `[disc]` configuration block: `makemkvcon_path` (unset resolves through `PATH` and the platform's install location) and `staging_directory` (unset stages under the system temp directory).
- Complete settings parity between the TUI and web UI, including every per-tier encoder value, film-grain strength, track fallback, daemon/service controls, and disc paths. Host-sensitive values are writable from loopback web sessions and read-only to remote sessions.
- Four token-guarded API endpoints — `POST /api/discs/{list,scan,rip,cancel}` — accepting only drive and title ids the server itself reported. Disc state rides in `/api/status`, so the page still has one poll loop.
- Disc failures are reported in the user's language and told apart from one another: MakeMKV missing, no drive, empty drive, expired Blu-ray key, unreadable disc, permission denied, insufficient space, a swapped disc, and cancellation.
- `daemon.behind_proxy` (TUI and web Settings): treats every web request as remote, for a reverse proxy on the daemon host that a loopback browser cannot be told apart from. Off by default, so a browser on the daemon host keeps full settings access.
- TUI: daemon rows that need a restart say so, as in the web UI.
- Web UI: the autostart setting explains what it does, as in the TUI.
- TUI: `a` on the disc title list selects every title, or clears them.
- TUI: with a single drive, the disc flow scans it straight away, as the web UI does.
- TUI: the queue title shows overall progress and space saved, and the summary counts cancelled jobs apart from skipped ones.
- TUI: encoding starts as soon as the first job's tracks are confirmed, and `t` reopens the tracks of any job not being encoded, as in the web UI.
- TUI: `A` in track selection applies the choices to every file still waiting, matching tracks by order, as the web UI's "Apply to remaining files".
- TUI: files, folders and discs can be added while an encode, analysis or rip runs (`a` in the queue, `Esc` on Home returns to it); new files join the queue instead of replacing it, and files already queued are skipped. Abandoning track selection drops only the files not yet finished.
- TUI: `x` removes a waiting or finished job from the queue; a ripped title asks first and its staging files are deleted.
- TUI: `C` clears finished jobs from the queue while nothing runs, keeping the space-saved total; ripped titles ask first.
- Web UI: the queue page shows the encoder and VMAF status, and warns when this FFmpeg build lacks the encoder, libvmaf or libopus, as the TUI does.
- Web UI: queue rows show the CRF, the VMAF rating and threshold, "source kept" and the output file name (on hover), the track dialog names the output file, and the overall panel shows elapsed time, as the TUI does.
- Web UI: the Dolby Vision choice explains each option, marks the recommended one and warns about Profile 5, as the TUI dialog does.
- Web UI: an "All to Opus" toggle converts every selected audio track at once, or back to copy, like `O` in the TUI.
- Web UI: the file browser stays open after adding a file, so several files can be added in one go.

### Fixed

- Windows builds pass strict lint checks with Unix-only test helpers and imports excluded.
- The TUI settings screen now refuses the same saves the web UI does: clearing the output directory or moving the staging directory while ripped titles are waiting to be encoded, and a browse root that would exclude queued jobs.
- German: "Idle", "Scanning", "Cancelling", "Analyzing" and "Configuring" no longer read the same as another state or in the first person. The output directory setting says it is also used for disc rips, the TUI audio setting reads "Convert to Opus" as the web UI does, and the English dependency warning drops a stray capital.
- Errors a job can end with — a source that changed, an output that is the input or already exists, an FFmpeg failure or short encode, an analysis or encode crash, and a path that is not valid UTF-8 — are now shown in the configured language. The details FFmpeg and the operating system report stay in their own wording.
- The daemon's request errors — a path outside the browse root, a missing path, a file or folder that cannot be used, a job that is already encoding or being ripped, a busy disc drive, a disc that has not been scanned, and the autostart and daemon-enable refusals — are now shown in the configured language instead of English.
- Counts and hints built from separate words — "{n} selected", "{n} chapters", the session summary notification and the Dolby Vision hint — are now single translated sentences, so they read correctly in every language instead of following English word order and punctuation.
- The "(min …)" note next to a VMAF score, the QSV and AMF quality settings, the SVT-AV1 encoder name and the navigation label are now translated, in both the TUI and the web UI. A web request the daemon rejects without a message is also reported in your language.
- Saving settings flushes the new `config.toml` directory entry to disk and clears the temporary files an interrupted save left next to it.
- A config file that cannot be parsed is now copied to `config.toml.unreadable-<timestamp>` instead of a single `config.toml.bak`, so breaking the file a second time no longer blocks every settings save.
- Web UI: an open page follows a language change made from another client instead of mixing two languages.
- Web UI: after the daemon restarts, an open page prompts for the track choices of the new queue's jobs again.
- Web UI: saving a new access token no longer flashes an authorisation error on the requests that were already on their way.
- Web UI: trying to add a disc while another client holds the drive now says a disc operation is already running.
- Web UI: file sizes are written the same way everywhere on the page.
- Web UI: choosing a named quality preset now shows the rate factors that preset uses, instead of the previous custom values, as the TUI does.
- Web UI: a fault while drawing the dashboard no longer claims the daemon is unreachable.
- Web UI: screen readers now read out the question in a confirmation dialog.
- Web UI: leaving the page with unsaved track choices now asks first, as unsaved settings already did.
- Web UI: notifications work on browsers without popover support (Safari before 17), and a success message no longer replaces an error you have not dismissed.
- TUI: the first run says it is detecting the AV1 encoder instead of showing an empty screen while the test encodes run.
- TUI: an unreadable `config.toml` is reported in the notice line only, instead of also printing over the first screen.
- TUI: Settings shows a VMAF threshold with decimals, such as 93.25, instead of rounding it on screen.
- TUI: a long notice on the track screen no longer squeezes the subtitle list down to nothing on an 80x24 terminal.
- TUI: confirmation dialogs show their question again on terminals under 18 rows, where only the y/n line used to fit.
- TUI: the file browser opened for a recursive folder scan now says "Select a folder (recursive)", as the web UI does.
- TUI: PgUp/PgDn is now labelled "Scroll details" on the queue and results screens, which is what it scrolls there.
- TUI: the overall percentage and the space saved stay visible in the queue header when the file being encoded has a long name.
- TUI: the results screen can no longer be opened on an empty queue, for instance right after clearing every finished job.
- TUI: the text cursor comes back after quitting, a crash or a terminal error, and a terminal error on the way out now stops FFmpeg and removes the staging copies of queued rips as a normal quit does.
- A file that passed its VMAF check but kept its source now says why in both UIs (transcoded audio, a converted subtitle, a changed or unflushed output, a symbolic link and the rest), instead of leaving it to the log.
- A ripped file whose name is not valid UTF-8 no longer stops the daemon from saving its queue, which used to lose every later change to it.
- Settings no longer accept a VMAF threshold of 0 while source deletion is on, since nothing could fail it. VMAF failures are reported without a doubled prefix, an FFmpeg build that only lists a variant of the libvmaf filter is no longer taken for libvmaf support, and an empty scratch directory is removed at exit.
- Track selection now recognises more language codes, including Slovak, Icelandic, Persian, Croatian, Serbian, Bulgarian, Catalan, Indonesian, Malay and the Norwegian written forms. On macOS and Windows, two files whose names differ only in capitalisation no longer get the same output name, and a link pointing nowhere is skipped instead of queued.
- Staging directories this process left behind are now cleaned up on the next sweep, and an internal failure during a rip no longer leaves `makemkvcon` holding the drive.
- The staging directory can no longer be changed while ripped titles are waiting to be encoded, which used to leave their files behind for good.
- A disc swapped for another with the same title numbering is now caught by each title's length and size, and a MakeMKV notice that the Blu-ray key is about to expire is no longer reported as an expired key.
- The web file browser starts in the user's home directory on Windows, and a one-character argument on the command line no longer suggests an unrelated option.
- Stopping the daemon during a disc rip now leaves the title for the next start to settle, and a saved queue whose job ids run past its counter is kept instead of being discarded.
- The daemon now stops with an error when it cannot bind the web server, install its signal handler, or record the address it is listening on, instead of running where `--status` and `--stop` cannot find it. A failed start no longer leaves `ffprobe` processes behind.
- TUI cancel confirm (Esc → Yes) actually cancels encoding, analysis, and disc work instead of only closing the dialog.
- Encode/probe/VMAF cancel kills the whole process group; shutdown `kill_all` skips reused PIDs and on Windows no longer requires the child image to match this binary.
- Output publish never clobbers an existing file (exclusive create instead of checked rename).
- Cancelling after a successful encode or during VMAF removes the finished output so a retry is not blocked.
- VMAF auto-delete and quality warnings require both mean and minimum sampled-frame scores; UIs and logs report the min as well as the mean.
- Stopping the daemon during a VMAF check no longer marks the job done with no output file; it is encoded again on the next start, and a ripped title stays staged.
- Cancelling an encode or an analysis in the TUI keeps queued ripped titles, as the web UI does, instead of deleting them.
- The staging sweep removes only the folders AV1Converter created for a rip. A folder of your own in the staging directory whose name starts with `rip-` is no longer deleted.
- Applying track choices to remaining files copies the Dolby Vision choice only to files of the same Dolby Vision profile. A profile 5 file no longer inherits "keep Dolby Vision" from a profile 8 file, and a profile 8 file no longer loses its Dolby Vision because a profile 5 file was set to HDR10.
- A job set to keep Dolby Vision that runs on a hardware encoder, which converts it to HDR10, now keeps its source instead of deleting it after VMAF passes. The log says why.
- Sources with streams the output does not carry, such as a second video stream, a data stream (timecode, GPS) or a Dolby Vision profile 7 enhancement layer, are no longer deleted after a passing VMAF check. Sources whose streams cannot be probed are kept too.
- Sources that are not 4:2:0 at 10 bits or fewer (4:2:2, 4:4:4, RGB, alpha or 12-bit video), or whose pixel format cannot be read, are no longer deleted after a passing VMAF check, since the 4:2:0 10-bit encode reduces them in ways VMAF does not measure.
- A queue file whose selected subtitles no longer match the source's tracks keeps the source, and a subtitle with no known output codec is left out instead of being written with the container's default.
- The TUI encodes and analyses with the saved configuration. Unsaved edits on the Configuration screen, such as a lower VMAF threshold or turning on source deletion, no longer apply to the next job.
- Portrait 4K uses the 4K VMAF models (long side ≥ 3840).
- Dolby Vision without a readable `dv_profile` fails analysis instead of encoding IPT as bare PQ.
- `film_grain` is SVT-AV1 only in settings; the web Settings tab no longer breaks when a hardware encoder is selected.
- Web i18n refresh no longer clobbers live status text or clears the file-browser pick callback.
- Queue add reports true duplicates separately from other skips; concurrent add of the same inode is deduped.
- Empty auth tokens never open the API.
- Cancelling disc listing respects shutdown; encode/disc workers join within the shutdown grace.
- Preferred languages match BCP-47 region tags (`en-US` ↔ `eng`).
- A job's analysis result no longer overwrites a status the job had already reached, so a file that failed keeps the reason it failed.
- The web UI's Cancel button now stops an in-progress disc rip, not only an encode. `+ Disc` is disabled while a rip is running.
- Daemon shutdown now kills leftover ffmpeg/ffprobe/makemkvcon children after the grace period and waits for the encode and rip worker threads to finish.
- Turning off Run at Startup from the TUI uninstalls the login unit without stopping a daemon that is already running, matching the web UI.
- A successful queue save keeps the previous `queue.json` as `queue.json.bak`; a corrupt file reloads from that backup.
- Web status pill prefers verifying over encoding; the track modal no longer opens over unsaved Settings; cancelled jobs appear in the batch summary; cancel uses an in-page confirm; a skipped poll tick is retried.
- The TUI home title and the disc Discovering screen follow the selected language. `--start` mints an auth token only after taking the PID lock.
- After a forced shutdown, leftover encode/rip messages are applied before `queue.json` is written, so a killed encode is not restarted as Ready. HTTP mutations are refused once shutdown starts, and in-flight requests finish before worker handles are taken.
- Cancel encoding no longer silently cancels a concurrent disc rip. The web disc browser can pick an ISO. Analysis can be cancelled from the dashboard. Removing or clearing a ripped job deletes its staging file.
- Recursive folder add respects shutdown. Unix child kill covers the process group. TUI quit uses the same grace-then-kill path. Finish lists VMAF-check failures, Esc returns to the queue, and Enter confirms before clearing.
- AMF encodes no longer come out near-lossless: the 0–51 quality value is scaled onto AMF's 0–255 quantizer.
- The output container is limited to `mkv`, `mp4` and `webm`. Streams a container cannot hold are left out or converted instead of failing the encode: bitmap subtitles are dropped from WebM (and from MP4, except DVD subtitles), WebM audio that is not Opus or Vorbis becomes Opus, and TrueHD copies into MP4 work.
- MKV output keeps attachments such as embedded fonts and cover art.
- The output container is chosen from `mkv`, `mp4` and `webm` in both settings screens, and the track screens show which audio tracks the container converts to Opus (with the bitrate) and which selected subtitles it leaves out.
- VMAF verification works when the temporary path contains `:`, as every Windows path does.
- Dolby Vision profile 8.2 sources (SDR base layer) are tagged BT.709 instead of PQ/BT.2020.
- QSV no longer passes the `-look_ahead` option, which `av1_qsv` does not have.
- A deselected audio track that runs past the video no longer makes a finished encode count as stopped short.
- An encode whose video stops short is caught even when an audio track still runs the full length, and a shortfall of more than 0.5% of the source (at least two seconds) now counts, down from 2%.
- An analysis failure on a path containing "Cancelled" is reported as an error, not a cancellation.
- Empty or relative `XDG_*`, `HOME`, `APPDATA` and `LOCALAPPDATA` values are ignored instead of placing configuration in the working directory. A non-UTF-8 command-line argument prints usage instead of panicking.
- The private temporary directory is recreated when the system cleans it up under a long-running daemon.
- The launchd agent receives `PATH`, so an FFmpeg installed through Homebrew is found at login. Turning autostart off also disables the launchd job.
- The systemd unit stops with `KillMode=mixed` and a stop timeout that covers the daemon's own grace, so a stop cancels the running job cleanly; `%` and `$` in the binary path are escaped.
- `--start` reports success only once the daemon is listening, and a failed bind as a failure. Shutdown cancels disc and analysis work before waiting for HTTP requests and no longer waits indefinitely for a stalled client. A running probe is reached by cancellation. A PID lock can no longer be taken on an already-deleted PID file.
- Starting the daemon no longer deletes staged rips that a running TUI is waiting to encode, quitting the TUI removes its staged rips, leftover staging directories are also swept when a disc run ends, and cancelling a rip kills makemkvcon's whole process group.
- On Windows, staging directories and partial encodes owned by a running instance are recognised as in use instead of being treated as leftovers.
- `--install-service` reports a daemon that fails to start (a port already in use, for example) as a failure and removes the unit or agent, instead of claiming it will start at login. A daemon that is still starting after 30 seconds stays installed, with a note to check `--status`.
- The launchd agent runs as a standard process rather than a background one, so macOS no longer throttles its disk access; `Nice` still lowers its CPU priority.
- `--purge` removes the login service only after the confirmation.
- Web API: the output directory is confined to `browse_root` even when outputs go next to their sources; a saved directory that has since disappeared no longer blocks saving other settings and is reported as a warning. Disc scans and rips no longer hold the daemon's state lock during filesystem checks, and are refused once shutdown starts. Saving tracks for a Dolby Vision job after switching to a hardware encoder works. Concurrent settings, autostart and queue-add requests no longer overwrite each other or bypass the browse root. The cancelled count survives clearing finished jobs. Folder mode skips directories named like videos, omitted track lists keep their values, requests through a reverse proxy with forwarding headers are treated as remote, and a padded browse root is trimmed. Old disc titles are cleared when drives are listed.
- Web UI: removing a ripped job, or clearing finished jobs that include one, asks first. Settings are re-read when the tab opens. Closing a tracks dialog stops further automatic prompts until new files arrive. The disc dialog no longer flashes "No drive found" or old titles. Keyboard focus survives Move up and disc dialog redraws. The file browser cannot select a folder it did not load. Adding `#token=` to an open page logs in. Interface strings are fetched again after a failed load, durations are translated, "Queue is empty" waits for the queue to load, refreshes after actions show the new state, and cancel re-checks what is running after the confirmation. The breadcrumb and track rows fit phone widths.
- TUI: a rip that fails while being cancelled no longer leaves the queue stuck on "Cancelling". A finished job no longer throws you out of track configuration. Cancelling analysis keeps already analysed jobs and does nothing once analysis has finished, and it reaches every analysis batch. Ctrl and Alt shortcuts no longer type letters into text fields, and `Shift+Tab` moves focus backwards. Long notices and the configuration footer wrap instead of being cut off, text uses the terminal's default colour, `Space` selects the open folder in folder mode, quitting with unsaved settings says so, a scan finishing during a cancel returns to the drive list, and the remaining English status messages are translated.
- Small terminals keep the home menu and its notices visible, disc titles and other normal text use the terminal's default colour, the Performance heading appears once, titles without chapters omit the count (TUI, web and `--scan-discs`), ripped titles no longer claim their source was deleted, quitting warns that ripped titles still in the queue will be deleted, long configuration values end with an ellipsis, and the Opus target stays visible in narrow track panels.
- The web page no longer scrolls sideways on phones, and queue sizes stay on one line.
- The cancel prompt says that jobs waiting to encode are cancelled with the current encode.
- The Nix flake is pinned with `flake.lock`, and rebuilding it produces identical output.
- Cover art that comes before the video in an MP4/MOV is no longer analysed, encoded and VMAF-checked in place of the film, which could delete the source after a one-frame encode.
- The source is kept when a selected subtitle track is converted or left out, or when cover art or other attachments are not carried into the output.
- The encoded output is flushed to disk before the source is deleted; if the flush fails, the source is kept.
- Restarting the daemon no longer marks jobs as outside `browse_root` because their source was deleted or the share is not mounted yet. Finished jobs keep their history, and a staged rip is no longer swept while its job still exists.
- First-run encoder detection encodes one test frame with each hardware AV1 encoder instead of matching GPU names, so Turing Quadros, AV1-decode-only GPUs and AMD cards are no longer given an encoder they cannot use; Windows no longer calls the deprecated wmic.
- A config section with only some keys keeps the defaults for the rest instead of discarding the whole file; a config.toml that cannot be read is reported in the TUI status line.
- A `[presets.<tier>]` table with only some values keeps that tier's defaults for the others instead of discarding the whole configuration.
- Web settings under a browse root refuse an output directory that is outside it or missing with the same message, so a remote session cannot use the check to learn which directories exist on the host.
- `POST /api/settings` with only some keys changes just those keys instead of resetting the rest to defaults. `POST /api/job/tracks` refuses a track list, `remux_only` or `apply_to_remaining` of the wrong type instead of ignoring it.
- Web settings refused because of a job queued during the save report an error when the previous settings cannot be written back, instead of claiming nothing changed while `config.toml` holds the refused values.
- TUI: once a file starts encoding, its open track configuration says so and ignores track, remux and Dolby Vision changes, instead of applying them to the running encode.
- A file under the VMAF threshold is marked "Source kept" only when source deletion is on. The TUI names the score that failed (the mean, or the minimum when only it is low) against the threshold the file was checked with, and the web shows the same on the tag's tooltip and no longer rounds the threshold in the badge.
- TUI: notices such as "Tracks applied to …" and "Removed … finished" show on the queue screen when they happen, instead of later on Home.
- Running work can be cancelled one kind at a time: on the TUI queue `A` cancels the analysis and `E` the encode while a rip or analysis also runs, and the web shows a separate Cancel analysis button during an encode. Cancelling an encode in the TUI no longer also stops a running rip.
- TUI: `b` in Settings picks the output directory, browse root or staging directory in the file explorer, as the web's Browse button does.
- Web: the track dialog's "Opus unavailable" warning also appears when the output container forces Opus, and no longer appears for tracks that are already Opus and are copied, as in the TUI.
- Web: settings can be saved when `config.toml` holds a VMAF threshold with more than one decimal, such as 93.25.
- Web: an open track dialog turns read-only with the "already encoding" note once its file starts encoding, instead of offering a Save that fails.
- Web settings cannot clear browse_root while the running daemon listens outside loopback, even when the saved bind address is loopback.
- A web request from `::ffff:127.0.0.1` counts as loopback.
- The output directory disc rips need can be set in the web UI and TUI while "same directory" is on; the add-to-queue toast reports skipped and already-queued files separately and is translated.
- Web UI: closing a track dialog without saving no longer opens the next job's dialog a second later, and an automatic track dialog no longer opens over another dialog.
- An infinite `DURATION` tag no longer makes the saved queue unreadable.
- A recursive add skips an unreadable subfolder instead of stopping at it.
- The access token must be printable ASCII without spaces, so the web UI can always send it.
- A daemon starting while `--status`, `--start` or service install checks on it no longer exits at once.
- `--stop`, systemd and launchd wait long enough for the daemon's final queue save.
- Windows: an empty PID file left by a crash no longer blocks every start, and a failed `tasklist` no longer removes a running daemon's PID file.
- Delete-on-success keeps a symlinked source rather than removing the link and reporting it deleted.
- Adding files reads their identities without holding the daemon lock.
- Teletext and CEA-608 subtitle tracks, common in DVB `.ts` recordings, are left out of MKV output instead of failing the encode; the source is kept.
- TUI: saving a different encoder re-checks that FFmpeg has it, updating the Home warning and saying so when it is missing; the startup warning about a missing encoder no longer stays on screen for good.
- TUI: Ctrl+C while shutting down no longer opens a dialog that cannot be answered, and `q` on the "terminal too small" screen asks to quit even while a settings field is being edited, instead of typing into it.
- TUI: notices in Chinese no longer lose their last line, because rows for text without spaces are counted the way the terminal wraps them.
- TUI: in the disc folder picker, Space on `..` scans the open folder, as the help bar says, instead of going up a level.
- TUI: a panic in a background thread goes to the log instead of being printed over the screen.
- TUI: during an encode, the track configuration "(n/m)" counter and the switch-file hint count only the files that can still be configured.
- TUI: a long file name no longer pushes the question out of the Dolby Vision dialog.
- Web: toasts use the full screen width on phones instead of at most half of it.
- Web: queue text can be selected during an encode, and screen readers no longer re-read every row once a second.
- Web: a missing VMAF score or progress value shows "?" instead of 0.0.
- Web: track changes made while a save is still being sent are no longer dropped without asking.
- Web: going back to the drive picker in the disc dialog no longer shows the previous scan's error.
- Web: a status poll that hangs, for example after the computer sleeps, times out after 10 seconds and shows the offline banner.
- Web: dragging a text selection out of a dialog no longer closes it, or cancels a running disc scan.
- Web: Windows paths in the file browser show backslash separators, including after the drive.
- A blank `output_directory` in config.toml counts as unset instead of writing encodes to the working directory.
- `--stop`, `--status`, `--uninstall-service` and `--scan-discs` no longer create config.toml or probe the GPU when there is no configuration yet.
- When `--start-foreground` generates an access token it points to `--status` for the link, instead of to a URL it does not print.
- Settings errors from the TUI and the web UI (output folder, browse root, staging and MakeMKV paths, bind address, port, token length) and the web "no video files" error follow the interface language, and the TUI names the output-folder problem instead of showing a field label.
- Translation fixes: one term for disc ripping in Chinese, German, Italian and Spanish; "source", "encoder", "settings" and "folder" are used consistently; the Spanish autostart notice says "at login"; German daemon notices use "Sie"; the Chinese Dolby Vision profile label and track dialog are corrected.
- An unreadable `queue.json` is moved to `queue.json.unreadable-<time>` instead of being replaced by an empty queue, `queue.json.bak` is refreshed only from a queue that reads back, and both UIs say where the file was kept.
- `--install-service`, and the access token `--start` generates, refuse to run on a `config.toml` that cannot be read instead of saving defaults over it.
- TUI: finishing an analysis, encode or rip no longer switches away from Home, file selection, file review or Settings; files added on the review screen are analysed once confirmed, and a Settings field being edited stays open.
- `--stop` and `--restart` signal the daemon only while it still holds its PID file lock, and wait for that lock to be released, instead of signalling whatever process has since reused its PID.
- Web UI: closing the disc dialog, or going back in it, no longer cancels a disc scan another browser tab started.
- Web UI: "Clear finished" asks before deleting a finished rip even when the rip finished after the page last refreshed; the daemon refuses to clear finished rips without that confirmation.
- Web UI: the "daemon unreachable" banner appears on time while the track dialog is loading for a file that just finished analysis.
- Run at Startup carries `XDG_CONFIG_HOME` and `XDG_DATA_HOME` into the systemd unit and launchd agent, so a daemon started at login uses the same configuration and queue as the shell that installed it. Re-run `--install-service` to pick this up.

### Known limitations

- Dolby Vision profile 7 UHD discs are extracted by MakeMKV with the enhancement layer as a separate MKV track, which FFmpeg will not recombine. Those discs encode from the HDR10 base layer and the EL/RPU track shows up as a stray stream.
- The disc test suite runs against a fake `makemkvcon`; ripping has not been checked against real hardware.

[3.0.0]: https://github.com/framicheli/av1converter/compare/v2.6.1...v3.0.0
