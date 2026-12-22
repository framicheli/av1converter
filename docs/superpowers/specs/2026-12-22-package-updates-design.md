# Automated AUR and Nix updates

Use `Cargo.toml` as the only maintained source of the application version and minimum Rust version. Keep end-user builds reproducible.

## Approaches

- **AUR:** Generate a fixed-version `PKGBUILD` and `.SRCINFO` from the released tag. Looking up the latest version inside `makepkg` would let identical recipes build different versions.
- **Nix:** Check the pinned build automatically on pull requests. Only a manual run from `main` can propose a tested `nixpkgs` update to `flake.lock`. Prefer this over adding `rust-overlay`. When the default compiler is too old, use the versioned Rust package set matching `rust-version` from the same pin. Fail clearly if neither qualifies.

## Boundaries

Use the existing main-only release and manual retry paths. Publish to the AUR only after a GitHub release exists, with a dedicated SSH key and verified host identity. A retry must not downgrade an existing package. Nix updates require a successful build and human review before merge. Do not change runtime behavior, install a service or run a release during development.
