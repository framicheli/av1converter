use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use crate::analyzer::{HdrType, VideoMetadata};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Encoder {
    /// NVIDIA NVENC
    Nvenc,
    /// Intel Quick Sync Video (Arc GPUs)
    Qsv,
    /// AMD AMF
    Amf,
    /// SVT-AV1 software encoder
    #[default]
    SvtAv1,
    /// `VVenC` software encoder, which writes H.266
    Vvenc,
    SvtAv2,
}

/// The video codec a job is encoded to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VideoCodec {
    #[default]
    Av1,
    Vvc,
    Av2,
}

impl VideoCodec {
    /// Whether every job needs its own confirmation of this codec.
    pub const fn is_experimental(self) -> bool {
        !matches!(self, Self::Av1)
    }

    /// Whether a source may be deleted after an encode to this codec, given
    /// the setting. Further checks decide each file.
    pub const fn allows_deletion(self, requested: bool) -> bool {
        requested && !self.is_experimental()
    }

    /// Whether an output in this codec can be decoded and scored.
    pub const fn can_verify(self) -> bool {
        !matches!(self, Self::Av2)
    }

    /// Whether this codec takes the job. The experimental ones encode no disc
    /// titles and never remux. H.266 takes HDR, and the Dolby Vision profiles
    /// proven to convert: 5, 8.1 and 8.4. AV2 takes only SDR.
    pub fn accepts_source(self, source: &VideoMetadata, temporary: bool, remux: bool) -> bool {
        let picture = match self {
            Self::Av1 => return true,
            Self::Vvc => {
                source.hdr_type != HdrType::DolbyVision
                    || matches!(
                        (source.dv_profile, source.dv_bl_compat),
                        (Some(5), _) | (Some(8), Some(1 | 4))
                    )
            }
            Self::Av2 => source.hdr_type == HdrType::Sdr && !source.hdr10_plus,
        };
        picture && !temporary && !remux
    }

    /// The name shown to users.
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Av1 => "AV1",
            Self::Vvc => "H.266 / VVC",
            Self::Av2 => "AV2",
        }
    }

    pub fn label(self, lang: crate::i18n::Language) -> &'static str {
        if self == Self::Av2 {
            crate::i18n::t(lang, crate::i18n::Msg::EncoderSvtAv2)
        } else {
            self.display_name()
        }
    }

    pub const fn source_error(self) -> crate::i18n::Msg {
        if matches!(self, Self::Av2) {
            crate::i18n::Msg::ErrAv2Source
        } else {
            crate::i18n::Msg::ErrExperimentalSource
        }
    }

    /// The output suffix used in place of the default one.
    pub const fn default_suffix(self) -> &'static str {
        match self {
            Self::Av1 => "_av1",
            Self::Vvc => "_vvc",
            Self::Av2 => "_av2",
        }
    }
}

impl Encoder {
    /// Every encoder, in the order the settings list them.
    pub const ALL: [Self; 6] = [
        Self::SvtAv1,
        Self::Nvenc,
        Self::Qsv,
        Self::Amf,
        Self::Vvenc,
        Self::SvtAv2,
    ];

    /// The codec this encoder writes.
    pub const fn codec(self) -> VideoCodec {
        match self {
            Self::Nvenc | Self::Qsv | Self::Amf | Self::SvtAv1 => VideoCodec::Av1,
            Self::Vvenc => VideoCodec::Vvc,
            Self::SvtAv2 => VideoCodec::Av2,
        }
    }

