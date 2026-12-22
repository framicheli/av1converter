use crate::analyzer::classifier::is_av1_codec;
use crate::analyzer::metadata::{Hdr10StaticMetadata, HdrType, VideoMetadata};
use crate::error::AppError;
use crate::tracks::{AudioTrack, SubtitleTrack};
use crate::utils::DependencyStatus;
use serde::Deserialize;
use serde_json::Value;
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const FFPROBE_TIMEOUT: Duration = Duration::from_mins(2);
const FFPROBE_STDOUT_LIMIT: u64 = 16 * 1024 * 1024;
const FFPROBE_STDERR_LIMIT: u64 = 4 * 1024 * 1024;

/// Full analysis result with all tracks
#[derive(Debug)]
pub struct AnalysisResult {
    pub metadata: VideoMetadata,
    pub audio_tracks: Vec<AudioTrack>,
    pub subtitle_tracks: Vec<SubtitleTrack>,
    pub source_identity: crate::queue::SourceIdentity,
}

/// Analyze a video file using ffprobe
pub fn analyze(input_path: &str, cancel: &AtomicBool) -> Result<AnalysisResult, AppError> {
    let source_identity = crate::queue::SourceIdentity::from_path(input_path)
        .map_err(|e| AppError::Analysis(format!("Could not inspect source: {e}")))?;
    let metadata = analyze_video_stream(input_path, cancel)?;
    let (audio_tracks, mut subtitle_tracks) = analyze_tracks(input_path, cancel)?;
    let sidecars = sidecar_subtitles(
        std::path::Path::new(input_path),
        subtitle_tracks.len(),
        cancel,
    );
    subtitle_tracks.extend(sidecars);
    if !source_identity.matches_path(input_path) {
        return Err(AppError::Analysis(
            "Source changed while it was being analyzed; add it again".to_string(),
        ));
    }

    Ok(AnalysisResult {
        metadata,
        audio_tracks,
        subtitle_tracks,
        source_identity,
    })
}

/// Duration of the first video stream of the file as it stands on disk, from
/// the stream, its `DURATION` tag, or the container. `None` when ffprobe
/// cannot say.
pub fn probe_duration_secs(path: &str, cancel: &AtomicBool) -> Option<f64> {
    let args = [
        "-v",
        "error",
        "-select_streams",
        "V:0",
        "-show_entries",
        "stream=width,height,duration:stream_tags=DURATION:format=duration",
        "-of",
        "json",
        path,
    ];

    let output = run_ffprobe(&args, cancel).ok()?;
    let data: FfprobeOutput = serde_json::from_str(&output).ok()?;
    let stream = data.streams.into_iter().next()?;
    let secs = video_duration_secs(&stream, data.format.as_ref());
    (secs > 0.0).then_some(secs)
}

/// Analyze the primary video stream
fn analyze_video_stream(input_path: &str, cancel: &AtomicBool) -> Result<VideoMetadata, AppError> {
    let args = [
        "-v",
        "error",
        "-select_streams",
        "V:0",
        "-show_entries",
        "stream=width,height,pix_fmt,color_primaries,color_transfer,color_space,codec_name,r_frame_rate,avg_frame_rate,bit_rate,duration:stream_tags=DURATION:stream_side_data_list:format=duration,bit_rate",
        "-of",
        "json",
        input_path,
    ];

    let output = run_ffprobe(&args, cancel)?;
    let data: FfprobeOutput = serde_json::from_str(&output)
        .map_err(|e| AppError::Analysis(format!("Failed to parse ffprobe output: {e}")))?;

    let stream = data
        .streams
        .into_iter()
        .next()
        .ok_or(AppError::NoVideoStream)?;

    // AV1 is copied by default and needs no decoder.
    if let Some(codec) = stream.codec_name.as_deref().filter(|c| !is_av1_codec(c)) {
        DependencyStatus::require_decoder(codec)?;
    }

    // Check for Dolby Vision by inspecting the side_data_type field
    let dovi_entry = stream.side_data_list.as_ref().and_then(|list| {
        list.iter().find(|v| {
            v.get("side_data_type")
                .and_then(|t| t.as_str())
                .is_some_and(|t| {
                    t.eq_ignore_ascii_case("DOVI configuration record")
                        || t.contains("Dolby Vision")
                })
        })
    });
    let dv_profile = dovi_entry.and_then(|v| dovi_u8(v, "dv_profile"));
    let dv_bl_compat = dovi_entry.and_then(|v| dovi_u8(v, "dv_bl_signal_compatibility_id"));

    let hdr_type = hdr_type_of(
        dovi_entry.is_some(),
        dv_profile,
        stream.color_transfer.as_deref(),
    )?;

    // HDR10 static metadata: prefer container/stream-level side data, else
    // the first frame's. HDR10+ is read from the first frame of PQ/DV sources.
    let mut hdr10_static = stream
        .side_data_list
        .as_deref()
        .and_then(parse_hdr10_static);
    let mut hdr10_plus = stream.side_data_list.as_deref().is_some_and(has_hdr10_plus);
    if matches!(hdr_type, HdrType::Pq | HdrType::DolbyVision) {
        let frame = probe_first_frame_hdr(input_path, cancel)?;
        hdr10_static = hdr10_static.or(frame.hdr10_static);
        hdr10_plus |= frame.hdr10_plus;
    }

    // Parse frame rate. `avg_frame_rate` carries the playback rate;
    // `r_frame_rate` reports the field rate for interlaced streams and the
    // timebase ceiling for variable-frame-rate streams, and stands in only
    // when the average is absent or zero.
    let (frame_rate_num, frame_rate_den) = frame_rate_of(
        stream.avg_frame_rate.as_deref(),
        stream.r_frame_rate.as_deref(),
    );

    let duration_secs = video_duration_secs(&stream, data.format.as_ref());

    Ok(VideoMetadata {
        width: stream.width,
        height: stream.height,
        hdr_type,
        dv_profile,
        dv_bl_compat,
        hdr10_static,
        hdr10_plus,
        codec_name: stream.codec_name.unwrap_or_else(|| "unknown".to_string()),
        frame_rate_num,
        frame_rate_den,
        duration_secs,
    })
}

