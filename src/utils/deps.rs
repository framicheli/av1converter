use crate::error::AppError;
use std::process::Command;

/// Status of required and optional dependencies
#[derive(Debug, Clone)]
pub struct DependencyStatus;

impl DependencyStatus {
    /// Whether everything needed to encode is present. `libvmaf` is not part
    /// of this; it covers quality verification only.
    pub fn check() -> bool {
        check_command("ffmpeg", &["-version"]) && check_command("ffprobe", &["-version"])
    }

    /// Whether this `FFmpeg` build can run VMAF verification.
    pub fn vmaf_available() -> bool {
        check_vmaf_available()
    }

    /// Whether this `FFmpeg` build can encode Opus. Like `libvmaf`, not part
    /// of [`DependencyStatus::check`].
    pub fn libopus_available() -> bool {
        check_encoder_available("libopus")
    }

    /// Whether this `FFmpeg` build has the named encoder, e.g. the video
    /// encoder the configuration selected.
    pub fn encoder_available(ffmpeg_name: &str) -> bool {
        check_encoder_available(ffmpeg_name)
    }

    /// An error when this `FFmpeg` build knows `codec` but cannot decode it.
    /// Passes when the codec is not listed or the list cannot be read, so
    /// `FFmpeg` gives its own answer.
    pub fn require_decoder(codec: &str) -> Result<(), AppError> {
        if can_decode(&codec_table(), codec) == Some(false) {
            return Err(AppError::MissingDecoder {
                codec: codec_display_name(codec),
                command: install_command("ffmpeg", std::env::consts::OS, linux_package_manager()),
            });
        }
        Ok(())
    }
}

/// The output of `ffmpeg -codecs`, empty when `FFmpeg` cannot run.
fn codec_table() -> String {
    Command::new("ffmpeg")
        .args(["-hide_banner", "-codecs"])
        .output()
        .map_or_else(
            |_| String::new(),
            |o| String::from_utf8_lossy(&o.stdout).into_owned(),
        )
}

/// Whether an `ffmpeg -codecs` table has a decoder for `codec`; `None` when it
/// does not list the codec.
fn can_decode(table: &str, codec: &str) -> Option<bool> {
    table.lines().find_map(|line| {
        let mut columns = line.split_whitespace();
        let flags = columns.next()?;
        (columns.next() == Some(codec)).then(|| flags.starts_with('D'))
    })
}

/// The usual name of a codec that ffprobe reports as `codec`.
fn codec_display_name(codec: &str) -> String {
    match codec {
        "hevc" => "HEVC (H.265)".to_string(),
        "h264" => "H.264".to_string(),
        "vc1" => "VC-1".to_string(),
        other => other.to_uppercase(),
    }
}

/// Check if a command is available
fn check_command(cmd: &str, args: &[&str]) -> bool {
    Command::new(cmd)
        .args(args)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Check whether `FFmpeg` was built with a given encoder
fn check_encoder_available(name: &str) -> bool {
    Command::new("ffmpeg")
        .args(["-hide_banner", "-encoders"])
        .output()
        .is_ok_and(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                // The encoder name is the second column, after the capability
                // flags. Descriptions are not matched.
                .any(|l| l.split_whitespace().nth(1) == Some(name))
        })
}

/// Check if VMAF is available in `FFmpeg`
fn check_vmaf_available() -> bool {
    check_filter_available("libvmaf")
}

/// Check whether `FFmpeg` was built with a given filter
fn check_filter_available(name: &str) -> bool {
    Command::new("ffmpeg")
        .args(["-filters"])
        .output()
        .is_ok_and(|o| {
            // The filter name is the second column, after the capability flags.
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .any(|l| l.split_whitespace().nth(1) == Some(name))
        })
}

/// One prerequisite and, when it is missing, how to install it here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DependencyReport {
    /// Stable machine key: `ffmpeg`, `hevc`, `h264`, `vc1` (decoders),
    /// `libsvtav1`, `libvmaf`, `libopus`, `libplacebo` or `makemkv`.
    pub key: &'static str,
    /// Whether the prerequisite is satisfied.
    pub installed: bool,
    /// Command that installs it on this machine, when a one-line install exists.
    pub command: Option<&'static str>,
}

/// Report every prerequisite, each with the install command for this machine.
pub fn dependency_report() -> Vec<DependencyReport> {
    let os = std::env::consts::OS;
    let pm = linux_package_manager();
    let codecs = codec_table();
    let decodes = |codec| can_decode(&codecs, codec) == Some(true);
    [
        ("ffmpeg", DependencyStatus::check()),
        ("hevc", decodes("hevc")),
        ("h264", decodes("h264")),
        ("vc1", decodes("vc1")),
        (
            "libsvtav1",
            DependencyStatus::encoder_available("libsvtav1"),
        ),
        ("libvmaf", DependencyStatus::vmaf_available()),
        ("libopus", DependencyStatus::libopus_available()),
        ("libplacebo", check_filter_available("libplacebo")),
        ("makemkv", check_command("makemkvcon", &["--version"])),
    ]
    .into_iter()
    .map(|(key, installed)| DependencyReport {
        key,
        installed,
        command: install_command(key, os, pm),
    })
    .collect()
}