    pub fn ffmpeg_name(self) -> &'static str {
        match self {
            Encoder::Nvenc => "av1_nvenc",
            Encoder::Qsv => "av1_qsv",
            Encoder::Amf => "av1_amf",
            Encoder::SvtAv1 => "libsvtav1",
            Encoder::Vvenc => "libvvenc",
            Encoder::SvtAv2 => "libsvtav2",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Encoder::Nvenc => "NVENC (NVIDIA)",
            Encoder::Qsv => "Quick Sync (Intel)",
            Encoder::Amf => "AMF (AMD)",
            Encoder::SvtAv1 => "SVT-AV1 (Software)",
            Encoder::SvtAv2 => "AV2 (Experimental)",
            Encoder::Vvenc => "H.266 / VVC (Experimental)",
        }
    }

    /// Display name in the active language. The labels of the
    /// software encoders carry a translated word; the others are brand names.
    pub fn display_name_in(self, lang: crate::i18n::Language) -> String {
        match self {
            Encoder::SvtAv1 => crate::i18n::t(lang, crate::i18n::Msg::EncoderSvtAv1).to_string(),
            Encoder::Vvenc => crate::i18n::t(lang, crate::i18n::Msg::EncoderVvenc).to_string(),
            Encoder::SvtAv2 => crate::i18n::t(lang, crate::i18n::Msg::EncoderSvtAv2).to_string(),
            other => other.display_name().to_string(),
        }
    }

    /// Maximum RF/CRF quality value for this encoder
    pub const fn max_quality(self) -> u8 {
        match self {
            Self::SvtAv1 | Self::Vvenc => 63,
            Self::SvtAv2 => 255,
            Self::Nvenc | Self::Qsv | Self::Amf => 51,
        }
    }
}

impl std::fmt::Display for Encoder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", (*self).display_name())
    }
}

/// Longest a test encode may run before its encoder counts as unavailable.
const PROBE_TIMEOUT: Duration = Duration::from_secs(10);

/// Detect available AV1 encoder
///
/// Priority: the first hardware encoder that encodes a test frame, else SVT-AV1.
pub fn detect_encoder() -> Encoder {
    [Encoder::Nvenc, Encoder::Qsv, Encoder::Amf]
        .into_iter()
        .find(|encoder| encodes_a_frame(encoder.ffmpeg_name()))
        .unwrap_or(Encoder::SvtAv1)
}

/// Whether `FFmpeg` encodes one frame with the named encoder on this machine
/// within [`PROBE_TIMEOUT`].
fn encodes_a_frame(name: &str) -> bool {
    let mut command = Command::new("ffmpeg");
    command.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=black:size=256x256:duration=0.1",
        "-frames:v",
        "1",
        "-c:v",
        name,
        "-f",
        "null",
        "-",
    ]);
    let deadline = Instant::now() + PROBE_TIMEOUT;
    finish_by(&mut command, deadline, &AtomicBool::new(false)).is_ok()
}

/// Why a probe command did not finish successfully.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stopped {
    Failed,
    TimedOut,
    Cancelled,
}

/// Run `command` and return the little it prints, killing it at `deadline` or
/// on `cancel`.
fn finish_by(
    command: &mut Command,
    deadline: Instant,
    cancel: &AtomicBool,
) -> Result<Vec<u8>, Stopped> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let Ok((mut child, _child)) = crate::utils::child::spawn(command) else {
        return Err(Stopped::Failed);
    };
    loop {
        let stopped = match child.try_wait() {
            Ok(Some(status)) if status.success() => {
                let mut printed = Vec::new();
                if let Some(mut stdout) = child.stdout.take() {
                    let _ = stdout.read_to_end(&mut printed);
                }
                return Ok(printed);
            }
            Ok(Some(_)) => return Err(Stopped::Failed),
            Ok(None) if cancel.load(Ordering::Acquire) => Stopped::Cancelled,
            Ok(None) if Instant::now() >= deadline => Stopped::TimedOut,
            Ok(None) => {
                std::thread::sleep(Duration::from_millis(50));
                continue;
            }
            Err(_) => Stopped::Failed,
        };
        crate::utils::child::kill_and_wait(&mut child);
        return Err(stopped);
    }
}

/// What a sample encode to an experimental codec showed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProbeStatus {
    /// Not known yet.
    #[default]
    Checking,
    /// This `FFmpeg` build does not list the encoder.
    MissingEncoder,
    EncodeFailed,
    /// The encoder finished but wrote something else than asked for.
    InvalidOutput,
    /// The output cannot be decoded, so it could not be scored.
    DecodeFailed,
    TimedOut,
    Available,
}