/// Read a small integer field from a DOVI configuration record.
fn dovi_u8(entry: &Value, key: &str) -> Option<u8> {
    let value = entry.get(key)?;
    if let Some(n) = value.as_u64() {
        return u8::try_from(n).ok();
    }
    value.as_str().and_then(|s| s.trim().parse::<u8>().ok())
}

/// Parse an ffprobe rational like `"35400/50000"` (or a plain number) to f64.
fn parse_rational(v: &Value) -> Option<f64> {
    if let Some(n) = v.as_f64() {
        return Some(n);
    }
    let s = v.as_str()?;
    if let Some((num, den)) = s.split_once('/') {
        let num = num.trim().parse::<f64>().ok()?;
        let den = den.trim().parse::<f64>().ok()?;
        if den != 0.0 {
            return Some(num / den);
        }
        return None;
    }
    s.trim().parse::<f64>().ok()
}

/// Extract HDR10 static metadata from a ffprobe `side_data_list`, if present.
fn parse_hdr10_static(side_data: &[Value]) -> Option<Hdr10StaticMetadata> {
    let mastering = side_data.iter().find(|v| {
        v.get("side_data_type")
            .and_then(|t| t.as_str())
            .is_some_and(|t| t.eq_ignore_ascii_case("Mastering display metadata"))
    })?;

    let coord = |key: &str| mastering.get(key).and_then(parse_rational);
    let red = (coord("red_x")?, coord("red_y")?);
    let green = (coord("green_x")?, coord("green_y")?);
    let blue = (coord("blue_x")?, coord("blue_y")?);
    let white_point = (coord("white_point_x")?, coord("white_point_y")?);
    let max_luminance = coord("max_luminance")?;
    let min_luminance = coord("min_luminance")?;

    let cll = side_data.iter().find(|v| {
        v.get("side_data_type")
            .and_then(|t| t.as_str())
            .is_some_and(|t| t.eq_ignore_ascii_case("Content light level metadata"))
    });
    let cll_val = |key: &str| {
        cll.and_then(|v| v.get(key))
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok())
            .unwrap_or(0)
    };

    Some(Hdr10StaticMetadata {
        red,
        green,
        blue,
        white_point,
        max_luminance,
        min_luminance,
        max_cll: cll_val("max_content"),
        max_fall: cll_val("max_average"),
    })
}

/// Whether a ffprobe `side_data_list` holds HDR10+ dynamic metadata
/// (SMPTE ST 2094-40).
fn has_hdr10_plus(side_data: &[Value]) -> bool {
    side_data.iter().any(|v| {
        v.get("side_data_type")
            .and_then(Value::as_str)
            .is_some_and(|t| t.contains("SMPTE2094-40") || t.contains("HDR10+"))
    })
}

/// HDR metadata carried on the first video frame.
#[derive(Debug, Default, PartialEq)]
struct FrameHdr {
    hdr10_static: Option<Hdr10StaticMetadata>,
    hdr10_plus: bool,
}

/// HDR metadata of the first frame in a ffprobe `-show_frames` JSON output.
fn parse_frame_hdr(output: &str) -> Result<FrameHdr, AppError> {
    let data: FramesOutput = serde_json::from_str(output)
        .map_err(|e| AppError::Analysis(format!("Failed to parse ffprobe frame output: {e}")))?;
    let side_data: Vec<&[Value]> = data
        .frames
        .iter()
        .filter_map(|f| f.side_data_list.as_deref())
        .collect();
    Ok(FrameHdr {
        hdr10_static: side_data.iter().copied().find_map(parse_hdr10_static),
        hdr10_plus: side_data.iter().copied().any(has_hdr10_plus),
    })
}

/// Probe the first video frame for SEI-carried HDR10 static metadata and
/// HDR10+ dynamic metadata.
fn probe_first_frame_hdr(input_path: &str, cancel: &AtomicBool) -> Result<FrameHdr, AppError> {
    let args = [
        "-v",
        "error",
        "-select_streams",
        "V:0",
        "-read_intervals",
        "%+#1",
        "-show_entries",
        "frame_side_data_list",
        "-of",
        "json",
        input_path,
    ];

    let output = run_ffprobe(&args, cancel)?;
    parse_frame_hdr(&output)
}

/// Duration of the primary video stream: its own duration or Matroska
/// `DURATION` tag, else the container duration, which spans every stream.
fn video_duration_secs(stream: &VideoStream, format: Option<&FormatInfo>) -> f64 {
    let positive = |secs: f64| (secs.is_finite() && secs > 0.0).then_some(secs);
    stream
        .duration
        .as_deref()
        .and_then(|d| d.parse::<f64>().ok())
        .and_then(positive)
        .or_else(|| {
            stream
                .tags
                .as_ref()
                .and_then(|tags| tags.duration.as_deref())
                .and_then(parse_timestamp_secs)
                .and_then(positive)
        })
        .or_else(|| {
            format
                .and_then(|f| f.duration.as_deref())
                .and_then(|d| d.parse::<f64>().ok())
                .and_then(positive)
        })
        .unwrap_or(0.0)
}

/// Parse an `HH:MM:SS.fraction` timestamp into seconds.
fn parse_timestamp_secs(value: &str) -> Option<f64> {
    let mut parts = value.trim().split(':');
    let hours = parts.next()?.parse::<f64>().ok()?;
    let minutes = parts.next()?.parse::<f64>().ok()?;
    let seconds = parts.next()?.parse::<f64>().ok()?;
    parts
        .next()
        .is_none()
        .then_some(hours * 3600.0 + minutes * 60.0 + seconds)
}

/// The HDR type of a stream, from its Dolby Vision side data and colour
/// transfer.
///
/// Dolby Vision without a readable profile is refused.
fn hdr_type_of(
    has_dovi: bool,
    dv_profile: Option<u8>,
    color_transfer: Option<&str>,
) -> Result<HdrType, AppError> {
    if has_dovi {
        if dv_profile.is_none() {
            return Err(AppError::Analysis(
                "Dolby Vision detected but dv_profile is missing; cannot choose a safe encode path"
                    .to_string(),
            ));
        }
        return Ok(HdrType::DolbyVision);
    }
    Ok(match color_transfer {
        Some("smpte2084") => HdrType::Pq,
        Some("arib-std-b67") => HdrType::Hlg,
        _ => HdrType::Sdr,
    })
}

