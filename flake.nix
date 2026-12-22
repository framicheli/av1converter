{
  description = "A terminal-based interactive tool to batch convert video files to the AV1 codec using FFmpeg";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
        minimum = cargoToml.package.rust-version;
        series = pkgs.lib.versions.majorMinor minimum;
        versioned = "rustPackages_${builtins.replaceStrings [ "." ] [ "_" ] series}";
        rust =
          if pkgs.lib.versionAtLeast pkgs.rustc.version minimum then
            pkgs.rustPackages
          else if pkgs ? ${versioned} && pkgs.lib.versionAtLeast pkgs.${versioned}.rustc.version minimum then
            pkgs.${versioned}
          else
            throw "AV1Converter requires Rust ${minimum} or newer. Run `nix flake update nixpkgs` to refresh the compiler.";
      in
      {
        packages.default = rust.rustPlatform.buildRustPackage {
          pname = cargoToml.package.name;
          version = cargoToml.package.version;

          src = self;

          cargoLock.lockFile = ./Cargo.lock;

          # Source paths under the per-build directory are written into the
          # binary as /build.
          preBuild = ''
            export RUSTFLAGS="''${RUSTFLAGS:-} --remap-path-prefix=$NIX_BUILD_TOP=/build"
          '';

          # ffmpeg and ffprobe are run from PATH at runtime and are not added to
          # the package. The Dolby Vision and VMAF features the tool uses depend
          # on how that ffmpeg was built (see README prerequisites).

          meta = with pkgs.lib; {
            description = cargoToml.package.description;
            homepage = cargoToml.package.repository;
            license = licenses.mit;
            mainProgram = cargoToml.package.name;
          };
        };

        devShells.default = pkgs.mkShell {
          buildInputs = [
            rust.cargo
            rust.rustc
            pkgs.rust-analyzer
            rust.rustfmt
            rust.clippy
            pkgs.ffmpeg-full
          ];
        };
      }
    );
}