impl ProbeStatus {
    /// Why the output is not available, `None` when it is.
    pub const fn problem(self) -> Option<crate::i18n::Msg> {
        use crate::i18n::Msg;
        match self {
            Self::Available => None,
            Self::Checking => Some(Msg::ProbeChecking),
            Self::MissingEncoder => Some(Msg::ProbeMissingEncoder),
            Self::DecodeFailed => Some(Msg::ProbeDecodeFailed),
            Self::EncodeFailed | Self::InvalidOutput | Self::TimedOut => Some(Msg::ProbeFailed),
        }
    }
}

/// Which experimental outputs the daemon's `FFmpeg` produces, as probed once
/// at startup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CodecSupport {
    pub vvc_mkv: ProbeStatus,
    pub vvc_mp4: ProbeStatus,
    #[serde(default)]
    pub av2_mp4: ProbeStatus,
}

impl CodecSupport {
    /// The experimental outputs there are: codec and container.
    pub const OUTPUTS: [(VideoCodec, &'static str); 3] = [
        (VideoCodec::Vvc, "mkv"),
        (VideoCodec::Vvc, "mp4"),
        (VideoCodec::Av2, "mp4"),
    ];

    fn slot(&mut self, codec: VideoCodec, container: &str) -> Option<&mut ProbeStatus> {
        match (codec, container) {
            (VideoCodec::Vvc, "mkv") => Some(&mut self.vvc_mkv),
            (VideoCodec::Vvc, "mp4") => Some(&mut self.vvc_mp4),
            (VideoCodec::Av2, "mp4") => Some(&mut self.av2_mp4),
            _ => None,
        }
    }

    pub fn set(&mut self, codec: VideoCodec, container: &str, status: ProbeStatus) {
        if let Some(slot) = self.slot(codec, container) {
            *slot = status;
        }
    }

    /// The status of `codec` in `container`. AV1 is not probed here, and an
    /// output that does not exist is never available.
    pub fn status(mut self, codec: VideoCodec, container: &str) -> ProbeStatus {
        if codec == VideoCodec::Av1 {
            return ProbeStatus::Available;
        }
        self.slot(codec, container)
            .map_or(ProbeStatus::InvalidOutput, |status| *status)
    }
}

/// Encode a four-frame sample to `codec` in `container` and check the result.
/// A cancelled probe stays [`ProbeStatus::Checking`].
pub fn probe_output(codec: VideoCodec, container: &str, cancel: &AtomicBool) -> ProbeStatus {
    static PROBES: AtomicUsize = AtomicUsize::new(0);
    let id = PROBES.fetch_add(1, Ordering::Relaxed);
    let Ok(sample) = crate::utils::scratch_path(&format!(
        "av1c_probe_{}_{id}.{container}",
        std::process::id()
    )) else {
        return ProbeStatus::EncodeFailed;
    };
    let tools = [Path::new("ffmpeg"), Path::new("ffprobe")];
    let status = probe_sample(tools, codec, &sample, PROBE_TIMEOUT, cancel);
    let _ = std::fs::remove_file(&sample);
    status
}

/// [`probe_output`] with the given `ffmpeg` and `ffprobe`, writing `sample`.
fn probe_sample(
    [ffmpeg, ffprobe]: [&Path; 2],
    codec: VideoCodec,
    sample: &Path,
    timeout: Duration,
    cancel: &AtomicBool,
) -> ProbeStatus {
    let encoder: &[&str] = match codec {
        VideoCodec::Av1 => return ProbeStatus::Available,
        VideoCodec::Vvc => &[
            "-c:v",
            "libvvenc",
            "-pix_fmt",
            "yuv420p10le",
            "-qp",
            "32",
            "-preset",
            "2",
        ],
        VideoCodec::Av2 => &[
            "-c:v",
            "libsvtav2",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-f",
            "mp4",
        ],
    };
    let deadline = Instant::now() + timeout;
    let run = |command: &mut Command, failure| {
        finish_by(command, deadline, cancel).map_err(|stopped| match stopped {
            Stopped::Failed => failure,
            Stopped::TimedOut => ProbeStatus::TimedOut,
            Stopped::Cancelled => ProbeStatus::Checking,
        })
    };
    let check = || {
        let mut encode = Command::new(ffmpeg);
        encode.args(["-nostdin", "-y", "-v", "error", "-f", "lavfi", "-i"]);
        if codec == VideoCodec::Av2 {
            encode
                .args([
                    "testsrc2=size=320x240:rate=24:duration=0.1666",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=duration=0.1666",
                ])
                .args(av2_options());
        } else {
            encode.args(["testsrc2=size=320x240:rate=24", "-frames:v", "4"]);
        }
        run(encode.args(encoder).arg(sample), ProbeStatus::EncodeFailed)?;
        if codec == VideoCodec::Av2 {
            let written = run(
                Command::new(ffprobe)
                    .args([
                        "-v",
                        "error",
                        "-count_frames",
                        "-show_entries",
                        "stream=codec_name,nb_read_frames:format=format_name",
                        "-of",
                        "csv=p=0",
                    ])
                    .arg(sample),
                ProbeStatus::InvalidOutput,
            )?;
            if !av2_probe_matches(&written) {
                return Err(ProbeStatus::InvalidOutput);
            }
            return run(
                Command::new(ffmpeg)
                    .args(["-nostdin", "-v", "error", "-xerror", "-i"])
                    .arg(sample)
                    .args(["-map", "0:V:0", "-map", "0:a:0", "-f", "null", "-"]),
                ProbeStatus::DecodeFailed,
            )
            .map(|_| ());
        }
        let written = run(
            Command::new(ffprobe)
                .args(["-v", "error", "-select_streams", "V:0"])
                .args(["-show_entries", "stream=codec_name", "-of", "csv=p=0"])
                .arg(sample),
            ProbeStatus::InvalidOutput,
        )?;
        if written.trim_ascii() != b"vvc" {
            return Err(ProbeStatus::InvalidOutput);
        }
        run(
            Command::new(ffmpeg)
                .args(["-nostdin", "-v", "error", "-xerror", "-i"])
                .arg(sample)
                .args(["-map", "0:V:0", "-f", "null", "-"]),
            ProbeStatus::DecodeFailed,
        )
        .map(|_| ())
    };
    check().err().unwrap_or(ProbeStatus::Available)
}

fn av2_probe_matches(written: &[u8]) -> bool {
    let Ok(report) = std::str::from_utf8(written) else {
        return false;
    };
    let mut rows = report.lines();
    rows.next() == Some("av2,4")
        && rows
            .next()
            .and_then(|row| row.strip_prefix("aac,")?.parse::<u32>().ok())
            .is_some_and(|count| count > 0)
        && rows
            .next()
            .is_some_and(|row| row.trim_matches('"').split(',').any(|name| name == "mp4"))
}

pub const AV2_CRF: u8 = 120;

/// Low delay preserves a timestamp for each displayed picture.
pub fn av2_options() -> Vec<String> {
    vec![
        "-crf".into(),
        AV2_CRF.to_string(),
        "-preset".into(),
        "5".into(),
        "-svtav2-params".into(),
        "pred-struct=1:keyint=32".into(),
        "-enc_time_base:v".into(),
        "demux".into(),
    ]
}

#[cfg(test)]
mod tests {
    use super::{ProbeStatus, VideoCodec, encodes_a_frame};
    #[cfg(unix)]
    use super::{probe_output, probe_sample};
    use crate::analyzer::{HdrType, VideoMetadata};