/// The average frame rate, falling back to the real one when the average is
/// absent or zero, and to `0/1` when neither parses.
fn frame_rate_of(average: Option<&str>, real: Option<&str>) -> (u32, u32) {
    [average, real]
        .into_iter()
        .map(parse_frame_rate)
        .find(|&(num, _)| num > 0)
        .unwrap_or((0, 1))
}

fn parse_frame_rate(rate_str: Option<&str>) -> (u32, u32) {
    rate_str
        .and_then(|s| {
            let parts: Vec<&str> = s.split('/').collect();
            if parts.len() == 2 {
                let num = parts[0].parse::<u32>().ok()?;
                let den = parts[1].parse::<u32>().ok()?;
                if den > 0 {
                    return Some((num, den));
                }
            }
            None
        })
        .unwrap_or((0, 1))
}

/// Analyze audio and subtitle tracks
fn analyze_tracks(
    input_path: &str,
    cancel: &AtomicBool,
) -> Result<(Vec<AudioTrack>, Vec<SubtitleTrack>), AppError> {
    let args = [
        "-v",
        "error",
        "-show_entries",
        "stream=index,codec_type,codec_name,channels,channel_layout,bit_rate,sample_rate:stream_tags=language,title",
        "-select_streams",
        "a",
        "-of",
        "json",
        input_path,
    ];

    let output = run_ffprobe(&args, cancel)?;
    let audio_data: AllStreamsOutput = serde_json::from_str(&output)
        .map_err(|e| AppError::Analysis(format!("Failed to parse ffprobe audio output: {e}")))?;

    let subtitle_tracks = probe_subtitles(input_path, cancel)?;

    let mut audio_tracks = Vec::new();

    for (audio_index, stream) in audio_data.streams.into_iter().enumerate() {
        audio_tracks.push(AudioTrack {
            index: audio_index,
            language: stream.tags.as_ref().and_then(|t| t.language.clone()),
            codec: stream.codec_name.unwrap_or_else(|| "unknown".to_string()),
            channels: stream.channels,
            channel_layout: stream.channel_layout,
            title: stream.tags.as_ref().and_then(|t| t.title.clone()),
            bitrate: stream.bit_rate.and_then(|b| b.parse::<u64>().ok()),
            sample_rate: stream.sample_rate.and_then(|s| s.parse::<u32>().ok()),
        });
    }

    Ok((audio_tracks, subtitle_tracks))
}

/// Subtitle streams of `path`, indexed from 0 in subtitle stream order.
fn probe_subtitles(path: &str, cancel: &AtomicBool) -> Result<Vec<SubtitleTrack>, AppError> {
    let args = [
        "-v",
        "error",
        "-show_entries",
        "stream=index,codec_type,codec_name:stream_tags=language,title:stream_disposition=forced",
        "-select_streams",
        "s",
        "-of",
        "json",
        path,
    ];

    let output = run_ffprobe(&args, cancel)?;
    let data: AllStreamsOutput = serde_json::from_str(&output)
        .map_err(|e| AppError::Analysis(format!("Failed to parse ffprobe subtitle output: {e}")))?;

    Ok(data
        .streams
        .into_iter()
        .enumerate()
        .map(|(index, stream)| SubtitleTrack {
            index,
            language: stream.tags.as_ref().and_then(|t| t.language.clone()),
            codec: stream.codec_name.unwrap_or_else(|| "unknown".to_string()),
            title: stream.tags.as_ref().and_then(|t| t.title.clone()),
            forced: stream.disposition.and_then(|d| d.forced).unwrap_or(0) != 0,
            external: None,
            external_stream: 0,
        })
        .collect())
}

/// Extensions read as sidecar subtitle files.
const SIDECAR_EXTENSIONS: [&str; 10] = [
    "srt", "ass", "ssa", "vtt", "sup", "idx", "sub", "smi", "sami", "txt",
];

/// Subtitle streams of the sidecar files next to `input`, as
/// [`sidecar_files`] lists them, indexed from `first_index`. Each track is
/// titled with its file name. A file ffprobe finds no subtitle stream in is
/// left out.
pub fn sidecar_subtitles(
    input: &std::path::Path,
    first_index: usize,
    cancel: &AtomicBool,
) -> Vec<SubtitleTrack> {
    let mut tracks = Vec::new();
    for (path, language, forced) in sidecar_files(input) {
        let Ok(streams) = probe_subtitles(&path.to_string_lossy(), cancel) else {
            continue;
        };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
        for stream in streams {
            tracks.push(SubtitleTrack {
                index: first_index + tracks.len(),
                language: stream
                    .language
                    .map(|tag| canonical_language(&tag))
                    .or_else(|| language.clone()),
                codec: stream.codec,
                title: name.clone(),
                forced: stream.forced || forced,
                external: Some(path.clone()),
                external_stream: stream.index,
            });
        }
    }
    tracks
}

