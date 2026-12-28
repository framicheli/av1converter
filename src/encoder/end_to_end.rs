//! Encodes a real file with a real `FFmpeg`. Every other test in this crate
//! checks the arguments we intend to pass; these check that `FFmpeg` accepts
//! them and produces the streams asked for.
//!
//! Skipped, not failed, when the `FFmpeg` on `PATH` cannot do the job.

use crate::analyzer::{DvMode, HdrType, VideoMetadata};
use crate::config::{AppConfig, AudioConfig, Encoder, VideoCodec};
use crate::encoder::command_builder::EncodingParams;
use crate::encoder::ffmpeg::{EncodeResult, encode_video};
use crate::error::AppError;
use crate::tracks::{AudioTrack, TrackSelection};
use crate::utils::DependencyStatus;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;

/// Whether this machine can run the test at all.
fn ffmpeg_can_encode_av1_opus() -> bool {
    DependencyStatus::check()
        && DependencyStatus::encoder_available("libsvtav1")
        && DependencyStatus::libopus_available()
}

/// A short clip with a 5.1 audio track, which ffprobe reports as `5.1(side)`.
fn make_fixture(dir: &Path) -> Option<PathBuf> {
    let path = dir.join("clip.mkv");
    let status = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=320x240:rate=24:duration=1",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=1",
            "-c:v",
            "libx264",
            "-c:a",
            "ac3",
            "-ac",
            "6",
            // A title naming the source codec, as real releases carry
            "-metadata:s:a:0",
            "title=AC3 5.1 @ 640 kbps",
            "-shortest",
        ])
        .arg(&path)
        .status()
        .ok()?;
    status.success().then_some(path)
}

/// `ffprobe -show_entries stream=<field>` for every stream, one per line.
fn probe(path: &Path, entries: &str) -> Vec<String> {
    let output = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", entries, "-of", "csv=p=0"])
        .arg(path)
        .output()
        .expect("ffprobe runs");
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| line.trim().trim_end_matches(',').to_string())
        .filter(|line| !line.is_empty())
        .collect()
}

fn metadata_for(path: &Path) -> VideoMetadata {
    let duration = probe(path, "format=duration")
        .first()
        .and_then(|d| d.parse::<f64>().ok())
        .unwrap_or(1.0);
    fixture_metadata(duration)
}

fn fixture_metadata(duration: f64) -> VideoMetadata {
    VideoMetadata {
        width: 320,
        height: 240,
        hdr_type: HdrType::Sdr,
        dv_profile: None,
        dv_bl_compat: None,
        hdr10_static: None,
        hdr10_plus: false,
        codec_name: "h264".to_string(),
        frame_rate_num: 24,
        frame_rate_den: 1,
        duration_secs: duration,
    }
}

fn surround_track() -> AudioTrack {
    AudioTrack {
        index: 0,
        language: None,
        codec: "ac3".to_string(),
        channels: Some(6),
        // Exactly what ffprobe reports for the fixture.
        channel_layout: Some("5.1(side)".to_string()),
        title: Some("AC3 5.1 @ 640 kbps".to_string()),
        bitrate: None,
        sample_rate: None,
    }
}

