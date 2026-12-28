# Daemon mode

- [Starting and stopping](#starting-and-stopping)
- [Starting at login](#starting-at-login)
- [Attaching the TUI](#attaching-the-tui)
- [Logs and queue file](#logs-and-queue-file)
- [Security](#security)

The daemon runs headless and owns the queue and the conversions. The queue is persisted, so jobs still waiting when the daemon stops are restored on the next start. If a pre-4.0 TUI is encoding, let it finish before starting the daemon.

## Starting and stopping

Run `av1converter` to start or join the daemon. A new TUI starts a missing daemon only on loopback. It does not install a login service. Two cases need an explicit start:

- If the old `daemon.enabled` setting was `false` and `queue.json` or `queue.json.bak` exists, run `av1converter --start` once when you are ready to resume conversions. Until then the TUI leaves the queue, configuration and staging files alone.
- If you configured a network or wildcard listener, start it with `av1converter --start` or a previously configured login service. The [network safeguards](#exposing-the-daemon-to-a-network) still apply.

To manage the daemon without the TUI:

```bash
av1converter --start       # start in the background
av1converter --restart     # stop cleanly, then start again
av1converter --status      # is it running, and where
av1converter --stop        # stop it; an active encode starts over on the next start
```

- `--start` waits up to 30 seconds for the daemon to publish its listening address. If two launches race, only one daemon creates the token and restores the queue. The other launcher waits for that daemon or reports that it is already running. Until the listener is ready, `--status` reports the starting PID without an address.
- An invalid configuration, a busy port, an older TUI encoding a file, or a `browse_root` that cannot be resolved to a directory blocks startup before queue recovery or staging cleanup. If the root is on an unmounted volume, mount it and try again. `--restart` checks the configuration and root before stopping the current daemon.
- `--stop` and `--restart` stop an active encode cleanly and keep the queue: the file that was encoding starts over, and the jobs behind it stay queued for the next start. `--stop` waits up to 45 seconds. On Windows it checks the PID and per-run stop event together before signalling the daemon; a daemon started by an older release has no such event and is reported as unstoppable rather than force-killed.
- `--start` detaches the daemon from the launching terminal on every platform: on Unix it runs in a new session, on Windows as a console-free child. Closing the terminal that started it leaves the daemon, the queue and any running conversions alone.
- The old `--daemon` and `--daemon-foreground` spellings remain available as compatibility aliases.

## Starting at login

AV1Converter supports login autostart on Linux and macOS. On Windows, opening the TUI or running `av1converter --start` starts the daemon in the background, but neither sets it up to run at login.

On Linux or macOS, turn on **Run at Startup** in Settings, which applies immediately without saving, or use these commands:

```bash
av1converter --install-service    # systemd user unit (Linux) or launchd agent (macOS)
av1converter --uninstall-service  # remove it
```

`--install-service` starts the daemon right away if it is not already running. The daemon generates a token if needed. The unit records your `PATH`, and `XDG_CONFIG_HOME` and `XDG_DATA_HOME` when they are set, at install time, so an FFmpeg installed through Homebrew or another package manager is found and the daemon reads the same `config.toml` and queue as the shell that installed it. Re-run `--install-service` (or turn Run at Startup off and on) after upgrading from an older version, moving FFmpeg, or moving the binary.

- `--stop` does not disable login autostart. The next login, an explicit `--start`, or a new TUI launch on loopback can start the daemon again.
- On a headless Linux machine the user unit dies at logout unless lingering is enabled (`loginctl enable-linger $USER`).
- Turning **Run at Startup** off in the TUI Settings leaves the current daemon session running and prevents it from starting at the next login. On macOS the launchd job is also disabled, so a crash does not relaunch it.

## Attaching the TUI

Each TUI connects to the same daemon and sees the same queue. If the daemon is still starting, the TUI waits for its address before reading the token and requesting the first snapshot.

For SSH, connect to the daemon host as the user who started it and run `av1converter` there. Use the same `XDG_CONFIG_HOME` and `XDG_DATA_HOME` if you set them. You can leave the daemon on loopback; no port forwarding is needed. The daemon stays alive after the last terminal closes, even when idle. The operating system may still end the process at logout.

- Quitting with `q` or `Ctrl+C`, or closing the terminal window, closes only the TUI and leaves the encode, the queue and any staged rips running in the daemon.
- If you're on the queue when analysis finishes and no encode is running, Track configuration opens for jobs awaiting confirmation. `Esc` returns to the queue and leaves them waiting. Highlight a waiting job and press `t` to edit its tracks.
- The Finish screen opens when the daemon's encode ends while you are on the queue, and its **New conversion** clears the daemon's finished jobs as `C` does.
- If the daemon stops answering, the TUI shows `Daemon unreachable, retrying…` and accepts only navigation, help and quit keys until it is back; other request failures show `The daemon did not answer: …`.
- When the daemon restarts, the TUI closes open dialogs about queue jobs, and on Track configuration discards the selection in progress and returns to the queue.
- If the daemon rejects the TUI's access token, the TUI re-reads `daemon.auth_token` from config.toml once and otherwise shows a token message with the same key limits.
- A TUI from a different release refuses to attach and prints both versions with a hint to run `av1converter --restart`; a daemon restarted into a different release while attached shows the same message and blocks actions.
- After `--stop`, an open TUI waits for a new launch or explicit `--start`. It never starts a replacement itself.
- When the daemon sees the TUI as a remote client (it listens on a specific non-loopback address, or `behind_proxy` is on), the TUI shows the `[daemon]` and `[disc]` settings and autostart dimmed and read-only. To turn `behind_proxy` off again, stop the daemon, edit `config.toml` and start it.

## AV2 (Experimental)

At startup the daemon encodes four AV2 frames with AAC in MP4, checks the streams with FFprobe and decodes both tracks. Attached clients use the daemon result. Restart the daemon to repeat the check after changing FFmpeg.

The snapshot field `codec_support.av2_mp4` replaces `av2_ivf`. An older snapshot cannot authorize MP4. Use matching daemon and client versions. Track confirmation uses `target = "av2"` with the usual track selections. A restored job with an unsupported container cannot start.

## Logs and queue file

The daemon stores its queue and file logs in `$XDG_DATA_HOME/av1converter/`, or `~/.local/share/av1converter/` if `XDG_DATA_HOME` is unset. On Windows, it uses `%LOCALAPPDATA%\av1converter\` when neither `XDG_DATA_HOME` nor `HOME` is set.

- A background daemon started by the TUI or `--start` writes `daemon.log.<date>`. Logs roll daily and the last 7 files are kept. Check `daemon-startup.log` for errors before logging starts. Each background launch rewrites that file.
- The macOS launchd agent has no console and writes the same `daemon.log.<date>` and `daemon-startup.log`.
- `--start-foreground` and the systemd unit log to stdout (`journalctl --user -u av1converter`).
- `AV1_DEBUG` raises the log level to debug, as for the TUI (see [Debugging](configuration.md#debugging)).

The queue is saved to `queue.json` in the same directory, with the previous readable save kept as `queue.json.bak`. A `queue.json` that cannot be read is moved to `queue.json.unreadable-<time>` and the queue reloads from `queue.json.bak`; the attached TUI shows where the file was kept.

## Security

The API can browse the filesystem, start encodes and rewrite the configuration, so the daemon binds to `127.0.0.1` and is guarded by an access token.

### Access token

The daemon always requires a bearer token. It never includes the token in a URL, printed address or log.

- **In Settings:** Leave the token field blank to keep the current token. To replace it, enter at least 32 printable ASCII characters without spaces and save.
- **In `config.toml`:** If `auth_token` is empty or shorter than 32 bytes at startup, the daemon generates a random 128-bit token and saves it to the file.

The API also requires JSON for mutations, caps request bodies, and confines restored as well as newly added jobs to `browse_root`.

### Exposing the daemon to a network

- `browse_root` — set it. It is the only directory the file browser and the queue will accept paths under, and it is the difference between "manage my media library" and "read every file this user can read". An empty `browse_root` is refused when the daemon binds outside loopback.
- `bind_address` — leave it on loopback unless you mean it. A non-loopback bind is refused unless `allow_insecure_lan = true` (plain HTTP would otherwise expose the Bearer token on the LAN).

The daemon serves plain HTTP. The built-in server accepts requests before the token is checked, and puts no limit on header size or how long a connection may stay idle. If it must be reachable beyond the local machine, put it behind an HTTPS reverse proxy with connection/request timeouts and rate limiting, and keep the direct daemon port firewalled from untrusted networks. It is intended for trusted local or LAN use, not direct internet exposure.

### Host-level settings

The `[daemon]` and `[disc]` blocks can widen host access or select an executable, so they are writable only by clients the daemon sees as local: a loopback peer with a loopback `Host` and no proxy forwarding header. They remain visible but read-only to other clients. A request carrying `X-Forwarded-For`, `X-Forwarded-Host`, `X-Real-IP` or `Forwarded` counts as remote. A reverse proxy on the same host that adds none of those headers (nginx's default `proxy_pass`, for example) looks like a local client: set `behind_proxy = true` when one forwards to the daemon, and every request then counts as remote. `makemkvcon_path` only accepts a file named `makemkvcon` or `makemkvcon64` (with or without `.exe`).