/// Files next to `input` named `<stem>.<ext>` for an extension in
/// [`SIDECAR_EXTENSIONS`], optionally with a language code and `forced`,
/// `sdh`, `cc` or `default` labels between stem and extension
/// (`Movie.en.forced.srt`), sorted by file name, with the language and forced
/// flag the name gives. When `input` is the only video file in its folder,
/// every subtitle file there is listed, with labels read by
/// [`loose_sidecar_labels`]. A `.sub` file with an `.idx` of the same name is
/// left out; the `.idx` stands for both.
fn sidecar_files(input: &std::path::Path) -> Vec<(std::path::PathBuf, Option<String>, bool)> {
    let (Some(dir), Some(stem)) = (input.parent(), input.file_stem()) else {
        return Vec::new();
    };
    let dir = if dir.as_os_str().is_empty() {
        std::path::Path::new(".")
    } else {
        dir
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let stem = stem.to_string_lossy();
    let files: Vec<(String, std::path::PathBuf)> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_file()))
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                entry.path(),
            )
        })
        .collect();
    let input_name = input.file_name().map(|n| n.to_string_lossy());
    let only_video = !files.iter().any(|(name, path)| {
        Some(name.as_str()) != input_name.as_deref() && crate::queue::is_video_file(path)
    });
    let found: Vec<(String, std::path::PathBuf, Option<String>, bool)> = files
        .into_iter()
        .filter_map(|(name, path)| {
            let (language, forced) = sidecar_labels(&name, &stem)
                .or_else(|| only_video.then(|| loose_sidecar_labels(&name)).flatten())?;
            Some((name, path, language, forced))
        })
        .collect();
    let vobsub_data = |path: &std::path::Path| {
        path.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("sub"))
            && found.iter().any(|(_, other, _, _)| {
                other
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("idx"))
                    && other.with_extension("") == path.with_extension("")
            })
    };
    let mut files: Vec<_> = found
        .iter()
        .filter(|(_, path, _, _)| !vobsub_data(path))
        .collect();
    files.sort_by(|a, b| a.0.cmp(&b.0));
    files
        .into_iter()
        .map(|(_, path, language, forced)| (path.clone(), language.clone(), *forced))
        .collect()
}

/// A language tag as the shared 3-letter code when known, otherwise lowercased.
fn canonical_language(tag: &str) -> String {
    crate::queue::job::language_canonical(tag)
        .map_or_else(|| tag.to_ascii_lowercase(), str::to_string)
}

/// Language and forced flag from a sidecar file name, or `None` when `name`
/// is not a sidecar subtitle file for `stem`.
fn sidecar_labels(name: &str, stem: &str) -> Option<(Option<String>, bool)> {
    let (base, extension) = name.rsplit_once('.')?;
    if !SIDECAR_EXTENSIONS
        .iter()
        .any(|known| extension.eq_ignore_ascii_case(known))
    {
        return None;
    }
    let labels = if base == stem {
        ""
    } else {
        base.strip_prefix(stem)?.strip_prefix('.')?
    };
    let mut language = None;
    let mut forced = false;
    for label in labels.split('.').filter(|l| !l.is_empty()) {
        match label.to_ascii_lowercase().as_str() {
            "forced" => forced = true,
            "sdh" | "cc" | "default" => {}
            _ if language.is_none()
                && (2..=3).contains(&label.len())
                && label.chars().all(|c| c.is_ascii_alphabetic()) =>
            {
                language = Some(canonical_language(label));
            }
            _ => return None,
        }
    }
    Some((language, forced))
}

/// Language and forced flag from the name of a subtitle file that does not
/// start with the video's name (`Brazilian.por.srt`, `English.srt`,
/// `SDH.eng.HI.srt`). The last dot-separated label that is a 2- or 3-letter
/// code or an English language name gives the language; `forced` sets the
/// flag. `None` for a `.txt` file or an extension outside
/// [`SIDECAR_EXTENSIONS`].
fn loose_sidecar_labels(name: &str) -> Option<(Option<String>, bool)> {
    let (base, extension) = name.rsplit_once('.')?;
    if extension.eq_ignore_ascii_case("txt")
        || !SIDECAR_EXTENSIONS
            .iter()
            .any(|known| extension.eq_ignore_ascii_case(known))
    {
        return None;
    }
    let mut language = None;
    let mut forced = false;
    for label in base.split('.').rev().map(str::trim) {
        match label.to_ascii_lowercase().as_str() {
            "forced" => forced = true,
            "sdh" | "cc" | "hi" | "default" => {}
            _ if language.is_some() => {}
            _ if (2..=3).contains(&label.len())
                && label.chars().all(|c| c.is_ascii_alphabetic()) =>
            {
                language = Some(canonical_language(label));
            }
            lower => language = language_from_name(lower).map(str::to_string),
        }
    }
    Some((language, forced))
}

/// The shared 3-letter code of a lowercase English language name.
fn language_from_name(name: &str) -> Option<&'static str> {
    let code = match name {
        "english" => "eng",
        "italian" => "ita",
        "spanish" => "spa",
        "french" => "fra",
        "german" => "deu",
        "chinese" | "mandarin" => "zho",
        "japanese" => "jpn",
        "korean" => "kor",
        "portuguese" => "por",
        "russian" => "rus",
        "dutch" => "nld",
        "polish" => "pol",
        "swedish" => "swe",
        "norwegian" => "nor",
        "danish" => "dan",
        "finnish" => "fin",
        "czech" => "ces",
        "hungarian" => "hun",
        "romanian" => "ron",
        "greek" => "ell",
        "turkish" => "tur",
        "arabic" => "ara",
        "hindi" => "hin",
        "hebrew" => "heb",
        "thai" => "tha",
        "vietnamese" => "vie",
        "ukrainian" => "ukr",
        "slovak" => "slk",
        "slovenian" => "slv",
        "icelandic" => "isl",
        "persian" => "fas",
        "croatian" => "hrv",
        "serbian" => "srp",
        "bulgarian" => "bul",
        "catalan" => "cat",
        "indonesian" => "ind",
        "malay" => "msa",
        "estonian" => "est",
        "latvian" => "lav",
        "lithuanian" => "lit",
        _ => return None,
    };
    Some(code)
}

/// Pixel format of the first video stream of `path`. `None` when ffprobe
/// cannot say.
pub fn probe_video_pix_fmt(path: &str, cancel: &AtomicBool) -> Option<String> {
    let args = [
        "-v",
        "error",
        "-select_streams",
        "V:0",
        "-show_entries",
        "stream=pix_fmt",
        "-of",
        "default=noprint_wrappers=1:nokey=1",
        path,
    ];
    let output = run_ffprobe(&args, cancel).ok()?;
    let pix_fmt = output.lines().next()?.trim();
    (!pix_fmt.is_empty() && pix_fmt != "unknown").then(|| pix_fmt.to_string())
}