    /// What the fake tools write, print or do instead of finishing.
    #[cfg(unix)]
    fn fake_probe(
        name: &str,
        codec: VideoCodec,
        [encode, identify, decode]: [&str; 3],
        timeout: std::time::Duration,
        cancelled: bool,
    ) -> ProbeStatus {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("av1c_probe_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let tool = |file: &str, body: String| {
            let path = dir.join(file);
            std::fs::write(
                &path,
                format!("#!/bin/sh\n[ \"$1\" = ready ] && exit\n{body}\n"),
            )
            .unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
            // Busy while a child forked by another test holds it open.
            while let Err(e) = std::process::Command::new(&path).arg("ready").status() {
                assert_eq!(e.kind(), std::io::ErrorKind::ExecutableFileBusy);
                std::thread::yield_now();
            }
            path
        };
        // Only the encode reads the generated test picture.
        let ffmpeg = tool(
            "ffmpeg",
            format!(
                "for out; do :; done\ncase \"$*\" in *testsrc2*) {encode};; *) {decode};; esac"
            ),
        );
        let ffprobe = tool("ffprobe", identify.to_string());
        let status = probe_sample(
            [&ffmpeg, &ffprobe],
            codec,
            &dir.join("sample"),
            timeout,
            &std::sync::atomic::AtomicBool::new(cancelled),
        );
        let _ = std::fs::remove_dir_all(&dir);
        status
    }

