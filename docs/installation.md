# Installation

`ffmpeg` and `ffprobe` 8.0 or newer must be on your `PATH` whichever way you install; see [Prerequisites](../README.md#prerequisites) for the FFmpeg features each option needs.

## Cargo

Installing with Cargo or building from source requires Rust 1.100 or later.

```bash
cargo install av1converter
```

## Nix

The flake builds the binary only; `ffmpeg` and `ffprobe` still have to be on your `PATH`. The package and development shell use the default Rust compiler in the pinned `nixpkgs` if it meets the minimum in `Cargo.toml`. Otherwise they use the matching versioned compiler from the same pin.

```bash
nix run github:framicheli/av1converter             # run without installing
nix profile install github:framicheli/av1converter # install into your Nix profile
```

For maintainers: pull requests to `main` build the pinned package without updating `flake.lock`. To refresh `nixpkgs`, choose **Actions → Nix → Run workflow** on `main`. If the pin changes, the workflow builds the package and checks its version before opening or updating a single pull request for `flake.lock`. Review and merge it manually. There are no scheduled updates.

The repository must allow GitHub Actions to create pull requests under **Settings → Actions → General → Workflow permissions**. Only the job that proposes the update gets write access.

## Homebrew

macOS (Apple Silicon and Intel) and x86_64 Linux; installs the prebuilt release binary and pulls in `ffmpeg`.

```bash
brew tap framicheli/tap
brew install av1converter
```

The formula lives in [framicheli/homebrew-tap](https://github.com/framicheli/homebrew-tap) and is updated automatically by the release workflow.

## Debian, Ubuntu, and Fedora

Download the package for your release from the [release page](https://github.com/framicheli/av1converter/releases), then install it:

```bash
sudo apt install ./av1converter_VERSION_amd64.deb
sudo dnf install ./av1converter-VERSION-1.x86_64.rpm
```

On Fedora the RPM depends on the `ffmpeg` package from RPM Fusion; enable its *free* repository first and replace `ffmpeg-free` (see the platform notes under [Prerequisites](../README.md#prerequisites)).

## Release binary or source

Download the archive for your platform from the [release page](https://github.com/framicheli/av1converter/releases). Check its SHA-256 hash against `SHA256SUMS` before extracting it.

- **Linux and macOS:** Extract the `.tar.gz` archive, rename the executable to `av1converter` and put it in a directory on your `PATH`.
- **Windows x64:** Extract `av1converter-x86_64-pc-windows-msvc.exe.zip`. Rename the extracted file to `av1converter.exe` and add its folder to your user `Path`. Open a new PowerShell window and run `av1converter --version`. Make sure `ffmpeg.exe` and `ffprobe.exe` are also on your `Path`.

To build from source with Rust 1.100 or later:

```bash
git clone https://github.com/framicheli/av1converter.git
cd av1converter
cargo build --release
```

The compiled binary is `target/release/av1converter` (`target\release\av1converter.exe` on Windows).

## AV2 (Experimental)

Use the [isolated build instructions and patches](../packaging/av2/README.md) for FFmpeg n9.0, SVT-AV2 v0.1 and AVM v1.0.0. The original SVT encoder patches alone only qualified for IVF. Both `ffmpeg` and `ffprobe` on the daemon host need the AV2 MP4 extensions. The startup check also needs AAC encoding and decoding.

Start or restart the daemon with the matched tools first on its PATH. Press `d` in Settings and check **AV2 (Experimental) · MP4**. A failed check blocks AV2 conversion. See [usage and limitations](usage.md#av2-experimental).

## FFmpeg with H.266

The FFmpeg packages above may lack `libvvenc`, which [experimental H.266 encoding](usage.md#experimental-h266--vvc) needs. Check with `ffmpeg -encoders | grep libvvenc`. If nothing is printed, use a build configured with `--enable-libvvenc`, put it first on the daemon's `PATH` and run `av1converter --restart`. AV1 encoding does not need it. Converting Dolby Vision profile 5 to H.266 also needs `libplacebo` and a working Vulkan driver in the same build.

## Uninstallation

Run `av1converter --stop` before removing the binary. If you enabled login autostart on Linux or macOS, also run `av1converter --uninstall-service`.

To also delete configuration and daemon state (queue, logs, access token), run:

```bash
av1converter --purge
```

It refuses while the daemon is running, lists the directories (and the login service, if installed) it will remove, and asks `Are you sure? [y/N]`; answering anything but yes changes nothing. The binary, encoded files, and a custom disc staging directory are left alone. Package uninstall does not delete user data, so `--purge` has to run while the binary is still installed.

Then use the same tool that installed it:

```bash
cargo uninstall av1converter
nix profile remove av1converter
brew uninstall av1converter
sudo apt remove av1converter
sudo dnf remove av1converter
```

For a manual installation, remove the binary you placed on `PATH`.