/// A 5.1 source comes out as AV1 video and a six-channel Opus track, with the
/// scratch file renamed into place and nothing left behind.
#[test]
fn encodes_a_surround_source_to_av1_and_opus() {
    if !ffmpeg_can_encode_av1_opus() {
        eprintln!("skipping: this FFmpeg cannot encode AV1 + Opus");
        return;
    }

    let dir = std::env::temp_dir().join(format!("av1c_e2e_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let Some(input) = make_fixture(&dir) else {
        eprintln!("skipping: could not build the fixture clip");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };

    // The layout the fixture really has.
    assert_eq!(
        probe(&input, "stream=channel_layout"),
        vec!["5.1(side)"],
        "fixture must carry the layout that libopus rejects under standard mapping"
    );

    let mut selection = TrackSelection::default();
    selection.set_audio_opus(0, true);
    let tracks = selection.resolve(&[surround_track()], &AudioConfig::default());
    assert!(tracks.transcodes_audio(), "the audio must actually be Opus");

    let output = dir.join("clip_av1.mkv");
    let config = AppConfig {
        encoder: Encoder::SvtAv1,
        ..AppConfig::default()
    };
    let metadata = metadata_for(&input);
    let params = EncodingParams::from_metadata(
        input.to_str().unwrap(),
        output.to_str().unwrap(),
        &metadata,
        &config,
        tracks,
        DvMode::ToHdr10,
        false,
        Vec::new(),
    );

    let result = encode_video(&params, None, &AtomicBool::new(false), 1.0, 24.0);
    assert!(
        matches!(result, EncodeResult::Success),
        "encode failed: {result:?}"
    );

    // The streams FFmpeg actually produced, not the ones we asked for.
    assert_eq!(
        probe(&output, "stream=codec_name"),
        vec!["av1", "opus"],
        "expected AV1 video and an Opus audio track"
    );
    assert_eq!(
        probe(&output, "stream=channels"),
        vec!["6"],
        "the source's six channels must survive; no silent downmix"
    );
    assert_eq!(
        probe(&output, "stream=channel_layout"),
        vec!["5.1"],
        "the Opus track must declare a real channel layout, not `unknown`"
    );
    assert_eq!(
        probe(&output, "stream_tags=title"),
        vec!["Opus 5.1"],
        "the track title must name the codec the track actually is"
    );

    // The scratch file is renamed into place, never left lying around.
    let leftovers: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains(".part."))
        .collect();
    assert!(
        leftovers.is_empty(),
        "scratch files left behind: {leftovers:?}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// Sidecar SRT, ASS, `WebVTT` and `MicroDVD` files next to the source are found
/// by the analyzer and land in the Matroska output, `MicroDVD` converted to SRT,
/// with the language and forced flag their names give.
#[test]
fn sidecar_subtitles_are_muxed_into_the_output() {
    if !DependencyStatus::check() {
        eprintln!("skipping: ffmpeg is not on PATH");
        return;
    }
    let dir = std::env::temp_dir().join(format!("av1c_e2e_sidecar_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let Some(input) = make_fixture(&dir) else {
        eprintln!("skipping: could not build the fixture clip");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };
    let sidecars = [
        (
            "clip.en.forced.srt",
            "1\n00:00:00,000 --> 00:00:00,500\nHello\n\n",
        ),
        (
            "clip.it.ass",
            "[Script Info]\nScriptType: v4.00+\n\n[V4+ Styles]\nFormat: Name, Fontname, Fontsize\nStyle: Default,Arial,20\n\n[Events]\nFormat: Layer, Start, End, Style, Text\nDialogue: 0,0:00:00.00,0:00:00.50,Default,Ciao\n",
        ),
        (
            "clip.fr.vtt",
            "WEBVTT\n\n00:00:00.000 --> 00:00:00.500\nBonjour\n",
        ),
        // FFmpeg 9 detects MicroDVD from three cue lines.
        ("clip.de.sub", "{0}{4}Hallo\n{5}{8}und\n{9}{12}Tschüss\n"),
    ];
    for (name, text) in sidecars {
        std::fs::write(dir.join(name), text).unwrap();
    }

    let analysis =
        crate::analyzer::ffprobe::analyze(input.to_str().unwrap(), &AtomicBool::new(false))
            .unwrap();
    assert_eq!(
        analysis
            .subtitle_tracks
            .iter()
            .map(|t| t.codec.as_str())
            .collect::<Vec<_>>(),
        vec!["microdvd", "subrip", "webvtt", "ass"]
    );
    let output = dir.join("clip_av1.mkv");
    let indices: Vec<usize> = analysis.subtitle_tracks.iter().map(|t| t.index).collect();
    let selected = crate::tracks::selected_subtitles(&analysis.subtitle_tracks, &indices);
    let tracks = crate::tracks::OutputTracks {
        subtitle_indices: indices,
        external_subtitles: selected.clone(),
        ..crate::tracks::OutputTracks::default()
    };
    let params = EncodingParams::from_metadata(
        input.to_str().unwrap(),
        output.to_str().unwrap(),
        &metadata_for(&input),
        &AppConfig::default(),
        tracks,
        DvMode::ToHdr10,
        true,
        crate::tracks::subtitle_codecs_for(&output, &selected),
    );

    let result = encode_video(&params, None, &AtomicBool::new(false), 1.0, 24.0);
    assert!(
        matches!(result, EncodeResult::Success),
        "remux failed: {result:?}"
    );
    assert_eq!(
        probe(&output, "stream=codec_name"),
        vec!["h264", "subrip", "subrip", "webvtt", "ass"]
    );
    assert_eq!(
        probe(&output, "stream_tags=language"),
        vec!["deu", "eng", "fra", "ita"]
    );
    assert_eq!(
        probe(&output, "stream_disposition=forced"),
        vec!["0", "0", "1", "0", "0"]
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// A failed encode leaves no broken file at the destination, and does not
/// touch an unrelated file already sitting there.
#[test]
fn a_failed_encode_leaves_the_destination_alone() {
    if !DependencyStatus::check() {
        eprintln!("skipping: ffmpeg is not on PATH");
        return;
    }

    let dir = std::env::temp_dir().join(format!("av1c_e2e_fail_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    // Not a video, so FFmpeg refuses it.
    let input = dir.join("broken.mkv");
    std::fs::write(&input, b"this is not a video file").unwrap();
    let output = dir.join("broken_av1.mkv");
    // Already in the destination, and no business of this encode.
    let bystander = dir.join("notes.txt");
    std::fs::write(&bystander, b"someone else's file").unwrap();

    let config = AppConfig {
        encoder: Encoder::SvtAv1,
        ..AppConfig::default()
    };
    let params = EncodingParams::from_metadata(
        input.to_str().unwrap(),
        output.to_str().unwrap(),
        &metadata_for(&input),
        &config,
        crate::tracks::OutputTracks::default(),
        DvMode::ToHdr10,
        false,
        Vec::new(),
    );

    let result = encode_video(&params, None, &AtomicBool::new(false), 1.0, 24.0);
    assert!(
        matches!(result, EncodeResult::Error(_)),
        "a non-video input must fail: {result:?}"
    );
    assert!(
        !output.exists(),
        "a failed encode must not create the output"
    );

    assert_eq!(std::fs::read(&bystander).unwrap(), b"someone else's file");

    let mut remaining: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    remaining.sort();
    assert_eq!(
        remaining,
        vec!["broken.mkv".to_string(), "notes.txt".to_string()]
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// Move `moov/udta`, which holds the cover of an `+faststart` MP4, ahead of
/// the tracks.
fn move_cover_first(path: &Path) {
    let data = std::fs::read(path).unwrap();
    let size = |at: usize| u32::from_be_bytes(data[at..at + 4].try_into().unwrap()) as usize;
    let kind = |at: usize| &data[at + 4..at + 8];
    let mut moov = 0;
    while kind(moov) != b"moov" {
        moov += size(moov);
    }
    let (start, end) = (moov + 8, moov + size(moov));
    let mut children = Vec::new();
    let mut at = start;
    while at < end {
        children.push(at..at + size(at));
        at += size(at);
    }
    children.sort_by_key(|child| match kind(child.start) {
        b"mvhd" => 0,
        b"udta" => 1,
        _ => 2,
    });
    let mut out = data[..start].to_vec();
    for child in children {
        out.extend_from_slice(&data[child]);
    }
    out.extend_from_slice(&data[end..]);
    std::fs::write(path, out).unwrap();
}

/// Cover art stored before the film is neither analyzed nor encoded in its
/// place.
#[test]
fn the_movie_is_encoded_not_its_cover_art() {
    if !(DependencyStatus::check() && DependencyStatus::encoder_available("libsvtav1")) {
        eprintln!("skipping: this FFmpeg cannot encode AV1");
        return;
    }

    let dir = std::env::temp_dir().join(format!("av1c_e2e_cover_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("cover.mp4");
    let built = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=320x240:rate=24:duration=1",
            "-f",
            "lavfi",
            "-i",
            "color=c=red:s=64x64:d=0.04",
            "-map",
            "0",
            "-map",
            "1",
            "-c:v:0",
            "libx264",
            "-c:v:1",
            "mjpeg",
            "-disposition:v:1",
            "attached_pic",
            "-movflags",
            "+faststart",
        ])
        .arg(&input)
        .status()
        .is_ok_and(|status| status.success());
    if !built {
        eprintln!("skipping: could not build the fixture clip");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    }
    move_cover_first(&input);
    if probe(&input, "stream=codec_name")
        .first()
        .map(String::as_str)
        != Some("mjpeg")
    {
        eprintln!("skipping: this FFmpeg does not list the moved cover first");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    }

    let analysis =
        crate::analyzer::ffprobe::analyze(input.to_str().unwrap(), &AtomicBool::new(false))
            .expect("the fixture analyzes");
    assert_eq!(
        analysis.metadata.width, 320,
        "the film, not the 64x64 cover"
    );

    let output = dir.join("out.mkv");
    let config = AppConfig {
        encoder: Encoder::SvtAv1,
        ..AppConfig::default()
    };
    let params = EncodingParams::from_metadata(
        input.to_str().unwrap(),
        output.to_str().unwrap(),
        &metadata_for(&input),
        &config,
        crate::tracks::OutputTracks::default(),
        DvMode::ToHdr10,
        false,
        Vec::new(),
    );
    let result = encode_video(&params, None, &AtomicBool::new(false), 1.0, 24.0);
    assert!(
        matches!(result, EncodeResult::Success),
        "encode failed: {result:?}"
    );
    assert_eq!(probe(&output, "stream=codec_name,width"), vec!["av1,320"]);

    let _ = std::fs::remove_dir_all(&dir);
}

/// Subtitles that are converted or left out, and cover art the output does
/// not carry, keep the source whatever the VMAF score.
#[test]
fn lost_cover_art_or_subtitles_keep_the_source() {
    if !DependencyStatus::check() {
        eprintln!("skipping: ffmpeg is not on PATH");
        return;
    }

    let dir = std::env::temp_dir().join(format!("av1c_e2e_keep_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let Some(clip) = make_fixture(&dir) else {
        eprintln!("skipping: could not build the fixture clip");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };
    let cover = dir.join("cover.jpg");
    let covered = dir.join("covered.mkv");
    let font = dir.join("face.ttf");
    let fonted = dir.join("fonted.mkv");
    std::fs::write(&font, b"not a real font, but an attachment").unwrap();
    let ffmpeg = |args: &[&str]| {
        Command::new("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-y"])
            .args(args)
            .status()
            .is_ok_and(|status| status.success())
    };
    let built = ffmpeg(&[
        "-f",
        "lavfi",
        "-i",
        "color=c=red:s=64x64",
        "-frames:v",
        "1",
        cover.to_str().unwrap(),
    ]) && ffmpeg(&[
        "-i",
        clip.to_str().unwrap(),
        "-map",
        "0",
        "-c",
        "copy",
        "-attach",
        cover.to_str().unwrap(),
        "-metadata:s:t:0",
        "mimetype=image/jpeg",
        "-metadata:s:t:0",
        "filename=cover.jpg",
        covered.to_str().unwrap(),
    ]) && ffmpeg(&[
        "-i",
        clip.to_str().unwrap(),
        "-map",
        "0",
        "-c",
        "copy",
        "-attach",
        font.to_str().unwrap(),
        "-metadata:s:t:0",
        "mimetype=application/x-truetype-font",
        "-metadata:s:t:0",
        "filename=face.ttf",
        fonted.to_str().unwrap(),
    ]);
    if !built {
        eprintln!("skipping: could not build the fixture clips");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    }

    let output = dir.join("out.mkv");
    let reason = |input: &Path, subtitles: Vec<Option<&'static str>>| {
        let tracks = crate::tracks::OutputTracks {
            subtitle_indices: (0..subtitles.len()).collect(),
            ..crate::tracks::OutputTracks::default()
        };
        let params = EncodingParams::from_metadata(
            input.to_str().unwrap(),
            output.to_str().unwrap(),
            &metadata_for(input),
            &AppConfig::default(),
            tracks,
            DvMode::ToHdr10,
            false,
            subtitles,
        );
        super::keep_source_reason(&params, DvMode::ToHdr10, &AtomicBool::new(false))
    };

    assert_eq!(reason(&clip, vec![Some("copy")]), None);
    assert!(reason(&clip, vec![Some("mov_text")]).is_some());
    assert!(reason(&clip, vec![None]).is_some());
    assert!(reason(&covered, Vec::new()).is_some());
    // An MKV output carries a font attachment through, and it is no keep
    // reason.
    assert_eq!(reason(&fonted, Vec::new()), None);

    let _ = std::fs::remove_dir_all(&dir);
}

/// A 4:4:4 or 12-bit source is kept whatever the VMAF score; its 4:2:0 8-bit
/// counterpart is not.
#[test]
fn a_4_4_4_or_12_bit_source_is_kept() {
    if !DependencyStatus::check() {
        eprintln!("skipping: ffmpeg is not on PATH");
        return;
    }
    let dir = std::env::temp_dir().join(format!("av1c_e2e_pixfmt_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let clip = |name: &str, pix_fmt: &str| {
        let path = dir.join(name);
        let built = Command::new("ffmpeg")
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=160x120:rate=24:duration=1",
                "-c:v",
                "ffv1",
                "-pix_fmt",
                pix_fmt,
            ])
            .arg(&path)
            .status()
            .is_ok_and(|status| status.success());
        assert!(built, "ffmpeg builds a {pix_fmt} ffv1 clip");
        path
    };
    let output = dir.join("out.mkv");
    let reason = |input: &Path| {
        let params = EncodingParams::from_metadata(
            input.to_str().unwrap(),
            output.to_str().unwrap(),
            &metadata_for(input),
            &AppConfig::default(),
            crate::tracks::OutputTracks::default(),
            DvMode::ToHdr10,
            false,
            Vec::new(),
        );
        super::keep_source_reason(&params, DvMode::ToHdr10, &AtomicBool::new(false))
    };

    let kept = Some(super::KeepReason::ChromaOrBitDepth);
    assert_eq!(reason(&clip("420.mkv", "yuv420p")), None);
    assert_eq!(reason(&clip("444.mkv", "yuv444p")), kept);
    assert_eq!(reason(&clip("420_12.mkv", "yuv420p12le")), kept);

    let _ = std::fs::remove_dir_all(&dir);
}

/// A one-second video-only clip in `dir`.
fn make_video_fixture(dir: &Path) -> Option<PathBuf> {
    let path = dir.join("video.mkv");
    Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=320x240:rate=24:duration=1",
            "-c:v",
            "libx264",
        ])
        .arg(&path)
        .status()
        .is_ok_and(|status| status.success())
        .then_some(path)
}

/// A Matroska file whose video stops at two seconds while its audio runs to
/// ten reports the video's length as the encoded duration.
#[test]
fn encoded_duration_is_the_video_stream_not_a_longer_audio_track() {
    if !DependencyStatus::check() {
        eprintln!("skipping: ffmpeg/ffprobe not available");
        return;
    }
    let dir = std::env::temp_dir().join(format!("av1c_e2e_short_video_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("short_video.mkv");
    let built = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=160x120:rate=24:duration=2",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=10",
            "-c:v",
            "ffv1",
            "-c:a",
            "flac",
        ])
        .arg(&path)
        .status()
        .is_ok_and(|status| status.success());
    assert!(
        built,
        "ffmpeg builds the fixture with its native ffv1 and flac encoders"
    );

    let cancel = AtomicBool::new(false);
    let secs = crate::analyzer::ffprobe::probe_duration_secs(&path.to_string_lossy(), &cancel)
        .expect("ffprobe reports a duration");
    assert!((secs - 2.0).abs() < 0.1, "video duration {secs}");

    let _ = std::fs::remove_dir_all(&dir);
}

/// Runs the full pipeline with source deletion on, against a fresh
/// video-only clip in its own directory. `None` when this machine cannot
/// encode AV1 and score VMAF.
fn run_deleting_pipeline(
    name: &str,
    threshold: f64,
    cancel: &std::sync::Arc<AtomicBool>,
    on_before_vmaf: impl FnMut(&Path, &Path) + Send + 'static,
) -> Option<(super::FullEncodeResult, PathBuf, PathBuf)> {
    run_deleting_pipeline_to(
        VideoCodec::Av1,
        name,
        Some(threshold),
        cancel,
        on_before_vmaf,
    )
}

/// [`run_deleting_pipeline`] for a job confirmed for `codec`. The encoder is
/// SVT-AV1 either way. Without a `threshold`, VMAF is off.
fn run_deleting_pipeline_to(
    codec: VideoCodec,
    name: &str,
    threshold: Option<f64>,
    cancel: &std::sync::Arc<AtomicBool>,
    mut on_before_vmaf: impl FnMut(&Path, &Path) + Send + 'static,
) -> Option<(super::FullEncodeResult, PathBuf, PathBuf)> {
    if !(DependencyStatus::check()
        && DependencyStatus::encoder_available("libsvtav1")
        && DependencyStatus::vmaf_available())
    {
        eprintln!("skipping: this FFmpeg cannot encode AV1 and score VMAF");
        return None;
    }
    let dir = std::env::temp_dir().join(format!("av1c_e2e_gate_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let Some(input) = make_video_fixture(&dir) else {
        eprintln!("skipping: could not build the fixture clip");
        let _ = std::fs::remove_dir_all(&dir);
        return None;
    };
    let output = dir.join("out.mkv");
    let mut config = AppConfig {
        encoder: Encoder::SvtAv1,
        ..AppConfig::default()
    };
    config.quality.vmaf_enabled = threshold.is_some();
    config.quality.vmaf_threshold = threshold.unwrap_or(1.0);
    config.quality.delete_source_on_success = true;

    let identity = crate::queue::SourceIdentity::from_path(&input).unwrap();
    let (hook_input, hook_output) = (input.clone(), output.clone());
    let result = super::run_encoding_pipeline(
        input.to_str().unwrap(),
        output.to_str().unwrap(),
        &identity,
        &metadata_for(&input),
        crate::tracks::OutputTracks::default(),
        DvMode::ToHdr10,
        false,
        Vec::new(),
        false,
        codec,
        &config,
        super::PipelineHooks {
            before_vmaf: Some(Box::new(move || on_before_vmaf(&hook_input, &hook_output))),
            ..super::PipelineHooks::default()
        },
        cancel,
    );
    Some((result, input, output))
}

/// Replaces the file at `path` with a byte-identical copy that is a
/// different file.
#[cfg(unix)]
fn replace_with_copy(path: &Path) {
    let copy = path.with_extension("copy");
    std::fs::copy(path, &copy).unwrap();
    std::fs::rename(&copy, path).unwrap();
}

#[test]
fn codec_safety_keeps_the_source_of_an_experimental_encode() {
    use super::FullEncodeResult;
    for codec in [VideoCodec::Vvc, VideoCodec::Av2] {
        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        let name = format!("{codec:?}");
        let Some((result, input, _)) =
            run_deleting_pipeline_to(codec, &name, Some(1.0), &cancel, |_, _| {})
        else {
            return;
        };
        assert!(
            matches!(
                result,
                FullEncodeResult::SuccessWithVmaf {
                    source_deleted: false,
                    keep_reason: None,
                    ..
                }
            ),
            "{codec:?}: {result:?}"
        );
        assert!(input.exists(), "{codec:?} deleted its source");
        assert!(!super::ledger_path().exists(), "{codec:?}");
        let _ = std::fs::remove_dir_all(input.parent().unwrap());
    }
}

#[test]
fn av2_sdr_verification_keeps_source() {
    use super::FullEncodeResult as Outcome;
    use std::sync::atomic::{AtomicUsize, Ordering};
    type Expected = fn(&Outcome) -> bool;
    let cases: [(&str, Option<f64>, usize, Expected); 4] = [
        ("low", Some(101.0), 1, |r| {
            matches!(r, Outcome::QualityWarning { .. })
        }),
        ("undecodable", Some(1.0), 1, |r| {
            matches!(r, Outcome::VmafFailed { .. })
        }),
        ("cancelled", Some(1.0), 1, |r| {
            matches!(r, Outcome::Cancelled)
        }),
        ("disabled", None, 0, |r| matches!(r, Outcome::Success)),
    ];
    for (name, threshold, checks, expected) in cases {
        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let counted = std::sync::Arc::new(AtomicUsize::new(0));
        let tally = counted.clone();
        let Some((result, input, output)) = run_deleting_pipeline_to(
            VideoCodec::Av2,
            &format!("av2_{name}"),
            threshold,
            &cancel,
            move |_, output| {
                tally.fetch_add(1, Ordering::SeqCst);
                match name {
                    "undecodable" => std::fs::write(output, b"not a video").unwrap(),
                    "cancelled" => flag.store(true, Ordering::Release),
                    _ => {}
                }
            },
        ) else {
            return;
        };
        assert!(expected(&result), "{name}: {result:?}");
        assert_eq!(counted.load(Ordering::SeqCst), checks, "{name}");
        assert_eq!(output.exists(), name != "cancelled", "{name}");
        assert_eq!(frame_count(&input), 24, "{name} changed its source");
        assert!(!super::ledger_path().exists(), "{name}");
        let _ = std::fs::remove_dir_all(input.parent().unwrap());
    }
}

#[test]
fn a_passing_vmaf_score_deletes_the_source() {
    let cancel = std::sync::Arc::new(AtomicBool::new(false));
    let Some((result, input, output)) = run_deleting_pipeline("pass", 1.0, &cancel, |_, _| {})
    else {
        return;
    };
    assert!(
        matches!(
            result,
            super::FullEncodeResult::SuccessWithVmaf {
                source_deleted: true,
                ..
            }
        ),
        "{result:?}"
    );
    assert!(!input.exists());
    assert!(output.exists());

    // The deletion is recorded in this thread's ledger.
    let ledger = std::fs::read_to_string(super::ledger_path()).unwrap();
    let recorded: serde_json::Value = serde_json::from_str(ledger.lines().next().unwrap()).unwrap();
    assert_eq!(recorded["action"], serde_json::json!("deleted"));
    assert_eq!(
        recorded["source"],
        serde_json::json!(input.to_str().unwrap())
    );

    let _ = std::fs::remove_dir_all(super::ledger_dir());
    let _ = std::fs::remove_dir_all(input.parent().unwrap());
}

#[test]
fn a_score_below_the_threshold_keeps_the_source() {
    let cancel = std::sync::Arc::new(AtomicBool::new(false));
    let Some((result, input, _)) = run_deleting_pipeline("low", 101.0, &cancel, |_, _| {}) else {
        return;
    };
    assert!(
        matches!(result, super::FullEncodeResult::QualityWarning { .. }),
        "{result:?}"
    );
    assert!(input.exists());
    let _ = std::fs::remove_dir_all(input.parent().unwrap());
}

#[test]
fn a_vmaf_run_that_fails_keeps_the_source() {
    let cancel = std::sync::Arc::new(AtomicBool::new(false));
    let Some((result, input, _)) = run_deleting_pipeline("fail", 1.0, &cancel, |_, output| {
        std::fs::write(output, b"not a video").unwrap();
    }) else {
        return;
    };
    assert!(
        matches!(result, super::FullEncodeResult::VmafFailed { .. }),
        "{result:?}"
    );
    assert!(input.exists());
    let _ = std::fs::remove_dir_all(input.parent().unwrap());
}

#[test]
fn a_cancel_during_vmaf_keeps_the_source() {
    let cancel = std::sync::Arc::new(AtomicBool::new(false));
    let flag = std::sync::Arc::clone(&cancel);
    let Some((result, input, _)) = run_deleting_pipeline("cancel", 1.0, &cancel, move |_, _| {
        flag.store(true, std::sync::atomic::Ordering::Release);
    }) else {
        return;
    };
    assert!(
        matches!(result, super::FullEncodeResult::Cancelled),
        "{result:?}"
    );
    assert!(input.exists());
    let _ = std::fs::remove_dir_all(input.parent().unwrap());
}

#[cfg(unix)]
#[test]
fn a_source_replaced_during_the_job_is_kept() {
    let cancel = std::sync::Arc::new(AtomicBool::new(false));
    let Some((result, input, _)) =
        run_deleting_pipeline("source", 1.0, &cancel, |input, _| replace_with_copy(input))
    else {
        return;
    };
    assert!(
        matches!(
            result,
            super::FullEncodeResult::SuccessWithVmaf {
                source_deleted: false,
                keep_reason: Some(super::KeepReason::SourceChanged),
                ..
            }
        ),
        "{result:?}"
    );
    assert!(input.exists());
    let _ = std::fs::remove_dir_all(input.parent().unwrap());
}

#[cfg(unix)]
#[test]
fn an_output_replaced_before_deletion_keeps_the_source() {
    let cancel = std::sync::Arc::new(AtomicBool::new(false));
    let Some((result, input, _)) = run_deleting_pipeline("output", 1.0, &cancel, |_, output| {
        replace_with_copy(output);
    }) else {
        return;
    };
    assert!(
        matches!(
            result,
            super::FullEncodeResult::SuccessWithVmaf {
                source_deleted: false,
                keep_reason: Some(super::KeepReason::OutputChanged),
                ..
            }
        ),
        "{result:?}"
    );
    assert!(input.exists());
    let _ = std::fs::remove_dir_all(input.parent().unwrap());
}

/// A second video stream or a data stream the output does not carry keeps
/// the source whatever the VMAF score.
#[test]
fn extra_video_or_data_streams_keep_the_source() {
    if !DependencyStatus::check() {
        eprintln!("skipping: ffmpeg is not on PATH");
        return;
    }
    let dir = std::env::temp_dir().join(format!("av1c_e2e_extra_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let Some(single) = make_video_fixture(&dir) else {
        eprintln!("skipping: could not build the fixture clip");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };
    let two_videos = dir.join("two_videos.mkv");
    let timecode = dir.join("timecode.mov");
    let ffmpeg = |args: &[&str]| {
        Command::new("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-y"])
            .args(args)
            .status()
            .is_ok_and(|status| status.success())
    };
    let source = single.to_str().unwrap();
    let built = ffmpeg(&[
        "-i",
        source,
        "-i",
        source,
        "-map",
        "0:v",
        "-map",
        "1:v",
        "-c",
        "copy",
        two_videos.to_str().unwrap(),
    ]) && ffmpeg(&[
        "-i",
        source,
        "-c",
        "copy",
        "-timecode",
        "00:00:00:00",
        timecode.to_str().unwrap(),
    ]);
    if !built {
        eprintln!("skipping: could not build the fixture clips");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    }
    if !probe(&timecode, "stream=codec_type").contains(&"data".to_string()) {
        eprintln!("skipping: this FFmpeg did not write a timecode data stream");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    }

    let output = dir.join("out.mkv");
    let reason = |input: &Path| {
        let params = EncodingParams::from_metadata(
            input.to_str().unwrap(),
            output.to_str().unwrap(),
            &metadata_for(input),
            &AppConfig::default(),
            crate::tracks::OutputTracks::default(),
            DvMode::ToHdr10,
            false,
            Vec::new(),
        );
        super::keep_source_reason(&params, DvMode::ToHdr10, &AtomicBool::new(false))
    };

    let lost = Some(super::KeepReason::ExtraStreams);
    assert_eq!(reason(&single), None);
    assert_eq!(reason(&two_videos), lost);
    assert_eq!(reason(&timecode), lost);

    let _ = std::fs::remove_dir_all(&dir);
}

/// The TUI encodes with the saved settings: an unsaved "delete source" and
/// threshold left on the Settings screen do not delete the source.
#[test]
fn unsaved_tui_settings_do_not_reach_the_encode() {
    if !(DependencyStatus::check()
        && DependencyStatus::encoder_available("libsvtav1")
        && DependencyStatus::vmaf_available())
    {
        eprintln!("skipping: this FFmpeg cannot encode AV1 and score VMAF");
        return;
    }
    let dir = std::env::temp_dir().join(format!("av1c_e2e_unsaved_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let Some(input) = make_video_fixture(&dir) else {
        eprintln!("skipping: could not build the fixture clip");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };

    let mut saved = crate::config::AppConfig {
        encoder: Encoder::SvtAv1,
        ..Default::default()
    };
    saved.quality.vmaf_enabled = true;
    saved.quality.vmaf_threshold = 1.0;
    saved.quality.delete_source_on_success = false;
    saved.disc.staging_directory = Some(dir.to_string_lossy().into_owned());
    let mut daemon = crate::daemon::state::DaemonState::new(saved.clone());

    let mut job = crate::queue::EncodingJob::new(input.clone());
    job.metadata = Some(metadata_for(&input));
    job.source_identity = Some(crate::queue::SourceIdentity::from_path(&input).unwrap());
    job.output_path = Some(dir.join("out.mkv"));
    job.status = crate::queue::JobStatus::AwaitingConfig;
    let id = daemon.queue.push(job.clone());
    let shared = std::sync::Arc::new(std::sync::Mutex::new(daemon));
    let (mut app, sent, _events) = crate::app::tests::attached_app();
    app.session.ids = vec![id];
    app.queue.jobs = vec![job];
    app.saved_config = saved.clone();
    app.config = saved;
    app.config.quality.delete_source_on_success = true;
    app.confirm_track_config();
    let crate::daemon::client::ClientRequest::SetTracks(body) = sent.try_recv().unwrap() else {
        panic!("expected track confirmation");
    };
    assert!(sent.try_recv().is_err(), "draft settings must not be sent");
    let (status, reply) = crate::daemon::api::job_tracks_set(&shared, &body);
    assert_eq!(status, 200, "{reply}");
    let finished = crate::daemon::tests::encode_fixture(&shared);
    assert!(
        matches!(
            finished.status,
            crate::queue::JobStatus::DoneWithVmaf { .. }
        ),
        "{:?}",
        finished.status
    );
    assert!(!finished.source_deleted);
    assert!(input.exists(), "an unsaved setting deleted the source");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A four-second `testsrc2` clip passed through `filter` and encoded with
/// libx264 at near-lossless quality with `flags`.
fn make_picture_fixture(dir: &Path, rate: &str, filter: &str, flags: &[&str]) -> PathBuf {
    let path = dir.join("picture.mkv");
    let built = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
        ])
        .arg(format!("testsrc2=size=320x240:rate={rate}:duration=4"))
        .args([
            "-vf", filter, "-c:v", "libx264", "-crf", "8", "-pix_fmt", "yuv420p",
        ])
        .args(flags)
        .arg(&path)
        .status()
        .is_ok_and(|status| status.success());
    assert!(built, "ffmpeg builds the picture fixture with libx264");
    path
}

/// The number of video frames in `path`.
fn frame_count(path: &Path) -> u64 {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-count_frames",
            "-select_streams",
            "V:0",
            "-show_entries",
            "stream=nb_read_frames",
            "-of",
            "csv=p=0",
        ])
        .arg(path)
        .output()
        .expect("ffprobe runs");
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .expect("ffprobe counts the frames")
}

/// Whether this machine can build the picture fixtures, encode AV1 and score
/// VMAF.
fn can_run_picture_pipeline() -> bool {
    DependencyStatus::check()
        && DependencyStatus::encoder_available("libsvtav1")
        && DependencyStatus::encoder_available("libx264")
        && DependencyStatus::vmaf_available()
}

/// Runs `ffmpeg` with `args`, writing `output`.
fn ffmpeg_writes(args: &[&str], output: &Path) {
    let built = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-y"])
        .args(args)
        .arg(output)
        .status()
        .is_ok_and(|status| status.success());
    assert!(built, "ffmpeg writes {}", output.display());
}

/// A two-second near-lossless 23.976 fps clip, whose frames do not fall on
/// whole milliseconds.
fn write_film_rate_source(path: &Path) {
    let clip = "testsrc2=size=320x240:rate=24000/1001:duration=2";
    ffmpeg_writes(
        &[
            "-f", "lavfi", "-i", clip, "-c:v", "libx264", "-crf", "4", "-pix_fmt", "yuv420p",
        ],
        path,
    );
}

/// The VMAF score of `encoded` against `source`, or a stretch of it.
fn sdr_score(
    source: &Path,
    encoded: &Path,
    window: Option<&crate::verifier::Window>,
) -> crate::verifier::VmafResult {
    let outcome = crate::verifier::calculate_vmaf(
        source,
        encoded,
        window,
        HdrType::Sdr,
        320,
        240,
        &crate::analyzer::picture::PictureFilter::default(),
        &AtomicBool::new(false),
    );
    match outcome {
        Ok(crate::verifier::VmafOutcome::Scored(score)) => score,
        _ => panic!("VMAF scores {}", encoded.display()),
    }
}

/// Matroska rounds timestamps to the millisecond and MP4 does not, and a
/// sample starts between two frames. Neither may pair a frame with its
/// neighbour.
#[test]
fn vmaf_pairs_the_same_frames_across_containers_and_samples() {
    if !can_run_picture_pipeline() {
        eprintln!("skipped: ffmpeg lacks libsvtav1, libx264 or libvmaf");
        return;
    }
    let dir = std::env::temp_dir().join(format!("av1c_pairing_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let sample = crate::verifier::Window {
        start_secs: 0.345,
        length_secs: 1.0,
    };

    for source_container in ["mkv", "mp4"] {
        let source = dir.join(format!("source.{source_container}"));
        write_film_rate_source(&source);
        for output_container in ["mkv", "mp4"] {
            for window in [None, Some(&sample)] {
                let output = dir.join(format!("output.{output_container}"));
                let input = source.to_string_lossy();
                let stretch = window.map_or_else(Vec::new, |w| w.input_args().to_vec());
                let mut args: Vec<&str> = stretch.iter().map(String::as_str).collect();
                args.extend(["-i", &input, "-fps_mode", "passthrough"]);
                args.extend(["-c:v", "libx264", "-crf", "12"]);
                ffmpeg_writes(&args, &output);

                let score = sdr_score(&source, &output, window);
                assert!(
                    score.meets_threshold(90.0),
                    "{source_container} to {output_container}, sampled: {}: {score}",
                    window.is_some()
                );
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn vmaf_fails_an_output_that_lost_its_first_frame() {
    if !can_run_picture_pipeline() {
        eprintln!("skipped: ffmpeg lacks libsvtav1, libx264 or libvmaf");
        return;
    }
    let dir = std::env::temp_dir().join(format!("av1c_shifted_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("source.mkv");
    write_film_rate_source(&source);
    let output = dir.join("output.mkv");
    let input = source.to_string_lossy();
    ffmpeg_writes(
        &[
            "-i",
            &input,
            "-vf",
            "trim=start_frame=1,setpts=PTS-STARTPTS",
            "-fps_mode",
            "passthrough",
            "-c:v",
            "libx264",
            "-crf",
            "12",
        ],
        &output,
    );

    assert!(!sdr_score(&source, &output, None).meets_threshold(90.0));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Runs the full pipeline with source deletion on and `video` as the picture
/// settings, on a fixture built by [`make_picture_fixture`].
fn run_picture_pipeline(
    name: &str,
    rate: &str,
    filter: &str,
    flags: &[&str],
    video: crate::config::VideoConfig,
) -> (
    super::FullEncodeResult,
    PathBuf,
    PathBuf,
    Option<crate::analyzer::picture::PictureFilter>,
) {
    let dir = std::env::temp_dir().join(format!("av1c_e2e_pic_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let input = make_picture_fixture(&dir, rate, filter, flags);
    let output = dir.join("out.mkv");
    let mut config = AppConfig {
        encoder: Encoder::SvtAv1,
        video,
        ..AppConfig::default()
    };
    config.performance.svt_preset = 12;
    config.quality.vmaf_enabled = true;
    config.quality.vmaf_threshold = 70.0;
    config.quality.delete_source_on_success = true;

    let cancel = AtomicBool::new(false);
    let mut metadata = metadata_for(&input);
    let (num, den) = rate.split_once('/').unwrap_or((rate, "1"));
    metadata.frame_rate_num = num.parse().unwrap();
    metadata.frame_rate_den = den.parse().unwrap();
    let identity = crate::queue::SourceIdentity::from_path(&input).unwrap();
    let reported = std::sync::Arc::new(std::sync::Mutex::new(None));
    let reported_into = std::sync::Arc::clone(&reported);
    let result = super::run_encoding_pipeline(
        input.to_str().unwrap(),
        output.to_str().unwrap(),
        &identity,
        &metadata,
        crate::tracks::OutputTracks::default(),
        DvMode::ToHdr10,
        false,
        Vec::new(),
        true,
        VideoCodec::Av1,
        &config,
        super::PipelineHooks {
            picture: Some(Box::new(move |filter| {
                *reported_into.lock().unwrap() = Some(filter);
            })),
            ..super::PipelineHooks::default()
        },
        &cancel,
    );
    let reported = *reported.lock().unwrap();
    (result, input, output, reported)
}

const LETTERBOX: &str = "scale=320:160,pad=320:240:0:40";
const INTERLACE: &str = "interlace=scan=tff,setfield=tff";
const TELECINE: &str = "telecine=first_field=top:pattern=23";
const INTERLACED_FLAGS: &[&str] = &["-flags", "+ildct+ilme"];
const LETTERBOX_CROP: crate::analyzer::picture::Crop = crate::analyzer::picture::Crop {
    width: 320,
    height: 160,
    x: 0,
    y: 40,
};

/// Black bars are found on a real clip, cropped away, and the crop is scored
/// against a reference cropped the same way; deletion is allowed here.
#[test]
fn a_letterboxed_source_is_cropped_and_may_be_deleted_when_allowed() {
    if !can_run_picture_pipeline() {
        eprintln!("skipping: this FFmpeg cannot build the fixture, encode AV1 or score VMAF");
        return;
    }
    let video = crate::config::VideoConfig {
        crop: true,
        delete_processed_source: true,
        ..crate::config::VideoConfig::default()
    };
    let (result, input, output, reported) =
        run_picture_pipeline("crop", "24", LETTERBOX, &[], video);
    assert_eq!(reported.and_then(|p| p.crop), Some(LETTERBOX_CROP));
    assert!(
        matches!(
            result,
            super::FullEncodeResult::SuccessWithVmaf {
                source_deleted: true,
                keep_reason: None,
                ..
            }
        ),
        "{result:?}"
    );
    assert!(!input.exists());
    assert_eq!(probe(&output, "stream=width,height"), vec!["320,160"]);
    let _ = std::fs::remove_dir_all(output.parent().unwrap());
}

/// A cropped output keeps its source while deleting processed sources is off.
#[test]
fn a_cropped_output_keeps_its_source_by_default() {
    if !can_run_picture_pipeline() {
        eprintln!("skipping: this FFmpeg cannot build the fixture, encode AV1 or score VMAF");
        return;
    }
    let video = crate::config::VideoConfig {
        crop: true,
        ..crate::config::VideoConfig::default()
    };
    let (result, input, output, _) = run_picture_pipeline("crop_keep", "24", LETTERBOX, &[], video);
    assert!(
        matches!(
            result,
            super::FullEncodeResult::SuccessWithVmaf {
                source_deleted: false,
                keep_reason: Some(super::KeepReason::PictureProcessed),
                ..
            }
        ),
        "{result:?}"
    );
    assert!(input.exists());
    assert_eq!(probe(&output, "stream=width,height"), vec!["320,160"]);
    let _ = std::fs::remove_dir_all(output.parent().unwrap());
}

/// With every picture option off, the letterboxed clip is encoded whole.
#[test]
fn a_letterboxed_source_is_left_whole_when_cropping_is_off() {
    if !can_run_picture_pipeline() {
        eprintln!("skipping: this FFmpeg cannot build the fixture, encode AV1 or score VMAF");
        return;
    }
    let (result, input, output, reported) = run_picture_pipeline(
        "crop_off",
        "24",
        LETTERBOX,
        &[],
        crate::config::VideoConfig::default(),
    );
    assert!(
        matches!(
            result,
            super::FullEncodeResult::SuccessWithVmaf {
                source_deleted: true,
                keep_reason: None,
                ..
            }
        ),
        "{result:?}"
    );
    assert!(!input.exists());
    assert_eq!(probe(&output, "stream=width,height"), vec!["320,240"]);
    assert_eq!(
        reported,
        Some(crate::analyzer::picture::PictureFilter::default())
    );
    let _ = std::fs::remove_dir_all(output.parent().unwrap());
}

/// An interlaced clip is deinterlaced into one frame per source frame, keeps
/// its source, and passes VMAF.
#[test]
fn an_interlaced_source_is_deinterlaced_frame_for_frame_and_passes_vmaf() {
    if !can_run_picture_pipeline() {
        eprintln!("skipping: this FFmpeg cannot build the fixture, encode AV1 or score VMAF");
        return;
    }
    let video = crate::config::VideoConfig {
        deinterlace: true,
        ..crate::config::VideoConfig::default()
    };
    let (result, input, output, reported) =
        run_picture_pipeline("deint", "50", INTERLACE, INTERLACED_FLAGS, video);
    assert_eq!(
        reported.map(|p| p.fields),
        Some(crate::analyzer::picture::FieldTreatment::Deinterlace {
            top_field_first: true
        })
    );
    assert!(
        matches!(
            result,
            super::FullEncodeResult::SuccessWithVmaf {
                keep_reason: Some(super::KeepReason::PictureProcessed),
                ..
            }
        ),
        "{result:?}"
    );
    assert_eq!(frame_count(&output), frame_count(&input));
    let _ = std::fs::remove_dir_all(output.parent().unwrap());
}

/// A 3:2 telecined clip has its film frames restored, four in every five,
/// and passes VMAF against a reference restored the same way.
#[test]
fn a_telecined_source_is_inverse_telecined_and_verified() {
    if !can_run_picture_pipeline() {
        eprintln!("skipping: this FFmpeg cannot build the fixture, encode AV1 or score VMAF");
        return;
    }
    let video = crate::config::VideoConfig {
        deinterlace: true,
        inverse_telecine: true,
        ..crate::config::VideoConfig::default()
    };
    let (result, input, output, reported) =
        run_picture_pipeline("ivtc", "24000/1001", TELECINE, INTERLACED_FLAGS, video);
    assert_eq!(
        reported.map(|p| p.fields),
        Some(crate::analyzer::picture::FieldTreatment::InverseTelecine)
    );
    assert!(
        matches!(
            result,
            super::FullEncodeResult::SuccessWithVmaf {
                keep_reason: Some(super::KeepReason::PictureProcessed),
                ..
            }
        ),
        "{result:?}"
    );
    assert_eq!(frame_count(&output) * 5, frame_count(&input) * 4);
    let _ = std::fs::remove_dir_all(output.parent().unwrap());
}

/// Detection on real clips: the letterbox, the field parity and the
/// telecine pattern.
#[test]
fn detection_reads_real_letterboxes_interlacing_and_telecine() {
    use crate::analyzer::picture::{Crop, FieldTreatment, PictureRequest, detect};
    if !(DependencyStatus::check() && DependencyStatus::encoder_available("libx264")) {
        eprintln!("skipping: this FFmpeg cannot build the fixtures");
        return;
    }
    let dir = std::env::temp_dir().join(format!("av1c_e2e_detect_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cancel = AtomicBool::new(false);
    let all = PictureRequest {
        crop: true,
        deinterlace: true,
        inverse_telecine: true,
    };
    let detect_in = |path: &Path| {
        let path = path.to_str().unwrap();
        let order = crate::analyzer::ffprobe::probe_field_order(path, &cancel);
        detect(path, 320, 240, 4.0, order.as_deref(), all, &cancel).expect("detection runs")
    };

    let letterboxed = detect_in(&make_picture_fixture(&dir, "24", LETTERBOX, &[]));
    assert_eq!(
        letterboxed.crop,
        Some(Crop {
            width: 320,
            height: 160,
            x: 0,
            y: 40,
        })
    );
    assert_eq!(letterboxed.fields, FieldTreatment::None);

    let interlaced = detect_in(&make_picture_fixture(
        &dir,
        "50",
        INTERLACE,
        INTERLACED_FLAGS,
    ));
    assert_eq!(interlaced.crop, None);
    assert_eq!(
        interlaced.fields,
        FieldTreatment::Deinterlace {
            top_field_first: true
        }
    );

    let telecined = detect_in(&make_picture_fixture(
        &dir,
        "24000/1001",
        TELECINE,
        INTERLACED_FLAGS,
    ));
    assert_eq!(telecined.fields, FieldTreatment::InverseTelecine);

    let _ = std::fs::remove_dir_all(&dir);
}

/// What an automatic-CRF pipeline run reported: the search progress and the
/// quality value of each encode, in order.
#[derive(Default)]
struct AutoReports {
    searching: Vec<f64>,
    crfs: Vec<u8>,
}

/// Runs the full pipeline in automatic CRF mode against a fresh video-only
/// clip. `None` when this machine cannot encode AV1 and score VMAF.
fn run_auto_pipeline(
    name: &str,
    threshold: f64,
    delete_source: bool,
    mut on_before_vmaf: impl FnMut(&Path, &Path) + Send + 'static,
) -> Option<(super::FullEncodeResult, PathBuf, PathBuf, AutoReports)> {
    use std::sync::{Arc, Mutex};
    if !(DependencyStatus::check()
        && DependencyStatus::encoder_available("libsvtav1")
        && DependencyStatus::vmaf_available())
    {
        eprintln!("skipping: this FFmpeg cannot encode AV1 and score VMAF");
        return None;
    }
    let dir = std::env::temp_dir().join(format!("av1c_e2e_auto_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let Some(input) = make_video_fixture(&dir) else {
        eprintln!("skipping: could not build the fixture clip");
        let _ = std::fs::remove_dir_all(&dir);
        return None;
    };
    let output = dir.join("out.mkv");
    let mut config = AppConfig {
        encoder: Encoder::SvtAv1,
        ..AppConfig::default()
    };
    config.performance.svt_preset = 12;
    config.quality.vmaf_enabled = true;
    config.quality.vmaf_threshold = threshold;
    config.quality.delete_source_on_success = delete_source;
    config.quality.crf_mode = crate::config::CrfMode::Auto;

    let reports = Arc::new(Mutex::new(AutoReports::default()));
    let (searching, crfs) = (Arc::clone(&reports), Arc::clone(&reports));
    let identity = crate::queue::SourceIdentity::from_path(&input).unwrap();
    let (hook_input, hook_output) = (input.clone(), output.clone());
    let result = super::run_encoding_pipeline(
        input.to_str().unwrap(),
        output.to_str().unwrap(),
        &identity,
        &metadata_for(&input),
        crate::tracks::OutputTracks::default(),
        DvMode::ToHdr10,
        false,
        Vec::new(),
        false,
        VideoCodec::Av1,
        &config,
        super::PipelineHooks {
            searching: Some(Box::new(move |percent| {
                searching.lock().unwrap().searching.push(percent);
            })),
            crf: Some(Box::new(move |value| crfs.lock().unwrap().crfs.push(value))),
            before_vmaf: Some(Box::new(move || on_before_vmaf(&hook_input, &hook_output))),
            ..super::PipelineHooks::default()
        },
        &AtomicBool::new(false),
    );
    let reports = std::mem::take(&mut *reports.lock().unwrap());
    Some((result, input, output, reports))
}

/// The presets-table value of the fixture clip, which is SD.
fn fixture_table_crf() -> u8 {
    crate::config::EncodingPresetsConfig::default().sd.crf
}

/// Replaces `output` with a blurred, downscaled H.264 encode of `input`,
/// which scores far below any useful threshold.
fn replace_with_blurred_encode(input: &Path, output: &Path) {
    let blurred = output.with_extension("blurred.mkv");
    let built = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
        .arg(input)
        .args([
            "-vf",
            "scale=40:30,boxblur=4,scale=320:240",
            "-c:v",
            "libx264",
        ])
        .arg(&blurred)
        .status()
        .is_ok_and(|status| status.success());
    assert!(built, "ffmpeg builds the blurred replacement");
    std::fs::rename(&blurred, output).unwrap();
}

/// The search runs on samples before the encode, reports its progress from
/// zero to done, and the encode uses a value inside the search range that
/// then passes the full check.
#[test]
fn automatic_crf_searches_before_encoding_and_passes() {
    let Some((result, input, output, reports)) = run_auto_pipeline("pass", 80.0, false, |_, _| {})
    else {
        return;
    };
    assert!(
        matches!(result, super::FullEncodeResult::SuccessWithVmaf { .. }),
        "{result:?}"
    );
    assert_eq!(reports.searching.first(), Some(&0.0));
    assert_eq!(reports.searching.last(), Some(&100.0));
    assert_eq!(reports.crfs.len(), 1, "one encode: {:?}", reports.crfs);
    let (lo, hi) = super::crf_search::search_range(fixture_table_crf(), 63);
    assert!((lo..=hi).contains(&reports.crfs[0]), "{:?}", reports.crfs);
    assert!(output.exists());
    let _ = std::fs::remove_dir_all(input.parent().unwrap());
}

/// When no searched value meets the threshold, the encode runs once at the
/// lowest value searched and is not redone.
#[test]
fn an_unreachable_threshold_encodes_once_at_the_lowest_searched_value() {
    let Some((result, input, _, reports)) =
        run_auto_pipeline("unreachable", 101.0, false, |_, _| {})
    else {
        return;
    };
    assert!(
        matches!(result, super::FullEncodeResult::QualityWarning { .. }),
        "{result:?}"
    );
    let (lo, _) = super::crf_search::search_range(fixture_table_crf(), 63);
    assert_eq!(reports.crfs, vec![lo]);
    let _ = std::fs::remove_dir_all(input.parent().unwrap());
}

/// A full output that misses the threshold after a passing search is
/// re-encoded once, lower by the retry step, and the redone output passes.
#[test]
fn a_failed_full_check_is_redone_once_at_a_lower_crf() {
    let mut first = true;
    let Some((result, input, output, reports)) =
        run_auto_pipeline("retry", 80.0, false, move |input, output| {
            if std::mem::take(&mut first) {
                replace_with_blurred_encode(input, output);
            }
        })
    else {
        return;
    };
    assert!(
        matches!(result, super::FullEncodeResult::SuccessWithVmaf { .. }),
        "{result:?}"
    );
    assert_eq!(reports.crfs.len(), 2, "{:?}", reports.crfs);
    assert_eq!(
        reports.crfs[1],
        reports.crfs[0] - super::crf_search::RETRY_STEP
    );
    assert!(output.exists());
    assert!(input.exists(), "deletion is off");
    let _ = std::fs::remove_dir_all(input.parent().unwrap());
}

/// With deletion on, an output that is no longer the file the encoder wrote
/// is neither removed for the re-encode nor allowed to delete the source.
#[test]
fn a_replaced_output_is_not_redone_and_keeps_the_source() {
    let Some((result, input, output, reports)) =
        run_auto_pipeline("replaced", 80.0, true, replace_with_blurred_encode)
    else {
        return;
    };
    assert!(
        matches!(result, super::FullEncodeResult::QualityWarning { .. }),
        "{result:?}"
    );
    assert_eq!(reports.crfs.len(), 1, "{:?}", reports.crfs);
    assert!(output.exists(), "the replaced output is left alone");
    assert!(input.exists());
    let _ = std::fs::remove_dir_all(input.parent().unwrap());
}

/// Fixed mode never searches: the encode uses the presets-table value.
#[test]
fn fixed_crf_encodes_at_the_presets_value_without_searching() {
    use std::sync::{Arc, Mutex};
    let cancel = std::sync::Arc::new(AtomicBool::new(false));
    if !(DependencyStatus::check()
        && DependencyStatus::encoder_available("libsvtav1")
        && DependencyStatus::vmaf_available())
    {
        eprintln!("skipping: this FFmpeg cannot encode AV1 and score VMAF");
        return;
    }
    let dir = std::env::temp_dir().join(format!("av1c_e2e_fixed_crf_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let Some(input) = make_video_fixture(&dir) else {
        eprintln!("skipping: could not build the fixture clip");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };
    let mut config = AppConfig::default();
    config.performance.svt_preset = 12;
    config.quality.vmaf_threshold = 101.0;
    let reports = Arc::new(Mutex::new(AutoReports::default()));
    let (searching, crfs) = (Arc::clone(&reports), Arc::clone(&reports));
    let result = super::run_encoding_pipeline(
        input.to_str().unwrap(),
        dir.join("out.mkv").to_str().unwrap(),
        &crate::queue::SourceIdentity::from_path(&input).unwrap(),
        &metadata_for(&input),
        crate::tracks::OutputTracks::default(),
        DvMode::ToHdr10,
        false,
        Vec::new(),
        false,
        VideoCodec::Av1,
        &config,
        super::PipelineHooks {
            searching: Some(Box::new(move |percent| {
                searching.lock().unwrap().searching.push(percent);
            })),
            crf: Some(Box::new(move |value| crfs.lock().unwrap().crfs.push(value))),
            ..super::PipelineHooks::default()
        },
        &cancel,
    );
    assert!(
        matches!(result, super::FullEncodeResult::QualityWarning { .. }),
        "{result:?}"
    );
    let reports = reports.lock().unwrap();
    assert_eq!(reports.searching, Vec::<f64>::new());
    assert_eq!(reports.crfs, vec![fixture_table_crf()]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A cancel during the CRF search ends the job as cancelled before any
/// encode, leaving no output behind and the source in place.
#[test]
fn a_cancel_during_the_crf_search_encodes_nothing() {
    use std::sync::{Arc, Mutex};
    if !(DependencyStatus::check()
        && DependencyStatus::encoder_available("libsvtav1")
        && DependencyStatus::vmaf_available())
    {
        eprintln!("skipping: this FFmpeg cannot encode AV1 and score VMAF");
        return;
    }
    let dir = std::env::temp_dir().join(format!("av1c_e2e_auto_cancel_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let Some(input) = make_video_fixture(&dir) else {
        eprintln!("skipping: could not build the fixture clip");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };
    let output = dir.join("out.mkv");
    let mut config = AppConfig::default();
    config.performance.svt_preset = 12;
    config.quality.delete_source_on_success = true;
    config.quality.crf_mode = crate::config::CrfMode::Auto;
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&cancel);
    let crfs = Arc::new(Mutex::new(Vec::new()));
    let crfs_into = Arc::clone(&crfs);
    let result = super::run_encoding_pipeline(
        input.to_str().unwrap(),
        output.to_str().unwrap(),
        &crate::queue::SourceIdentity::from_path(&input).unwrap(),
        &metadata_for(&input),
        crate::tracks::OutputTracks::default(),
        DvMode::ToHdr10,
        false,
        Vec::new(),
        false,
        VideoCodec::Av1,
        &config,
        super::PipelineHooks {
            searching: Some(Box::new(move |percent| {
                if percent > 0.0 {
                    flag.store(true, std::sync::atomic::Ordering::Release);
                }
            })),
            crf: Some(Box::new(move |value| crfs_into.lock().unwrap().push(value))),
            ..super::PipelineHooks::default()
        },
        &cancel,
    );
    assert!(
        matches!(result, super::FullEncodeResult::Cancelled),
        "{result:?}"
    );
    assert_eq!(*crfs.lock().unwrap(), Vec::<u8>::new());
    assert!(!output.exists());
    assert!(input.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A remux copies the video and reports no CRF, also in automatic mode.
#[test]
fn a_remux_reports_no_crf() {
    use std::sync::{Arc, Mutex};
    if !DependencyStatus::check() {
        eprintln!("skipping: ffmpeg/ffprobe not available");
        return;
    }
    let dir = std::env::temp_dir().join(format!("av1c_e2e_remux_crf_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let Some(input) = make_video_fixture(&dir) else {
        eprintln!("skipping: could not build the fixture clip");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };
    let mut config = AppConfig::default();
    config.quality.crf_mode = crate::config::CrfMode::Auto;
    let reports = Arc::new(Mutex::new(AutoReports::default()));
    let (searching, crfs) = (Arc::clone(&reports), Arc::clone(&reports));
    let result = super::run_encoding_pipeline(
        input.to_str().unwrap(),
        dir.join("out_remux.mkv").to_str().unwrap(),
        &crate::queue::SourceIdentity::from_path(&input).unwrap(),
        &metadata_for(&input),
        crate::tracks::OutputTracks::default(),
        DvMode::ToHdr10,
        true,
        Vec::new(),
        false,
        VideoCodec::Av1,
        &config,
        super::PipelineHooks {
            searching: Some(Box::new(move |percent| {
                searching.lock().unwrap().searching.push(percent);
            })),
            crf: Some(Box::new(move |value| crfs.lock().unwrap().crfs.push(value))),
            ..super::PipelineHooks::default()
        },
        &AtomicBool::new(false),
    );
    assert!(
        matches!(result, super::FullEncodeResult::Success),
        "{result:?}"
    );
    let reports = reports.lock().unwrap();
    assert_eq!(reports.crfs, Vec::<u8>::new());
    assert_eq!(reports.searching, Vec::<f64>::new());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Writes an x265 `dhdr10-info` file describing one 24-frame scene.
fn write_hdr10_plus_json(path: &Path) {
    let scenes: Vec<serde_json::Value> = (0..24)
        .map(|frame| {
            serde_json::json!({
                "BezierCurveData": {
                    "Anchors": [256, 512, 768, 1000, 1500, 2000, 2500, 3000, 3500],
                    "KneePointX": 100,
                    "KneePointY": 200
                },
                "LuminanceParameters": {
                    "AverageRGB": 1000,
                    "LuminanceDistributions": {
                        "DistributionIndex": [1, 5, 10, 25, 50, 75, 90, 95, 99],
                        "DistributionValues": [10, 20, 30, 40, 50, 60, 70, 80, 90]
                    },
                    "MaxScl": [4000, 3000, 2000]
                },
                "NumberOfWindows": 1,
                "TargetedSystemDisplayMaximumLuminance": 400,
                "SceneFrameIndex": frame,
                "SceneId": 0,
                "SequenceFrameIndex": frame
            })
        })
        .collect();
    let info = serde_json::json!({
        "JSONInfo": { "HDR10plusProfile": "B", "Version": "1.0" },
        "SceneInfo": scenes,
        "SceneInfoSummary": { "SceneFirstFrameIndex": [0], "SceneFrameNumbers": [24] },
        "ToolInfo": { "Tool": "av1converter tests", "Version": "1" }
    });
    std::fs::write(path, info.to_string()).unwrap();
}

/// A one-second 10-bit PQ HEVC clip in `dir` with HDR10 static metadata, and
/// HDR10+ dynamic metadata when `dynamic` is set. `None` when this `FFmpeg`
/// cannot build it.
fn make_pq_fixture(dir: &Path, dynamic: bool) -> Option<PathBuf> {
    let path = dir.join(if dynamic {
        "hdr10plus.mkv"
    } else {
        "hdr10.mkv"
    });
    let mut x265 = "hdr10=1:hdr10-opt=1:colorprim=bt2020:transfer=smpte2084:\
                    colormatrix=bt2020nc:master-display=G(13250,34500)B(7500,3000)\
                    R(34000,16000)WP(15635,16450)L(10000000,1):max-cll=1000,400:\
                    log-level=error"
        .to_string();
    if dynamic {
        let json = dir.join("hdr10plus.json");
        write_hdr10_plus_json(&json);
        x265.push_str(":dhdr10-info=");
        x265.push_str(json.to_str()?);
    }
    Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=320x240:rate=24:duration=1",
            "-pix_fmt",
            "yuv420p10le",
            "-c:v",
            "libx265",
            "-x265-params",
            &x265,
        ])
        .arg(&path)
        .status()
        .is_ok_and(|status| status.success())
        .then_some(path)
}

/// Whether ffprobe itself reports HDR10+ on the first frame of `path`.
fn ffprobe_sees_hdr10_plus(path: &Path) -> bool {
    probe_first_frame_side_data(path).contains("SMPTE2094-40")
}

/// `ffprobe -show_entries frame_side_data_list` for the first frame of `path`.
fn probe_first_frame_side_data(path: &Path) -> String {
    let output = Command::new("ffprobe")
        .args([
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
        ])
        .arg(path)
        .output()
        .expect("ffprobe runs");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// A fresh directory holding an HDR10+ clip and a plain HDR10 clip. `None`
/// when this `FFmpeg` or its x265 cannot write HDR10+.
fn hdr10_plus_fixtures(name: &str) -> Option<(PathBuf, PathBuf, PathBuf)> {
    if !(DependencyStatus::check() && DependencyStatus::encoder_available("libx265")) {
        eprintln!("skipping: this FFmpeg has no libx265");
        return None;
    }
    let dir = std::env::temp_dir().join(format!("av1c_e2e_hdr10p_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let fixtures = make_pq_fixture(&dir, true).zip(make_pq_fixture(&dir, false));
    match fixtures {
        Some((plus, plain)) if ffprobe_sees_hdr10_plus(&plus) => Some((dir, plus, plain)),
        _ => {
            eprintln!("skipping: this x265 cannot write HDR10+ dynamic metadata");
            let _ = std::fs::remove_dir_all(&dir);
            None
        }
    }
}

#[test]
fn analysis_finds_hdr10_plus_on_a_real_clip_and_not_on_plain_hdr10() {
    let Some((dir, plus, plain)) = hdr10_plus_fixtures("analyze") else {
        return;
    };
    let cancel = AtomicBool::new(false);
    let found = crate::analyzer::analyze(plus.to_str().unwrap(), &cancel)
        .unwrap()
        .metadata;
    assert_eq!(found.hdr_type, HdrType::Pq);
    assert!(found.hdr10_plus);
    assert_eq!(found.hdr_string(), "HDR10+");
    let hdr10 = found
        .hdr10_static
        .expect("static metadata on the first frame");
    assert_eq!((hdr10.max_cll, hdr10.max_fall), (1000, 400));

    let without = crate::analyzer::analyze(plain.to_str().unwrap(), &cancel)
        .unwrap()
        .metadata;
    assert_eq!(without.hdr_type, HdrType::Pq);
    assert!(!without.hdr10_plus);
    assert_eq!(without.hdr_string(), "HDR10");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Encodes `input` with source deletion on and a VMAF threshold of 1, so
/// every encode passes. `None` when this machine cannot encode AV1 and score
/// VMAF.
fn run_hdr10_plus_pipeline(
    input: &Path,
    delete_hdr10plus_source: bool,
) -> Option<(super::FullEncodeResult, PathBuf)> {
    if !(DependencyStatus::encoder_available("libsvtav1") && DependencyStatus::vmaf_available()) {
        eprintln!("skipping: this FFmpeg cannot encode AV1 and score VMAF");
        return None;
    }
    let cancel = AtomicBool::new(false);
    let metadata = crate::analyzer::analyze(input.to_str().unwrap(), &cancel)
        .unwrap()
        .metadata;
    let output = input.with_file_name("out.mkv");
    let mut config = AppConfig {
        encoder: Encoder::SvtAv1,
        ..AppConfig::default()
    };
    config.quality.vmaf_enabled = true;
    config.quality.vmaf_threshold = 1.0;
    config.quality.delete_source_on_success = true;
    config.video.delete_hdr10plus_source = delete_hdr10plus_source;
    let identity = crate::queue::SourceIdentity::from_path(input).unwrap();
    let result = super::run_encoding_pipeline(
        input.to_str().unwrap(),
        output.to_str().unwrap(),
        &identity,
        &metadata,
        crate::tracks::OutputTracks::default(),
        DvMode::ToHdr10,
        false,
        Vec::new(),
        false,
        VideoCodec::Av1,
        &config,
        super::PipelineHooks::default(),
        &cancel,
    );
    Some((result, output))
}

#[test]
fn an_hdr10_plus_source_is_kept_after_a_passing_score() {
    let Some((dir, plus, _)) = hdr10_plus_fixtures("keep") else {
        return;
    };
    let Some((result, output)) = run_hdr10_plus_pipeline(&plus, false) else {
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };
    assert!(
        matches!(
            result,
            super::FullEncodeResult::SuccessWithVmaf {
                source_deleted: false,
                keep_reason: Some(super::KeepReason::Hdr10PlusDropped),
                ..
            }
        ),
        "{result:?}"
    );
    assert!(plus.exists());
    assert!(output.exists());

    let ledger = std::fs::read_to_string(super::ledger_path()).unwrap();
    let recorded: serde_json::Value = serde_json::from_str(ledger.lines().next().unwrap()).unwrap();
    assert_eq!(recorded["action"], serde_json::json!("kept"));
    assert_eq!(recorded["reason"], serde_json::json!("Hdr10PlusDropped"));

    let _ = std::fs::remove_dir_all(super::ledger_dir());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_hdr10_plus_source_is_deleted_when_allowed() {
    let Some((dir, plus, _)) = hdr10_plus_fixtures("allow") else {
        return;
    };
    let Some((result, output)) = run_hdr10_plus_pipeline(&plus, true) else {
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };
    assert!(
        matches!(
            result,
            super::FullEncodeResult::SuccessWithVmaf {
                source_deleted: true,
                keep_reason: None,
                ..
            }
        ),
        "{result:?}"
    );
    assert!(!plus.exists());
    assert!(output.exists());
    let _ = std::fs::remove_dir_all(super::ledger_dir());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_plain_hdr10_source_is_deleted_after_a_passing_score() {
    let Some((dir, _, plain)) = hdr10_plus_fixtures("plain") else {
        return;
    };
    let Some((result, _)) = run_hdr10_plus_pipeline(&plain, false) else {
        let _ = std::fs::remove_dir_all(&dir);
        return;
    };
    assert!(
        matches!(
            result,
            super::FullEncodeResult::SuccessWithVmaf {
                source_deleted: true,
                keep_reason: None,
                ..
            }
        ),
        "{result:?}"
    );
    assert!(!plain.exists());
    let _ = std::fs::remove_dir_all(super::ledger_dir());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A video whose container names a codec that `FFmpeg` knows but cannot decode.
#[test]
fn a_source_without_a_decoder_stops_at_analysis_and_again_before_encoding() {
    if !DependencyStatus::check() || DependencyStatus::require_decoder("avs3").is_ok() {
        eprintln!("skipping: no FFmpeg, or one that decodes AVS3");
        return;
    }
    let dir = std::env::temp_dir().join(format!("av1c_no_decoder_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("film.avi");
    let made = Command::new("ffmpeg")
        .args(["-v", "error", "-f", "lavfi", "-i"])
        .args(["testsrc2=size=64x64:rate=5:duration=1", "-c:v", "mpeg4"])
        .arg(&input)
        .status()
        .unwrap();
    assert!(made.success());
    let mut bytes = std::fs::read(&input).unwrap();
    while let Some(at) = bytes.windows(4).position(|tag| tag == b"FMP4") {
        bytes[at..at + 4].copy_from_slice(b"AVS3");
    }
    std::fs::write(&input, &bytes).unwrap();

    let cancel = AtomicBool::new(false);
    let analysis = crate::analyzer::analyze(input.to_str().unwrap(), &cancel);
    assert!(
        matches!(&analysis, Err(AppError::MissingDecoder { codec, .. }) if codec == "AVS3"),
        "{analysis:?}"
    );

    let metadata = VideoMetadata {
        codec_name: "avs3".to_string(),
        ..metadata_for(&input)
    };
    let output = dir.join("out.mkv");
    let config = AppConfig::default();
    let result = super::run_encoding_pipeline(
        input.to_str().unwrap(),
        output.to_str().unwrap(),
        &crate::queue::SourceIdentity::from_path(&input).unwrap(),
        &metadata,
        crate::tracks::OutputTracks::default(),
        DvMode::ToHdr10,
        false,
        Vec::new(),
        false,
        VideoCodec::Av1,
        &config,
        super::PipelineHooks::default(),
        &cancel,
    );
    let expected = analysis.unwrap_err().message(config.language);
    assert!(
        matches!(&result, super::FullEncodeResult::Error(e) if *e == expected),
        "the encode must stop with the same explanation"
    );
    assert!(!output.exists());
    assert_eq!(std::fs::read(&input).unwrap(), bytes);
    let _ = std::fs::remove_dir_all(&dir);
}

/// An SDR film with AV1 video, AAC, SRT subtitles, chapters and a font.
fn make_av1_film(dir: &Path) -> PathBuf {
    let write = |name: &str, text: &str| {
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_string_lossy().into_owned()
    };
    let subtitles = write("cues.srt", "1\n00:00:00,000 --> 00:00:00,800\nHello\n\n");
    let chapters = write(
        "chapters.txt",
        ";FFMETADATA1\n[CHAPTER]\nTIMEBASE=1/1000\nSTART=0\nEND=500\ntitle=One\n\
         [CHAPTER]\nTIMEBASE=1/1000\nSTART=500\nEND=1000\ntitle=Two\n",
    );
    let font = write("font.ttf", "not really a font");
    let film = dir.join("film.mkv");
    ffmpeg_writes(
        &[
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=320x240:rate=24:duration=1",
            "-f",
            "lavfi",
            "-i",
            "sine=duration=1",
            "-i",
            &subtitles,
            "-i",
            &chapters,
            "-map",
            "0",
            "-map",
            "1",
            "-map",
            "2",
            "-map_metadata",
            "3",
            "-map_chapters",
            "3",
            "-c:v",
            "libsvtav1",
            "-preset",
            "12",
            "-crf",
            "20",
            "-c:a",
            "aac",
            "-c:s",
            "srt",
            "-attach",
            &font,
            "-metadata:s:t",
            "mimetype=font/ttf",
        ],
        &film,
    );
    film
}

/// How the verification of an H.266 encode is made to end.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Verification {
    Passes,
    Off,
    LowScore,
    Breaks,
    Cancelled,
}

#[test]
#[allow(clippy::too_many_lines)]
fn vvc_movies_keep_sources_for_every_verification_outcome() {
    use super::FullEncodeResult;
    use std::sync::{Arc, Mutex};
    if !(DependencyStatus::check()
        && ["libvvenc", "libsvtav1"]
            .iter()
            .all(|name| DependencyStatus::encoder_available(name))
        && DependencyStatus::require_decoder("av1").is_ok()
        && DependencyStatus::vmaf_available())
    {
        eprintln!("skipping: this FFmpeg cannot encode H.266, read AV1 and score VMAF");
        return;
    }
    let dir = std::env::temp_dir().join(format!("av1c_e2e_vvc_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let input = make_av1_film(&dir);
    let before = std::fs::read(&input).unwrap();
    let analysis =
        crate::analyzer::ffprobe::analyze(input.to_str().unwrap(), &AtomicBool::new(false))
            .unwrap();
    assert_eq!(analysis.metadata.codec_name, "av1");
    let selection = TrackSelection {
        audio_indices: vec![0],
        ..TrackSelection::default()
    };

    for (container, verification) in [
        ("mkv", Verification::Passes),
        ("mp4", Verification::Passes),
        ("mkv", Verification::Off),
        ("mkv", Verification::LowScore),
        ("mp4", Verification::Breaks),
        ("mkv", Verification::Cancelled),
    ] {
        let case = format!("{container} {verification:?}");
        let output = dir.join(format!("out_{verification:?}.{container}"));
        let mut config = AppConfig {
            encoder: Encoder::Vvenc,
            vvc: crate::config::VvcConfig { qp: 28, preset: 0 },
            ..AppConfig::default()
        };
        config.quality.vmaf_enabled = verification != Verification::Off;
        config.quality.vmaf_threshold = if verification == Verification::LowScore {
            90.0
        } else {
            50.0
        };
        config.quality.delete_source_on_success = true;
        config.quality.crf_mode = crate::config::CrfMode::Auto;

        let subtitles = crate::tracks::selected_subtitles(&analysis.subtitle_tracks, &[0]);
        let mut tracks = selection.resolve_for(&analysis.audio_tracks, &config.audio, &output);
        tracks.subtitle_indices = vec![0];
        let reports = Arc::new(Mutex::new(AutoReports::default()));
        let (searching, crfs) = (Arc::clone(&reports), Arc::clone(&reports));
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancel);
        let (source, encoded) = (input.clone(), output.clone());
        let result = super::run_encoding_pipeline(
            input.to_str().unwrap(),
            output.to_str().unwrap(),
            &analysis.source_identity,
            &analysis.metadata,
            tracks,
            DvMode::ToHdr10,
            false,
            crate::tracks::subtitle_codecs_for(&output, &subtitles),
            false,
            VideoCodec::Vvc,
            &config,
            super::PipelineHooks {
                searching: Some(Box::new(move |percent| {
                    searching.lock().unwrap().searching.push(percent);
                })),
                crf: Some(Box::new(move |value| crfs.lock().unwrap().crfs.push(value))),
                before_vmaf: Some(Box::new(move || match verification {
                    Verification::LowScore => replace_with_blurred_encode(&source, &encoded),
                    Verification::Breaks => std::fs::write(&encoded, b"not a video").unwrap(),
                    Verification::Cancelled => {
                        flag.store(true, std::sync::atomic::Ordering::Release);
                    }
                    Verification::Passes | Verification::Off => {}
                })),
                ..super::PipelineHooks::default()
            },
            &cancel,
        );

        let expected = match verification {
            Verification::Passes => matches!(
                &result,
                FullEncodeResult::SuccessWithVmaf { vmaf, source_deleted: false, .. }
                    if vmaf.score >= 50.0 && vmaf.min_score >= 50.0
            ),
            Verification::Off => matches!(result, FullEncodeResult::Success),
            Verification::LowScore => matches!(result, FullEncodeResult::QualityWarning { .. }),
            Verification::Breaks => matches!(result, FullEncodeResult::VmafFailed { .. }),
            Verification::Cancelled => matches!(result, FullEncodeResult::Cancelled),
        };
        assert!(expected, "{case}: {result:?}");
        assert_eq!(std::fs::read(&input).unwrap(), before, "{case}");
        let reports = std::mem::take(&mut *reports.lock().unwrap());
        assert_eq!(reports.searching, Vec::<f64>::new(), "{case}");
        assert_eq!(reports.crfs, [28], "{case}");

        if matches!(verification, Verification::Passes | Verification::Off) {
            let codecs = probe(&output, "stream=codec_name");
            let subtitle = if container == "mp4" {
                "mov_text"
            } else {
                "subrip"
            };
            assert_eq!(codecs[..3], ["vvc", "aac", subtitle], "{case}");
            assert_eq!(probe(&output, "chapter=start_time").len(), 2, "{case}");
            assert_eq!(
                probe(&output, "stream=codec_type").contains(&"attachment".to_string()),
                container == "mkv",
                "{case}"
            );
            assert_eq!(frame_count(&output), 24, "{case}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A one-second 10-bit HLG clip in `dir`.
fn make_hlg_fixture(dir: &Path) -> PathBuf {
    let path = dir.join("hlg.mkv");
    ffmpeg_writes(
        &[
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=320x240:rate=24:duration=1",
            "-pix_fmt",
            "yuv420p10le",
            "-c:v",
            "libx265",
            "-x265-params",
            "colorprim=bt2020:transfer=arib-std-b67:colormatrix=bt2020nc:log-level=error",
        ],
        &path,
    );
    path
}

#[test]
fn vvc_keeps_hdr10_and_hlg() {
    if !(DependencyStatus::encoder_available("libvvenc") && DependencyStatus::vmaf_available()) {
        eprintln!("skipping: this FFmpeg cannot encode H.266 and score VMAF");
        return;
    }
    let Some((dir, plus, plain)) = hdr10_plus_fixtures("vvc") else {
        return;
    };
    let hlg = make_hlg_fixture(&dir);
    let cancel = AtomicBool::new(false);
    for (input, transfer) in [
        (&plain, "smpte2084"),
        (&plus, "smpte2084"),
        (&hlg, "arib-std-b67"),
    ] {
        let before = std::fs::read(input).unwrap();
        let analysis = crate::analyzer::analyze(input.to_str().unwrap(), &cancel).unwrap();
        for container in ["mkv", "mp4"] {
            let output = input.with_extension(format!("out.{container}"));
            let mut config = AppConfig {
                encoder: Encoder::Vvenc,
                vvc: crate::config::VvcConfig { qp: 24, preset: 0 },
                ..AppConfig::default()
            };
            config.quality.vmaf_enabled = true;
            config.quality.vmaf_threshold = 1.0;
            config.quality.delete_source_on_success = true;
            config.video.delete_hdr10plus_source = true;
            let result = super::run_encoding_pipeline(
                input.to_str().unwrap(),
                output.to_str().unwrap(),
                &analysis.source_identity,
                &analysis.metadata,
                crate::tracks::OutputTracks::default(),
                DvMode::ToHdr10,
                false,
                Vec::new(),
                false,
                VideoCodec::Vvc,
                &config,
                super::PipelineHooks::default(),
                &cancel,
            );
            let case = output.display();
            assert!(
                matches!(
                    result,
                    super::FullEncodeResult::SuccessWithVmaf {
                        source_deleted: false,
                        ..
                    }
                ),
                "{case}: {result:?}"
            );
            assert_eq!(std::fs::read(input).unwrap(), before, "{case}");
            assert_eq!(probe(&output, "stream=codec_name"), ["vvc"], "{case}");
            assert_eq!(probe(&output, "stream=pix_fmt"), ["yuv420p10le"], "{case}");
            assert_eq!(
                probe(&output, "stream=color_transfer"),
                [transfer],
                "{case}"
            );
            assert_eq!(frame_count(&output), 24, "{case}");

            // The bare video stream has no container to carry the metadata.
            let raw = output.with_extension("266");
            ffmpeg_writes(&["-i", output.to_str().unwrap(), "-c", "copy"], &raw);
            let side_data = probe_first_frame_side_data(&raw);
            let is_pq = transfer == "smpte2084";
            for text in [
                "\"max_luminance\": \"10000000/10000\"",
                "\"max_content\": 1000",
            ] {
                assert_eq!(side_data.contains(text), is_pq, "{case}: {side_data}");
            }
            assert!(!side_data.contains("SMPTE2094-40"), "{case}: {side_data}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn vvc_profile_5_failure_keeps_the_source() {
    let dir = std::env::temp_dir().join(format!("av1c_e2e_vvc_p5_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("film.mkv");
    std::fs::write(&input, b"not a video").unwrap();
    let output = dir.join("film_vvc.mkv");
    let mut metadata = fixture_metadata(1.0);
    metadata.hdr_type = HdrType::DolbyVision;
    metadata.dv_profile = Some(5);
    let mut config = AppConfig {
        encoder: Encoder::Vvenc,
        ..AppConfig::default()
    };
    config.quality.delete_source_on_success = true;
    let result = super::run_encoding_pipeline(
        input.to_str().unwrap(),
        output.to_str().unwrap(),
        &crate::queue::SourceIdentity::from_path(&input).unwrap(),
        &metadata,
        crate::tracks::OutputTracks::default(),
        DvMode::ToHdr10,
        false,
        Vec::new(),
        false,
        VideoCodec::Vvc,
        &config,
        super::PipelineHooks::default(),
        &AtomicBool::new(false),
    );
    let refusal = crate::i18n::t(config.language, crate::i18n::Msg::ErrExperimentalSource);
    assert!(
        matches!(&result, super::FullEncodeResult::Error(error) if error != refusal),
        "{result:?}"
    );
    assert_eq!(std::fs::read(&input).unwrap(), b"not a video");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

/// `FFmpeg` does not tell `VVenC` that a picture uses the full range, so the
/// output is written, and tagged, in limited range.
#[test]
fn vvc_writes_full_range_sources_in_limited_range() {
    if !(DependencyStatus::encoder_available("libvvenc")
        && DependencyStatus::encoder_available("libx264"))
    {
        eprintln!("skipping: this FFmpeg cannot encode H.264 and H.266");
        return;
    }
    let dir = std::env::temp_dir().join(format!("av1c_e2e_vvc_range_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("white.mkv");
    ffmpeg_writes(
        &[
            "-f",
            "lavfi",
            "-i",
            "color=white:size=320x240:rate=24:duration=1",
            "-vf",
            "scale=out_range=pc,format=yuv420p",
            "-color_range",
            "pc",
            "-c:v",
            "libx264",
        ],
        &input,
    );
    assert_eq!(probe(&input, "stream=color_range"), ["pc"]);
    for container in ["mkv", "mp4"] {
        let output = dir.join(format!("out.{container}"));
        let config = AppConfig {
            encoder: Encoder::Vvenc,
            vvc: crate::config::VvcConfig { qp: 20, preset: 0 },
            ..AppConfig::default()
        };
        let params = EncodingParams::from_metadata(
            input.to_str().unwrap(),
            output.to_str().unwrap(),
            &metadata_for(&input),
            &config,
            crate::tracks::OutputTracks::default(),
            DvMode::ToHdr10,
            false,
            Vec::new(),
        );
        let result = encode_video(&params, None, &AtomicBool::new(false), 1.0, 24.0);
        assert!(matches!(result, EncodeResult::Success), "{result:?}");
        assert_ne!(probe(&output, "stream=color_range"), ["pc"], "{container}");
        let stats = Command::new("ffmpeg")
            .args(["-v", "error", "-i"])
            .arg(&output)
            .args(["-frames:v", "1", "-f", "null"])
            .args(["-vf", "signalstats,metadata=print:file=-", "-"])
            .output()
            .unwrap();
        let stats = String::from_utf8_lossy(&stats.stdout).into_owned();
        // White is 940 in limited 10-bit range and 1023 in full range.
        let white: f64 = stats
            .lines()
            .find_map(|line| line.strip_prefix("lavfi.signalstats.YAVG="))
            .and_then(|value| value.parse().ok())
            .unwrap();
        assert!((white - 940.0).abs() < 4.0, "{container}: {white}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn av2_real_movie_keeps_source() {
    use crate::config::{ProbeStatus, encoder_detect::probe_output};
    let cancel = AtomicBool::new(false);
    if probe_output(VideoCodec::Av2, "mp4", &cancel) != ProbeStatus::Available {
        eprintln!("skipping: AV2 MP4 encode/decode unavailable");
        return;
    }
    let dir = std::env::temp_dir().join(format!("av1c_av2_movie_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let input = av2_fixture(&dir);
    let output = dir.join("film_av2.mp4");
    let bytes = std::fs::read(&input).unwrap();
    let analysis = crate::analyzer::ffprobe::analyze(input.to_str().unwrap(), &cancel).unwrap();
    let mut config = AppConfig {
        encoder: Encoder::SvtAv2,
        ..AppConfig::default()
    };
    config.quality.vmaf_enabled = true;
    config.quality.vmaf_threshold = 1.0;
    config.quality.delete_source_on_success = true;
    config.quality.crf_mode = crate::config::CrfMode::Auto;
    let mut selection = TrackSelection {
        audio_indices: vec![0, 1],
        subtitle_indices: vec![0],
        ..Default::default()
    };
    let opus = DependencyStatus::encoder_available("libopus");
    selection.set_audio_opus(1, opus);
    let mut tracks = selection.resolve_for(&analysis.audio_tracks, &config.audio, &output);
    tracks.external_subtitles = analysis.subtitle_tracks.clone();
    let codes = crate::tracks::subtitle_codecs_for(&output, &analysis.subtitle_tracks);
    let reports = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let recorded = reports.clone();
    let result = super::run_encoding_pipeline(
        input.to_str().unwrap(),
        output.to_str().unwrap(),
        &analysis.source_identity,
        &analysis.metadata,
        tracks,
        DvMode::ToHdr10,
        false,
        codes,
        false,
        VideoCodec::Av2,
        &config,
        super::PipelineHooks {
            crf: Some(Box::new(move |value| recorded.lock().unwrap().push(value))),
            searching: Some(Box::new(|_| panic!("unexpected quality search"))),
            ..Default::default()
        },
        &cancel,
    );
    assert_eq!(std::fs::read(&input).unwrap(), bytes);
    if let super::FullEncodeResult::Error(msg) = &result {
        panic!("{msg}");
    }
    if DependencyStatus::vmaf_available() {
        assert!(
            matches!(
                result,
                super::FullEncodeResult::SuccessWithVmaf {
                    source_deleted: false,
                    ..
                }
            ),
            "{result:?}"
        );
    } else {
        assert!(
            matches!(&result, super::FullEncodeResult::VmafFailed { message }
                if message.contains("libvmaf support")),
            "{result:?}"
        );
    }
    assert_eq!(*reports.lock().unwrap(), [120]);
    assert_eq!(
        probe(&output, "stream=codec_name"),
        ["av2", "aac", if opus { "opus" } else { "aac" }, "mov_text"]
    );
    assert!(
        !std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().contains(".part."))
    );
    std::fs::remove_dir_all(dir).unwrap();
}

/// VMAF pairs frames by time, so an AV2 output is only comparable when each
/// source frame has exactly one output frame at the same moment.
#[test]
fn av2_real_output_keeps_every_frame_time() {
    use crate::config::{ProbeStatus, encoder_detect::probe_output};
    let cancel = AtomicBool::new(false);
    if probe_output(VideoCodec::Av2, "mp4", &cancel) != ProbeStatus::Available {
        eprintln!("skipping: AV2 MP4 encode/decode unavailable");
        return;
    }
    let dir = std::env::temp_dir().join(format!("av1c_av2_times_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let times = |path: &Path| -> Vec<f64> {
        let times: Vec<f64> = probe(path, "frame=pts_time")
            .iter()
            .map(|time| time.parse().unwrap())
            .collect();
        times.iter().map(|time| time - times[0]).collect()
    };
    for (name, filter, frames) in [
        ("cfr", "null", 48),
        ("vfr", "select='not(eq(mod(n,5),1))'", 38),
    ] {
        let input = dir.join(format!("{name}.mkv"));
        ffmpeg_writes(
            &[
                "-f",
                "lavfi",
                "-i",
                &format!("testsrc2=size=320x240:rate=24:duration=2,{filter}"),
                "-fps_mode",
                "passthrough",
                "-c:v",
                "ffv1",
            ],
            &input,
        );
        let output = dir.join(format!("{name}_av2.mp4"));
        let config = AppConfig {
            encoder: Encoder::SvtAv2,
            ..AppConfig::default()
        };
        let mut metadata = metadata_for(&input);
        metadata.codec_name = "ffv1".into();
        let params = EncodingParams::from_metadata(
            input.to_str().unwrap(),
            output.to_str().unwrap(),
            &metadata,
            &config,
            crate::tracks::OutputTracks::default(),
            DvMode::ToHdr10,
            false,
            Vec::new(),
        );
        let result = encode_video(&params, None, &cancel, metadata.duration_secs, 48.0);
        assert!(
            matches!(result, EncodeResult::Success),
            "{name}: {result:?}"
        );
        let (source, encoded) = (times(&input), times(&output));
        assert_eq!((source.len(), encoded.len()), (frames, frames), "{name}");
        for (n, (source, encoded)) in source.iter().zip(&encoded).enumerate() {
            assert!(
                (source - encoded).abs() < 0.002,
                "{name} frame {n}: {source} became {encoded}"
            );
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

fn av2_fixture(dir: &Path) -> PathBuf {
    let input = dir.join("film.mp4");

    assert!(
        Command::new("ffmpeg")
            .args([
                "-y",
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=320x240:rate=24:duration=0.5",
                "-f",
                "lavfi",
                "-i",
                "sine=duration=1",
                "-f",
                "lavfi",
                "-i",
                "color=c=red:s=64x64:d=0.04",
                "-map",
                "0:v",
                "-map",
                "1:a",
                "-map",
                "1:a",
                "-map",
                "2:v",
                "-c:v:0",
                "mpeg4",
                "-c:v:1",
                "mjpeg",
                "-disposition:v:1",
                "attached_pic",
                "-movflags",
                "+faststart",
                "-c:a",
                "aac"
            ])
            .arg(&input)
            .status()
            .unwrap()
            .success()
    );
    std::fs::write(
        dir.join("film.en.srt"),
        "1\n00:00:00,000 --> 00:00:00,400\nHello\n\n",
    )
    .unwrap();
    move_cover_first(&input);
    assert_eq!(probe(&input, "stream=codec_name")[0], "mjpeg");
    input
}