/// Which Linux package manager is available, as the `pm` argument of
/// [`install_command`]: `Some("apt")`, `Some("dnf")`, `Some("pacman")` or
/// `None` for anything else.
fn linux_package_manager() -> Option<&'static str> {
    if std::env::consts::OS != "linux" {
        return None;
    }
    ["apt", "dnf", "pacman"]
        .into_iter()
        .find(|pm| check_command(pm, &["--version"]))
}

/// Install command for prerequisite `key` on `os` (a `std::env::consts::OS`
/// value) with Linux package manager `pm`. `None` means there is no one-line
/// install on that platform.
fn install_command(key: &str, os: &str, pm: Option<&str>) -> Option<&'static str> {
    let ffmpeg_pkg = match (os, pm) {
        ("linux", Some("apt")) => "sudo apt install ffmpeg",
        // Fedora's own `ffmpeg-free` lacks decoders; the full build is in
        // RPM Fusion's free repository and replaces it.
        ("linux", Some("dnf")) => {
            "sudo dnf install https://mirrors.rpmfusion.org/free/fedora/rpmfusion-free-release-$(rpm -E %fedora).noarch.rpm && sudo dnf install ffmpeg --allowerasing"
        }
        ("linux", Some("pacman")) => "sudo pacman -S ffmpeg",
        ("macos", _) => "brew install ffmpeg",
        ("windows", _) => "winget install Gyan.FFmpeg",
        _ => return None,
    };
    match key {
        // Every FFmpeg feature ships in the platform's one ffmpeg package,
        // except libplacebo in Homebrew builds.
        "libplacebo" if os == "macos" => None,
        "ffmpeg" | "hevc" | "h264" | "vc1" | "libsvtav1" | "libvmaf" | "libopus" | "libplacebo" => {
            Some(ffmpeg_pkg)
        }
        "makemkv" => match (os, pm) {
            ("macos", _) => Some("brew install --cask makemkv"),
            ("windows", _) => Some("winget install GuinpinSoft.MakeMKV"),
            ("linux", Some("pacman")) => Some("yay -S makemkv"),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{can_decode, codec_display_name, dependency_report, install_command};

    /// Rows from Fedora's `ffmpeg-free`, which encodes HEVC but cannot decode it.
    const CODECS: &str = "\
 D..... = Decoding supported
 DEV.LS h264                 H.264 / AVC (decoders: libopenh264) (encoders: h264_qsv)
 .EV.LS hevc                 H.265 / HEVC (encoders: hevc_amf hevc_nvenc)
 ..V.L. vc1                  SMPTE VC-1
 D.V.L. vp6                  On2 VP6";

    #[test]
    fn an_encoder_alone_does_not_count_as_a_decoder() {
        assert_eq!(can_decode(CODECS, "h264"), Some(true));
        assert_eq!(can_decode(CODECS, "vp6"), Some(true));
        assert_eq!(can_decode(CODECS, "hevc"), Some(false));
        assert_eq!(can_decode(CODECS, "vc1"), Some(false));
    }

    #[test]
    fn an_unlisted_codec_or_unreadable_table_is_unknown_not_missing() {
        assert_eq!(can_decode(CODECS, "vc1image"), None);
        assert_eq!(can_decode("", "hevc"), None);
    }

    #[test]
    fn codecs_are_named_as_users_know_them() {
        assert_eq!(codec_display_name("hevc"), "HEVC (H.265)");
        assert_eq!(codec_display_name("h264"), "H.264");
        assert_eq!(codec_display_name("vc1"), "VC-1");
        assert_eq!(codec_display_name("vvc"), "VVC");
    }

    #[test]
    fn a_missing_decoder_on_fedora_is_fixed_from_rpm_fusion() {
        for key in ["ffmpeg", "hevc", "h264", "vc1"] {
            let command = install_command(key, "linux", Some("dnf")).unwrap();
            assert!(command.contains("rpmfusion-free-release"), "{command}");
            assert!(
                command.ends_with("dnf install ffmpeg --allowerasing"),
                "{command}"
            );
        }
    }

    #[test]
    fn every_prerequisite_is_reported_once() {
        let report = dependency_report();
        let mut keys: Vec<&str> = report.iter().map(|d| d.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), report.len());
        assert_eq!(
            keys,
            [
                "ffmpeg",
                "h264",
                "hevc",
                "libopus",
                "libplacebo",
                "libsvtav1",
                "libvmaf",
                "makemkv",
                "vc1"
            ]
        );
    }

    #[test]
    fn ffmpeg_has_an_install_command_on_every_supported_platform() {
        for (os, pm) in [
            ("linux", Some("apt")),
            ("linux", Some("dnf")),
            ("linux", Some("pacman")),
            ("macos", None),
            ("windows", None),
        ] {
            assert!(install_command("ffmpeg", os, pm).is_some(), "{os} {pm:?}");
        }
    }

    #[test]
    fn libplacebo_has_no_homebrew_install() {
        assert_eq!(install_command("libplacebo", "macos", None), None);
        assert!(install_command("libplacebo", "linux", Some("apt")).is_some());
    }

    #[test]
    fn makemkv_command_is_platform_specific() {
        assert!(install_command("makemkv", "macos", None).is_some());
        assert!(install_command("makemkv", "windows", None).is_some());
        assert_eq!(install_command("makemkv", "linux", Some("apt")), None);
    }

    #[test]
    fn unknown_platform_has_no_command() {
        assert_eq!(install_command("ffmpeg", "freebsd", None), None);
    }
}