    #[test]
    fn av2_old_snapshot_cannot_enable_movies() {
        let old =
            serde_json::json!({"vvc_mkv":"available","vvc_mp4":"available","av2_ivf":"available"});
        let support: super::CodecSupport = serde_json::from_value(old).unwrap();
        assert_eq!(
            support.status(VideoCodec::Av2, "mp4"),
            ProbeStatus::Checking
        );
        assert_eq!(
            support.status(VideoCodec::Av2, "ivf"),
            ProbeStatus::InvalidOutput
        );
    }

    #[test]
    #[cfg(unix)]
    fn codec_probe_names_the_step_that_failed() {
        let long = std::time::Duration::from_secs(60);
        let movie = "printf 'av2,4\naac,8\nmov,mp4,m4a,3gp,3g2,mj2\n'";
        let (vvc, av2) = (VideoCodec::Vvc, VideoCodec::Av2);
        for (name, codec, steps, expected) in [
            ("ok", vvc, [":", "echo vvc", ":"], ProbeStatus::Available),
            (
                "encode",
                vvc,
                ["exit 1", "echo vvc", ":"],
                ProbeStatus::EncodeFailed,
            ),
            (
                "codec",
                vvc,
                [":", "echo hevc", ":"],
                ProbeStatus::InvalidOutput,
            ),
            (
                "probe",
                vvc,
                [":", "exit 1", ":"],
                ProbeStatus::InvalidOutput,
            ),
            (
                "decode",
                vvc,
                [":", "echo vvc", "exit 1"],
                ProbeStatus::DecodeFailed,
            ),
            ("movie", av2, [":", movie, ":"], ProbeStatus::Available),
            (
                "missing_audio",
                av2,
                [":", "echo av2,4", ":"],
                ProbeStatus::InvalidOutput,
            ),
            (
                "av1",
                av2,
                [":", "echo av1,4", ":"],
                ProbeStatus::InvalidOutput,
            ),
            (
                "bad_audio",
                av2,
                [":", movie, "exit 1"],
                ProbeStatus::DecodeFailed,
            ),
        ] {
            assert_eq!(
                fake_probe(name, codec, steps, long, false),
                expected,
                "{name}"
            );
        }
    }

    #[test]
    #[cfg(unix)]
    fn codec_probe_stops_a_tool_that_hangs() {
        let hangs = "sleep 600";
        let short = std::time::Duration::from_millis(300);
        for (name, steps) in [
            ("hang_encode", [hangs, ":", ":"]),
            ("hang_identify", [":", hangs, ":"]),
            ("hang_decode", [":", "echo vvc", hangs]),
        ] {
            let status = fake_probe(name, VideoCodec::Vvc, steps, short, false);
            assert_eq!(status, ProbeStatus::TimedOut, "{name}");
        }
        let long = std::time::Duration::from_secs(60);
        let status = fake_probe("cancel", VideoCodec::Vvc, [hangs, ":", ":"], long, true);
        assert_eq!(status, ProbeStatus::Checking);
    }