/// The `field_order` ffprobe reports for the first video stream, such as
/// `progressive`, `tt` or `bb`. `None` when ffprobe reports none.
pub fn probe_field_order(path: &str, cancel: &AtomicBool) -> Option<String> {
    let args = [
        "-v",
        "error",
        "-select_streams",
        "V:0",
        "-show_entries",
        "stream=field_order",
        "-of",
        "default=noprint_wrappers=1:nokey=1",
        path,
    ];
    let output = run_ffprobe(&args, cancel).ok()?;
    let order = output.lines().next()?.trim();
    (!order.is_empty() && order != "unknown").then(|| order.to_string())
}

/// Streams of a file that an encode does not pick by track selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnselectableStreams {
    /// Attached pictures such as cover art.
    pub pictures: usize,
    /// Attachment streams such as fonts.
    pub attachments: usize,
    /// Video streams after the first, data streams, and streams of any other
    /// kind.
    pub other: usize,
}

/// Count the streams of `path` that track selection does not cover. `None`
/// when ffprobe cannot say.
pub fn probe_unselectable_streams(path: &str, cancel: &AtomicBool) -> Option<UnselectableStreams> {
    let args = [
        "-v",
        "error",
        "-show_entries",
        "stream=codec_type:stream_disposition=attached_pic",
        "-of",
        "json",
        path,
    ];
    let output = run_ffprobe(&args, cancel).ok()?;
    let data: AllStreamsOutput = serde_json::from_str(&output).ok()?;
    Some(unselectable_streams(&data.streams))
}

fn unselectable_streams(streams: &[RawStream]) -> UnselectableStreams {
    let mut counts = UnselectableStreams {
        pictures: 0,
        attachments: 0,
        other: 0,
    };
    let mut videos = 0usize;
    for stream in streams {
        let picture = stream
            .disposition
            .as_ref()
            .and_then(|d| d.attached_pic)
            .unwrap_or(0)
            != 0;
        match stream.codec_type.as_deref() {
            _ if picture => counts.pictures += 1,
            Some("video") => videos += 1,
            Some("audio" | "subtitle") => {}
            Some("attachment") => counts.attachments += 1,
            _ => counts.other += 1,
        }
    }
    counts.other += videos.saturating_sub(1);
    counts
}

