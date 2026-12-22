# Automated package updates implementation plan

> Execute inline with `superpowers:executing-plans`. Track each step below.

**Goal:** Stop maintaining separate AUR and Nix versions by hand.

**Architecture:** Extend the existing release workflow for AUR. Check the pinned Nix build on pull requests and refresh `nixpkgs` only on request.

**Tech Stack:** GitHub Actions, Arch `makepkg`, Bash, Nix flakes.

**Spec:** [Automated AUR and Nix updates](../specs/2026-12-22-package-updates-design.md)

## Global constraints

- Work locally on `4.0`. No pushes, remote settings changes, secret provisioning, tags or releases during implementation.
- Keep publication credentials out of build steps. Use pinned action revisions. Do not change application code.

## Review focus

Check for wrong tags, missing credentials, repeat publication, unsupported Rust versions and duplicate lockfile PRs.

### Task 1: Release a fixed AUR recipe

**Files:** `packaging/aur/PKGBUILD.in`, `.github/workflows/release.yml`, `docs/installation.md`.

- [x] Reproduce the stale `pkgver=3.0.0` against `Cargo.toml`. Replace the stale pin with a template and render from the release's `vX.Y.Z` tag, checking it against the tagged manifest. Set `pkgrel=1` for new versions.
- [ ] Run `makepkg --printsrcinfo` unprivileged on Arch, assert both versions and the exact source tag. Reject malformed or mismatched tags. Test a second sample version without editing the template.
- [x] Publish only `PKGBUILD` and `.SRCINFO` to `aur@aur.archlinux.org:av1converter.git` after release or explicit retry. Verify the SSH host key. Skip clearly if `AUR_SSH_PRIVATE_KEY` is absent. Never force-push or overwrite a newer or equal version. Test against a local fixture only.
- [x] Document AUR account/key setup and first publication. Check workflow and shell syntax. Commit locally.

Local verification: Arch's `makepkg` generated metadata on macOS for 4.0.0 and 5.12.17. Release and retry tests used local Git fixtures with publication disabled. The Arch container run remains unverified.

### Task 2: Build and refresh the Nix pin

**Files:** `flake.nix`, `flake.lock`, `.github/workflows/nix.yml`, `docs/installation.md`.

- [x] Verify the old pin falls below `package.rust-version`. Refresh only `nixpkgs`. Select the default Rust package set if compatible, otherwise the matching versioned package set, for both the package and development shell.
- [ ] Build with `nix build --no-write-lock-file` on pull requests. Compare the built binary's `--version` with `Cargo.toml`. Verify an unavailable compiler produces an actionable error.
- [x] Allow `nix flake update nixpkgs` only on manual dispatch (`workflow_dispatch`) from `main`. Verify that pull requests run the build check without updating the lock and that the workflow has no timer. Skip unchanged locks. Build the candidate before opening or updating one review PR containing only `flake.lock`. Give write permissions only to the PR job.
- [x] Document required GitHub permissions, validate workflows and diffs, and commit locally. Report any unavailable checks explicitly.

Local verification: checked the pinned source hash and evaluated the package and shell with Rust 1.100.0 on `x86_64-linux` and `aarch64-darwin`. Tested a compatible default and an unavailable minimum. The Linux build was a dry run. The full build, packaged binary check and pull request creation remain unverified.