    #[test]
    #[cfg(unix)]
    fn codec_probe_agrees_with_this_ffmpeg_and_leaves_no_sample() {
        let never = std::sync::atomic::AtomicBool::new(false);
        for (codec, container) in super::CodecSupport::OUTPUTS {
            let encoder = match codec {
                VideoCodec::Av1 => continue,
                VideoCodec::Vvc => "libvvenc",
                VideoCodec::Av2 => "libsvtav2",
            };
            let status = probe_output(codec, container, &never);
            if codec == VideoCodec::Av2
                && crate::utils::DependencyStatus::encoder_available(encoder)
                && crate::utils::DependencyStatus::require_decoder("av2").is_err()
            {
                assert!(matches!(
                    status,
                    ProbeStatus::EncodeFailed
                        | ProbeStatus::InvalidOutput
                        | ProbeStatus::DecodeFailed
                ));
            } else if crate::utils::DependencyStatus::encoder_available(encoder) {
                assert_eq!(status, ProbeStatus::Available, "{codec:?} in {container}");
            } else {
                assert_eq!(
                    status,
                    ProbeStatus::EncodeFailed,
                    "{codec:?} in {container}"
                );
            }
        }
        let leftovers =
            std::fs::read_dir(crate::utils::scratch_path("x").unwrap().parent().unwrap())
                .unwrap()
                .flatten()
                .filter(|entry| {
                    entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with("av1c_probe_")
                })
                .count();
        assert_eq!(leftovers, 0);
    }

    #[test]
    fn codec_safety_rejects_unsafe_sources() {
        let source = |hdr_type, hdr10_plus| VideoMetadata {
            width: 1920,
            height: 1080,
            hdr_type,
            dv_profile: None,
            dv_bl_compat: None,
            hdr10_static: None,
            hdr10_plus,
            codec_name: "hevc".to_string(),
            frame_rate_num: 24,
            frame_rate_den: 1,
            duration_secs: 60.0,
        };
        let sdr = source(HdrType::Sdr, false);
        for codec in [VideoCodec::Vvc, VideoCodec::Av2] {
            assert!(codec.accepts_source(&sdr, false, false));
            assert!(!codec.accepts_source(&sdr, true, false));
            assert!(!codec.accepts_source(&sdr, false, true));
            for (hdr, plus) in [
                (HdrType::Pq, false),
                (HdrType::Pq, true),
                (HdrType::Hlg, false),
            ] {
                let hdr = source(hdr, plus);
                let accepted = codec == VideoCodec::Vvc;
                assert_eq!(codec.accepts_source(&hdr, false, false), accepted);
                assert!(!codec.accepts_source(&hdr, true, false));
                assert!(!codec.accepts_source(&hdr, false, true));
            }
            for (profile, compat, convertible) in [
                (Some(5), Some(0), true),
                (Some(8), Some(1), true),
                (Some(8), Some(4), true),
                (Some(8), Some(2), false),
                (Some(8), None, false),
                (Some(7), Some(6), false),
                (Some(4), Some(2), false),
                (None, None, false),
            ] {
                let mut dolby = source(HdrType::DolbyVision, true);
                (dolby.dv_profile, dolby.dv_bl_compat) = (profile, compat);
                let accepted = codec == VideoCodec::Vvc && convertible;
                assert_eq!(codec.accepts_source(&dolby, false, false), accepted);
                assert!(!codec.accepts_source(&dolby, true, false));
                assert!(!codec.accepts_source(&dolby, false, true));
            }
            assert!(!codec.allows_deletion(true));
        }
        let dolby = source(HdrType::DolbyVision, true);
        assert!(VideoCodec::Av1.accepts_source(&dolby, true, true));
        assert!(VideoCodec::Av1.allows_deletion(true));
        assert!(!VideoCodec::Av1.allows_deletion(false));
    }

    #[test]
    fn an_encoder_ffmpeg_cannot_run_is_not_detected() {
        assert!(!encodes_a_frame("av1_no_such_encoder"));
    }
}