/// Run ffprobe with arguments
fn run_ffprobe(args: &[&str], cancel: &AtomicBool) -> Result<String, AppError> {
    let mut command = Command::new("ffprobe");
    command.args(args);
    let output = run_command(&mut command, cancel, FFPROBE_TIMEOUT)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(AppError::Analysis(format!("ffprobe failed: {stderr}")));
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Run a probe, aborting it on cancellation or once `timeout` elapses.
pub(crate) fn run_command(
    command: &mut Command,
    cancel: &AtomicBool,
    timeout: Duration,
) -> Result<std::process::Output, AppError> {
    if cancel.load(Ordering::Acquire) {
        return Err(AppError::Cancelled);
    }
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let (mut child, _child) = crate::utils::child::spawn(command)
        .map_err(|e| AppError::Analysis(format!("Failed to execute ffprobe: {e}")))?;
    let mut stdout = child.stdout.take().expect("piped stdout");
    let mut stderr = child.stderr.take().expect("piped stderr");
    let stdout_reader = std::thread::spawn(move || read_capped(&mut stdout, FFPROBE_STDOUT_LIMIT));
    let stderr_reader = std::thread::spawn(move || read_capped(&mut stderr, FFPROBE_STDERR_LIMIT));
    let started = Instant::now();
    let status = loop {
        if cancel.load(Ordering::Acquire) || started.elapsed() >= timeout {
            let cancelled = cancel.load(Ordering::Acquire);
            crate::utils::child::kill_and_wait(&mut child);
            let _ = stdout_reader.join();
            let _ = stderr_reader.join();
            return Err(if cancelled {
                AppError::Cancelled
            } else {
                AppError::Analysis("ffprobe timed out".to_string())
            });
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                crate::utils::child::ChildGuard::unregister(child.id());
                break status;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => {
                crate::utils::child::kill_and_wait(&mut child);
                let _ = stdout_reader.join();
                let _ = stderr_reader.join();
                return Err(AppError::Analysis(format!(
                    "Failed to wait for ffprobe: {e}"
                )));
            }
        }
    };
    let (stdout, stdout_limited) = stdout_reader
        .join()
        .map_err(|_| AppError::Analysis("ffprobe stdout reader panicked".to_string()))?
        .map_err(|e| AppError::Analysis(format!("Failed to read ffprobe stdout: {e}")))?;
    let (stderr, stderr_limited) = stderr_reader
        .join()
        .map_err(|_| AppError::Analysis("ffprobe stderr reader panicked".to_string()))?
        .map_err(|e| AppError::Analysis(format!("Failed to read ffprobe stderr: {e}")))?;
    if stdout_limited || stderr_limited {
        return Err(AppError::Analysis(
            "ffprobe produced too much output; refusing to exhaust memory".to_string(),
        ));
    }
    Ok(std::process::Output {
        status,
        stdout,
        stderr,
    })
}

fn read_capped(reader: &mut impl Read, limit: u64) -> std::io::Result<(Vec<u8>, bool)> {
    let mut bytes = Vec::new();
    reader.take(limit + 1).read_to_end(&mut bytes)?;
    let exceeded = bytes.len() as u64 > limit;
    if exceeded {
        bytes.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
    }
    Ok((bytes, exceeded))
}

// JSON deserialization structures

#[derive(Debug, Deserialize)]
struct FfprobeOutput {
    streams: Vec<VideoStream>,
    format: Option<FormatInfo>,
}

#[derive(Debug, Deserialize)]
struct FormatInfo {
    duration: Option<String>,
}

#[derive(Debug, Deserialize)]
struct VideoStream {
    width: u32,
    height: u32,
    codec_name: Option<String>,
    color_transfer: Option<String>,
    r_frame_rate: Option<String>,
    avg_frame_rate: Option<String>,
    side_data_list: Option<Vec<Value>>,
    duration: Option<String>,
    tags: Option<VideoTags>,
}

#[derive(Debug, Deserialize)]
struct VideoTags {
    #[serde(rename = "DURATION")]
    duration: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FramesOutput {
    #[serde(default)]
    frames: Vec<FrameInfo>,
}

#[derive(Debug, Deserialize)]
struct FrameInfo {
    side_data_list: Option<Vec<Value>>,
}

#[derive(Debug, Deserialize)]
struct AllStreamsOutput {
    streams: Vec<RawStream>,
}

#[derive(Debug, Deserialize)]
struct RawStream {
    codec_type: Option<String>,
    codec_name: Option<String>,
    channels: Option<u16>,
    channel_layout: Option<String>,
    bit_rate: Option<String>,
    sample_rate: Option<String>,
    tags: Option<StreamTags>,
    disposition: Option<StreamDisposition>,
}

#[derive(Debug, Deserialize)]
struct StreamTags {
    language: Option<String>,
    title: Option<String>,
}

/// Stream disposition flags
#[derive(Debug, Deserialize)]
struct StreamDisposition {
    forced: Option<u8>,
    attached_pic: Option<u8>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidecar_names_give_language_and_forced_flag() {
        assert_eq!(sidecar_labels("Movie.srt", "Movie"), Some((None, false)));
        assert_eq!(
            sidecar_labels("Movie.en.SRT", "Movie"),
            Some((Some("eng".to_string()), false))
        );
        assert_eq!(
            sidecar_labels("Movie.ita.forced.srt", "Movie"),
            Some((Some("ita".to_string()), true))
        );
        assert_eq!(
            sidecar_labels("Movie.xx.sdh.srt", "Movie"),
            Some((Some("xx".to_string()), false))
        );
    }

    #[test]
    fn files_for_another_stem_or_format_are_not_sidecars() {
        assert_eq!(sidecar_labels("Movie.en.nfo", "Movie"), None);
        assert_eq!(sidecar_labels("Movie.mkv", "Movie"), None);
        assert_eq!(sidecar_labels("Movie 2.srt", "Movie"), None);
        assert_eq!(sidecar_labels("Movie.Part2.srt", "Movie"), None);
        assert_eq!(sidecar_labels("Movie.av1.en.srt", "Movie"), None);
        assert_eq!(sidecar_labels("Other.srt", "Movie"), None);
    }

    #[test]
    fn sidecar_files_are_listed_in_name_order_with_vobsub_data_left_out() {
        let dir = std::env::temp_dir().join(format!("av1c-sidecars-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for name in [
            "Movie.mkv",
            "Movie.it.srt",
            "Movie.en.ass",
            "Movie.idx",
            "Movie.sub",
            "Movie.fr.sub",
            "Movie.de.forced.sup",
            "Movie.nfo",
            "Other.mkv",
            "Other.srt",
            "eng.srt",
        ] {
            std::fs::write(dir.join(name), "").unwrap();
        }
        std::fs::create_dir(dir.join("Movie.es.vtt")).unwrap();

        let files = sidecar_files(&dir.join("Movie.mkv"));
        let _ = std::fs::remove_dir_all(&dir);

        let entry = |name: &str, language: Option<&str>, forced: bool| {
            (dir.join(name), language.map(str::to_string), forced)
        };
        assert_eq!(
            files,
            vec![
                entry("Movie.de.forced.sup", Some("deu"), true),
                entry("Movie.en.ass", Some("eng"), false),
                entry("Movie.fr.sub", Some("fra"), false),
                entry("Movie.idx", None, false),
                entry("Movie.it.srt", Some("ita"), false),
            ]
        );
    }

    #[test]
    fn subtitle_names_without_the_video_name_give_language_and_forced_flag() {
        let labels =
            |language: Option<&str>, forced: bool| Some((language.map(str::to_string), forced));
        assert_eq!(loose_sidecar_labels("ara.srt"), labels(Some("ara"), false));
        assert_eq!(loose_sidecar_labels("fil.srt"), labels(Some("fil"), false));
        assert_eq!(
            loose_sidecar_labels("Brazilian.por.srt"),
            labels(Some("por"), false)
        );
        assert_eq!(
            loose_sidecar_labels("Mandarin, Traditional.chi.srt"),
            labels(Some("zho"), false)
        );
        assert_eq!(
            loose_sidecar_labels("Latin American.spa.SRT"),
            labels(Some("spa"), false)
        );
        assert_eq!(
            loose_sidecar_labels("SDH.eng.HI.srt"),
            labels(Some("eng"), false)
        );
        assert_eq!(
            loose_sidecar_labels("English.srt"),
            labels(Some("eng"), false)
        );
        assert_eq!(
            loose_sidecar_labels("Italian.forced.ass"),
            labels(Some("ita"), true)
        );
        assert_eq!(loose_sidecar_labels("Commentary.srt"), labels(None, false));
    }

    #[test]
    fn text_and_non_subtitle_files_are_not_loose_sidecars() {
        assert_eq!(loose_sidecar_labels("YTSProxies.com.txt"), None);
        assert_eq!(loose_sidecar_labels("eng.txt"), None);
        assert_eq!(loose_sidecar_labels("Official site.jpg"), None);
        assert_eq!(loose_sidecar_labels("Movie.mkv"), None);
        assert_eq!(loose_sidecar_labels("srt"), None);
    }

    #[test]
    fn the_only_video_in_a_folder_gets_every_subtitle_file_there() {
        let dir = std::env::temp_dir().join(format!("av1c-loose-sidecars-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for name in [
            "Movie.mkv",
            "Movie.srt",
            "Brazilian.por.srt",
            "English.srt",
            "SDH.eng.HI.srt",
            "Proxies.txt",
            "Movie.txt",
            "cover.jpg",
        ] {
            std::fs::write(dir.join(name), "").unwrap();
        }

        let files = sidecar_files(&dir.join("Movie.mkv"));
        let _ = std::fs::remove_dir_all(&dir);

        let entry = |name: &str, language: Option<&str>| {
            (dir.join(name), language.map(str::to_string), false)
        };
        assert_eq!(
            files,
            vec![
                entry("Brazilian.por.srt", Some("por")),
                entry("English.srt", Some("eng")),
                entry("Movie.srt", None),
                entry("Movie.txt", None),
                entry("SDH.eng.HI.srt", Some("eng")),
            ]
        );
    }

    /// Dolby Vision decides the type when its profile is readable, and is
    /// refused when it is not; otherwise the colour transfer decides.
    #[test]
    fn the_hdr_type_follows_dolby_vision_then_the_colour_transfer() {
        assert_eq!(
            hdr_type_of(true, Some(8), Some("smpte2084")).unwrap(),
            HdrType::DolbyVision
        );
        assert_eq!(
            hdr_type_of(true, Some(5), None).unwrap(),
            HdrType::DolbyVision
        );
        assert!(matches!(
            hdr_type_of(true, None, Some("smpte2084")),
            Err(AppError::Analysis(_))
        ));
        assert_eq!(
            hdr_type_of(false, None, Some("smpte2084")).unwrap(),
            HdrType::Pq
        );
        assert_eq!(
            hdr_type_of(false, None, Some("arib-std-b67")).unwrap(),
            HdrType::Hlg
        );
        assert_eq!(
            hdr_type_of(false, None, Some("bt709")).unwrap(),
            HdrType::Sdr
        );
        assert_eq!(hdr_type_of(false, None, None).unwrap(), HdrType::Sdr);
        // A profile with no side data is not Dolby Vision.
        assert_eq!(hdr_type_of(false, Some(8), None).unwrap(), HdrType::Sdr);
    }

    /// A well-formed `num/den` parses; anything else reads as unknown.
    #[test]
    fn frame_rates_parse_only_as_a_positive_fraction() {
        assert_eq!(parse_frame_rate(Some("24000/1001")), (24000, 1001));
        assert_eq!(parse_frame_rate(Some("25/1")), (25, 1));
        assert_eq!(parse_frame_rate(Some("0/0")), (0, 1));
        assert_eq!(parse_frame_rate(Some("30/0")), (0, 1));
        assert_eq!(parse_frame_rate(Some("30")), (0, 1));
        assert_eq!(parse_frame_rate(Some("-30/1")), (0, 1));
        assert_eq!(parse_frame_rate(Some("a/b")), (0, 1));
        assert_eq!(parse_frame_rate(Some("")), (0, 1));
        assert_eq!(parse_frame_rate(None), (0, 1));
    }

    /// The real frame rate stands in only when the average gives nothing.
    #[test]
    fn the_real_frame_rate_only_fills_in_for_a_missing_average() {
        assert_eq!(
            frame_rate_of(Some("24000/1001"), Some("60/1")),
            (24000, 1001)
        );
        assert_eq!(frame_rate_of(Some("0/0"), Some("60/1")), (60, 1));
        assert_eq!(frame_rate_of(None, Some("60/1")), (60, 1));
        assert_eq!(frame_rate_of(Some("nonsense"), Some("60/1")), (60, 1));
        assert_eq!(frame_rate_of(None, None), (0, 1));
        assert_eq!(frame_rate_of(Some("0/0"), Some("0/0")), (0, 1));
    }

    #[test]
    fn unselectable_streams_count_extra_video_data_pictures_and_attachments() {
        let json = r#"{
            "stream_groups": [{"streams": [{"codec_type": "video"}, {"codec_type": "data"}]}],
            "streams": [
                {"codec_type": "video", "disposition": {"attached_pic": 0}},
                {"codec_type": "audio", "disposition": {"attached_pic": 0}},
                {"codec_type": "subtitle", "disposition": {"attached_pic": 0}},
                {"codec_type": "video", "disposition": {"attached_pic": 1}},
                {"codec_type": "attachment"},
                {"codec_type": "video", "disposition": {"attached_pic": 0}},
                {"codec_type": "data", "disposition": {"attached_pic": 0}}
            ]
        }"#;
        let data: AllStreamsOutput = serde_json::from_str(json).unwrap();
        assert_eq!(
            unselectable_streams(&data.streams),
            UnselectableStreams {
                pictures: 1,
                attachments: 1,
                other: 2,
            }
        );
    }

    #[test]
    fn a_single_video_stream_with_audio_and_subtitles_has_nothing_unselectable() {
        let json = r#"{"streams": [
            {"codec_type": "video", "disposition": {"attached_pic": 0}},
            {"codec_type": "audio", "disposition": {"attached_pic": 0}},
            {"codec_type": "subtitle", "disposition": {"attached_pic": 0}}
        ]}"#;
        let data: AllStreamsOutput = serde_json::from_str(json).unwrap();
        assert_eq!(
            unselectable_streams(&data.streams),
            UnselectableStreams {
                pictures: 0,
                attachments: 0,
                other: 0,
            }
        );
    }

    #[test]
    fn parses_hdr10_static_from_real_ffprobe_json() {
        // Captured from `ffprobe -show_entries stream_side_data_list` (FFmpeg 8)
        let side_data: Vec<Value> = serde_json::from_str(
            r#"[
                {"side_data_type": "Content light level metadata",
                 "max_content": 1000, "max_average": 400},
                {"side_data_type": "Mastering display metadata",
                 "red_x": "35400/50000", "red_y": "14600/50000",
                 "green_x": "8500/50000", "green_y": "39850/50000",
                 "blue_x": "6550/50000", "blue_y": "2300/50000",
                 "white_point_x": "15635/50000", "white_point_y": "16450/50000",
                 "min_luminance": "50/10000", "max_luminance": "10000000/10000"}
            ]"#,
        )
        .unwrap();

        let hdr10 = parse_hdr10_static(&side_data).unwrap();
        assert!((hdr10.red.0 - 0.708).abs() < 1e-9);
        assert!((hdr10.green.1 - 0.797).abs() < 1e-9);
        assert!((hdr10.max_luminance - 1000.0).abs() < 1e-9);
        assert!((hdr10.min_luminance - 0.005).abs() < 1e-9);
        assert_eq!(hdr10.max_cll, 1000);
        assert_eq!(hdr10.max_fall, 400);
        assert_eq!(hdr10.svt_content_light().as_deref(), Some("1000,400"));
        assert_eq!(
            hdr10.svt_mastering_display(),
            "G(0.17000,0.79700)B(0.13100,0.04600)R(0.70800,0.29200)\
             WP(0.31270,0.32900)L(1000.0000,0.0050)"
        );
    }

    /// A Matroska video stream carries its length only as a tag; the container
    /// duration also spans an audio track that runs past the video.
    #[test]
    fn source_duration_is_the_video_stream_not_the_container() {
        let parse = |json: &str| {
            let data: FfprobeOutput = serde_json::from_str(json).unwrap();
            let stream = data.streams.into_iter().next().unwrap();
            video_duration_secs(&stream, data.format.as_ref())
        };
        let mkv = r#"{"streams": [{"width": 320, "height": 240,
            "tags": {"DURATION": "00:01:40.000000000"}}],
            "format": {"duration": "104.005000"}}"#;
        assert!((parse(mkv) - 100.0).abs() < 1e-9);

        let mp4 = r#"{"streams": [{"width": 320, "height": 240, "duration": "99.5"}],
            "format": {"duration": "104.0"}}"#;
        assert!((parse(mp4) - 99.5).abs() < 1e-9);

        let untagged = r#"{"streams": [{"width": 320, "height": 240}],
            "format": {"duration": "104.0"}}"#;
        assert!((parse(untagged) - 104.0).abs() < 1e-9);

        let infinite = r#"{"streams": [{"width": 320, "height": 240,
            "tags": {"DURATION": "inf:00:00"}}],
            "format": {"duration": "104.0"}}"#;
        assert!((parse(infinite) - 104.0).abs() < 1e-9);
    }

    #[test]
    fn dovi_record_carries_the_base_layer_compatibility_id() {
        let entry: Value = serde_json::from_str(
            r#"{"side_data_type": "DOVI configuration record", "dv_profile": 8, "dv_bl_signal_compatibility_id": 4}"#,
        )
        .unwrap();
        assert_eq!(dovi_u8(&entry, "dv_profile"), Some(8));
        assert_eq!(dovi_u8(&entry, "dv_bl_signal_compatibility_id"), Some(4));
        let as_string: Value = serde_json::from_str(
            r#"{"side_data_type": "DOVI configuration record", "dv_profile": "5"}"#,
        )
        .unwrap();
        assert_eq!(dovi_u8(&as_string, "dv_profile"), Some(5));
    }

    #[test]
    fn missing_mastering_display_yields_none() {
        let side_data: Vec<Value> = serde_json::from_str(
            r#"[{"side_data_type": "DOVI configuration record", "dv_profile": 8}]"#,
        )
        .unwrap();
        assert!(parse_hdr10_static(&side_data).is_none());
    }

    #[test]
    fn probe_output_reader_stops_at_its_memory_limit() {
        let mut input = std::io::Cursor::new(b"12345");
        let (bytes, exceeded) = read_capped(&mut input, 4).unwrap();
        assert_eq!(bytes, b"1234");
        assert!(exceeded);
    }

    /// Cancellation is reported as its own error, not as an stderr message.
    #[test]
    fn a_cancelled_probe_reports_cancellation_exactly() {
        let cancel = AtomicBool::new(true);
        let error =
            run_command(&mut Command::new("ffprobe"), &cancel, FFPROBE_TIMEOUT).unwrap_err();
        assert!(matches!(error, AppError::Cancelled));
    }

    #[cfg(unix)]
    #[test]
    fn probe_process_is_killed_at_its_deadline() {
        let mut command = Command::new("sh");
        command.args(["-c", "exec sleep 5"]);
        let cancel = AtomicBool::new(false);
        let error = run_command(&mut command, &cancel, Duration::from_millis(10)).unwrap_err();
        assert!(error.to_string().contains("timed out"));
    }

    /// First frame of an x265 HDR10+ encode, from
    /// `ffprobe -read_intervals %+#1 -show_entries frame_side_data_list`
    /// (`FFmpeg` 9), with the per-percentile keys repeated as ffprobe prints them.
    const HDR10_PLUS_FRAME: &str = r#"{
        "frames": [{
            "side_data_list": [
                {"side_data_type": "H.26[45] User Data Unregistered SEI message"},
                {
                    "side_data_type": "Mastering display metadata",
                    "red_x": "34000/50000", "red_y": "16000/50000",
                    "green_x": "13250/50000", "green_y": "34500/50000",
                    "blue_x": "7500/50000", "blue_y": "3000/50000",
                    "white_point_x": "15635/50000", "white_point_y": "16450/50000",
                    "min_luminance": "1/10000", "max_luminance": "10000000/10000"
                },
                {"side_data_type": "Content light level metadata", "max_content": 1000, "max_average": 400},
                {
                    "side_data_type": "HDR Dynamic Metadata SMPTE2094-40 (HDR10+)",
                    "application version": 1,
                    "num_windows": 1,
                    "maxscl": "4000/100000",
                    "maxscl": "3000/100000",
                    "distribution_maxrgb_percentage": 1,
                    "distribution_maxrgb_percentage": 5
                }
            ]
        }]
    }"#;

    #[test]
    fn the_first_frame_reports_hdr10_plus_and_static_metadata() {
        let frame = parse_frame_hdr(HDR10_PLUS_FRAME).unwrap();
        assert!(frame.hdr10_plus);
        let hdr10 = frame.hdr10_static.unwrap();
        assert_eq!(hdr10.max_cll, 1000);
        assert_eq!(hdr10.max_fall, 400);
    }

    #[test]
    fn a_frame_with_only_static_metadata_is_not_hdr10_plus() {
        let output = HDR10_PLUS_FRAME.replace(
            "HDR Dynamic Metadata SMPTE2094-40 (HDR10+)",
            "Spherical Mapping",
        );
        let frame = parse_frame_hdr(&output).unwrap();
        assert!(!frame.hdr10_plus);
        assert!(frame.hdr10_static.is_some());
    }

    #[test]
    fn a_stream_without_frames_has_no_hdr_metadata() {
        assert_eq!(
            parse_frame_hdr(r#"{"frames": []}"#).unwrap(),
            FrameHdr::default()
        );
    }

    #[test]
    fn unreadable_frame_output_is_an_analysis_error() {
        assert!(matches!(
            parse_frame_hdr("{\"frames\": [{"),
            Err(AppError::Analysis(_))
        ));
    }
}
