use super::common::wrapped_rows;
use super::theme::Theme;
use crate::app::App;
use crate::config::{AppConfig, AudioMode, CrfMode, EncodingPreset, QualityPreset};
use crate::i18n::{Msg, t};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{List, ListItem, ListState, Paragraph, Wrap},
};

/// How a config item's value is changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigItemKind {
    /// ← → cycles through a fixed set of named options
    Cycle,
    /// ← → increments / decrements a number
    Numeric,
    /// ← → flips a boolean (Yes / No)
    Toggle,
    /// Enter opens an inline text editor
    Text,
}

/// The setting a row edits, including client-only appearance preferences.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigField {
    Language,
    Theme,
    Encoder,
    VmafThreshold,
    VmafEnabled,
    DeleteSource,
    CrfMode,
    SvtPreset,
    NvencPreset,
    QualityPreset,
    Preset(PresetTier, PresetMetric),
    OutputSuffix,
    OutputContainer,
    SameDirectory,
    OutputDirectory,
    AudioLanguages,
    SubtitleLanguages,
    SelectAllFallback,
    AudioDefaultMode,
    OpusBitratePerChannel,
    SkipAlreadyOpus,
    VideoCrop,
    VideoDeinterlace,
    VideoInverseTelecine,
    VideoDiscRipsOnly,
    VideoDeleteProcessedSource,
    VideoDeleteHdr10PlusSource,
    DaemonAutostart,
    DaemonBindAddress,
    DaemonPort,
    DaemonBrowseRoot,
    DaemonAuthToken,
    DaemonAllowInsecureLan,
    DaemonBehindProxy,
    DiscMakemkvconPath,
    DiscStagingDirectory,
}

/// Resolution and dynamic-range tier used by an encoding preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresetTier {
    Sd,
    Hd,
    FullHd,
    FullHdHdr,
    FullHdDv,
    Uhd,
    UhdHdr,
    UhdDv,
}

/// Encoder property stored for each resolution tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresetMetric {
    Crf,
    FilmGrain,
    NvencCq,
    QsvQuality,
    AmfQuality,
}

/// Descriptor for a single row in the config screen.
pub struct ConfigItem {
    pub label: Msg,
    pub kind: ConfigItemKind,
    pub field: ConfigField,
}

/// Master list of every config item, in display order.
pub const CONFIG_ITEMS: &[ConfigItem] = &[
    ConfigItem {
        label: Msg::CfgLanguage,
        kind: ConfigItemKind::Cycle,
        field: ConfigField::Language,
    },
    ConfigItem {
        label: Msg::EncoderLabel,
        kind: ConfigItemKind::Cycle,
        field: ConfigField::Encoder,
    },
    ConfigItem {
        label: Msg::CfgTheme,
        kind: ConfigItemKind::Cycle,
        field: ConfigField::Theme,
    },
    ConfigItem {
        label: Msg::CfgSvtPreset,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::SvtPreset,
    },
    ConfigItem {
        label: Msg::CfgNvencPreset,
        kind: ConfigItemKind::Cycle,
        field: ConfigField::NvencPreset,
    },
    ConfigItem {
        label: Msg::CfgQualityPreset,
        kind: ConfigItemKind::Cycle,
        field: ConfigField::QualityPreset,
    },
    ConfigItem {
        label: Msg::CfgVmafEnabled,
        kind: ConfigItemKind::Toggle,
        field: ConfigField::VmafEnabled,
    },
    ConfigItem {
        label: Msg::CfgVmafThreshold,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::VmafThreshold,
    },
    ConfigItem {
        label: Msg::CfgDeleteSource,
        kind: ConfigItemKind::Toggle,
        field: ConfigField::DeleteSource,
    },
    ConfigItem {
        label: Msg::CfgCrfMode,
        kind: ConfigItemKind::Cycle,
        field: ConfigField::CrfMode,
    },
    ConfigItem {
        label: Msg::CfgRfSd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::Sd, PresetMetric::Crf),
    },
    ConfigItem {
        label: Msg::CfgRfSd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::Sd, PresetMetric::FilmGrain),
    },
    ConfigItem {
        label: Msg::CfgRfSd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::Sd, PresetMetric::NvencCq),
    },
    ConfigItem {
        label: Msg::CfgRfSd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::Sd, PresetMetric::QsvQuality),
    },
    ConfigItem {
        label: Msg::CfgRfSd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::Sd, PresetMetric::AmfQuality),
    },
    ConfigItem {
        label: Msg::CfgRfHd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::Hd, PresetMetric::Crf),
    },
    ConfigItem {
        label: Msg::CfgRfHd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::Hd, PresetMetric::FilmGrain),
    },
    ConfigItem {
        label: Msg::CfgRfHd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::Hd, PresetMetric::NvencCq),
    },
    ConfigItem {
        label: Msg::CfgRfHd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::Hd, PresetMetric::QsvQuality),
    },
    ConfigItem {
        label: Msg::CfgRfHd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::Hd, PresetMetric::AmfQuality),
    },
    ConfigItem {
        label: Msg::CfgRfFullHd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::FullHd, PresetMetric::Crf),
    },
    ConfigItem {
        label: Msg::CfgRfFullHd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::FullHd, PresetMetric::FilmGrain),
    },
    ConfigItem {
        label: Msg::CfgRfFullHd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::FullHd, PresetMetric::NvencCq),
    },
    ConfigItem {
        label: Msg::CfgRfFullHd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::FullHd, PresetMetric::QsvQuality),
    },
    ConfigItem {
        label: Msg::CfgRfFullHd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::FullHd, PresetMetric::AmfQuality),
    },
    ConfigItem {
        label: Msg::CfgRfFullHdHdr,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::FullHdHdr, PresetMetric::Crf),
    },
    ConfigItem {
        label: Msg::CfgRfFullHdHdr,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::FullHdHdr, PresetMetric::FilmGrain),
    },
    ConfigItem {
        label: Msg::CfgRfFullHdHdr,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::FullHdHdr, PresetMetric::NvencCq),
    },
    ConfigItem {
        label: Msg::CfgRfFullHdHdr,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::FullHdHdr, PresetMetric::QsvQuality),
    },
    ConfigItem {
        label: Msg::CfgRfFullHdHdr,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::FullHdHdr, PresetMetric::AmfQuality),
    },
    ConfigItem {
        label: Msg::CfgRfFullHdDv,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::FullHdDv, PresetMetric::Crf),
    },
    ConfigItem {
        label: Msg::CfgRfFullHdDv,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::FullHdDv, PresetMetric::FilmGrain),
    },
    ConfigItem {
        label: Msg::CfgRfFullHdDv,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::FullHdDv, PresetMetric::NvencCq),
    },
    ConfigItem {
        label: Msg::CfgRfFullHdDv,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::FullHdDv, PresetMetric::QsvQuality),
    },
    ConfigItem {
        label: Msg::CfgRfFullHdDv,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::FullHdDv, PresetMetric::AmfQuality),
    },
    ConfigItem {
        label: Msg::CfgRfUhd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::Uhd, PresetMetric::Crf),
    },
    ConfigItem {
        label: Msg::CfgRfUhd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::Uhd, PresetMetric::FilmGrain),
    },
    ConfigItem {
        label: Msg::CfgRfUhd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::Uhd, PresetMetric::NvencCq),
    },
    ConfigItem {
        label: Msg::CfgRfUhd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::Uhd, PresetMetric::QsvQuality),
    },
    ConfigItem {
        label: Msg::CfgRfUhd,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::Uhd, PresetMetric::AmfQuality),
    },
    ConfigItem {
        label: Msg::CfgRfUhdHdr,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::UhdHdr, PresetMetric::Crf),
    },
    ConfigItem {
        label: Msg::CfgRfUhdHdr,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::UhdHdr, PresetMetric::FilmGrain),
    },
    ConfigItem {
        label: Msg::CfgRfUhdHdr,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::UhdHdr, PresetMetric::NvencCq),
    },
    ConfigItem {
        label: Msg::CfgRfUhdHdr,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::UhdHdr, PresetMetric::QsvQuality),
    },
    ConfigItem {
        label: Msg::CfgRfUhdHdr,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::UhdHdr, PresetMetric::AmfQuality),
    },
    ConfigItem {
        label: Msg::CfgRfUhdDv,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::UhdDv, PresetMetric::Crf),
    },
    ConfigItem {
        label: Msg::CfgRfUhdDv,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::UhdDv, PresetMetric::FilmGrain),
    },
    ConfigItem {
        label: Msg::CfgRfUhdDv,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::UhdDv, PresetMetric::NvencCq),
    },
    ConfigItem {
        label: Msg::CfgRfUhdDv,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::UhdDv, PresetMetric::QsvQuality),
    },
    ConfigItem {
        label: Msg::CfgRfUhdDv,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::Preset(PresetTier::UhdDv, PresetMetric::AmfQuality),
    },
    ConfigItem {
        label: Msg::CfgOutputSuffix,
        kind: ConfigItemKind::Text,
        field: ConfigField::OutputSuffix,
    },
    ConfigItem {
        label: Msg::CfgOutputContainer,
        kind: ConfigItemKind::Cycle,
        field: ConfigField::OutputContainer,
    },
    ConfigItem {
        label: Msg::CfgSameDirectory,
        kind: ConfigItemKind::Toggle,
        field: ConfigField::SameDirectory,
    },
    ConfigItem {
        label: Msg::CfgOutputDirectory,
        kind: ConfigItemKind::Text,
        field: ConfigField::OutputDirectory,
    },
    ConfigItem {
        label: Msg::CfgAudioLanguages,
        kind: ConfigItemKind::Text,
        field: ConfigField::AudioLanguages,
    },
    ConfigItem {
        label: Msg::CfgSubtitleLanguages,
        kind: ConfigItemKind::Text,
        field: ConfigField::SubtitleLanguages,
    },
    ConfigItem {
        label: Msg::CfgSelectAllFallback,
        kind: ConfigItemKind::Toggle,
        field: ConfigField::SelectAllFallback,
    },
    ConfigItem {
        label: Msg::AudioMode,
        kind: ConfigItemKind::Cycle,
        field: ConfigField::AudioDefaultMode,
    },
    ConfigItem {
        label: Msg::OpusBitratePerChannel,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::OpusBitratePerChannel,
    },
    ConfigItem {
        label: Msg::SkipAlreadyOpus,
        kind: ConfigItemKind::Toggle,
        field: ConfigField::SkipAlreadyOpus,
    },
    ConfigItem {
        label: Msg::CfgCrop,
        kind: ConfigItemKind::Toggle,
        field: ConfigField::VideoCrop,
    },
    ConfigItem {
        label: Msg::CfgDeinterlace,
        kind: ConfigItemKind::Toggle,
        field: ConfigField::VideoDeinterlace,
    },
    ConfigItem {
        label: Msg::CfgInverseTelecine,
        kind: ConfigItemKind::Toggle,
        field: ConfigField::VideoInverseTelecine,
    },
    ConfigItem {
        label: Msg::CfgDiscRipsOnly,
        kind: ConfigItemKind::Toggle,
        field: ConfigField::VideoDiscRipsOnly,
    },
    ConfigItem {
        label: Msg::CfgDeleteProcessedSource,
        kind: ConfigItemKind::Toggle,
        field: ConfigField::VideoDeleteProcessedSource,
    },
    ConfigItem {
        label: Msg::CfgDeleteHdr10PlusSource,
        kind: ConfigItemKind::Toggle,
        field: ConfigField::VideoDeleteHdr10PlusSource,
    },
    ConfigItem {
        label: Msg::CfgDaemonBindAddress,
        kind: ConfigItemKind::Text,
        field: ConfigField::DaemonBindAddress,
    },
    ConfigItem {
        label: Msg::CfgDaemonAutostart,
        kind: ConfigItemKind::Toggle,
        field: ConfigField::DaemonAutostart,
    },
    ConfigItem {
        label: Msg::CfgDaemonPort,
        kind: ConfigItemKind::Text,
        field: ConfigField::DaemonPort,
    },
    ConfigItem {
        label: Msg::CfgDaemonBrowseRoot,
        kind: ConfigItemKind::Text,
        field: ConfigField::DaemonBrowseRoot,
    },
    ConfigItem {
        label: Msg::CfgDaemonAuthToken,
        kind: ConfigItemKind::Text,
        field: ConfigField::DaemonAuthToken,
    },
    ConfigItem {
        label: Msg::CfgDaemonAllowInsecureLan,
        kind: ConfigItemKind::Toggle,
        field: ConfigField::DaemonAllowInsecureLan,
    },
    ConfigItem {
        label: Msg::CfgDaemonBehindProxy,
        kind: ConfigItemKind::Toggle,
        field: ConfigField::DaemonBehindProxy,
    },
    ConfigItem {
        label: Msg::CfgMakemkvconPath,
        kind: ConfigItemKind::Text,
        field: ConfigField::DiscMakemkvconPath,
    },
    ConfigItem {
        label: Msg::CfgStagingDirectory,
        kind: ConfigItemKind::Text,
        field: ConfigField::DiscStagingDirectory,
    },
];

/// Whether a field is one of the per-resolution rate-factor rows.
fn is_rf_field(field: ConfigField) -> bool {
    matches!(field, ConfigField::Preset(_, _))
}

/// Daemon setting path; autostart and local appearance are not daemon config.
fn config_field_path(field: ConfigField) -> Option<String> {
    let path = match field {
        ConfigField::Language => "language",
        ConfigField::Encoder => "encoder",
        ConfigField::VmafThreshold => "quality.vmaf_threshold",
        ConfigField::VmafEnabled => "quality.vmaf_enabled",
        ConfigField::DeleteSource => "quality.delete_source_on_success",
        ConfigField::CrfMode => "quality.crf_mode",
        ConfigField::SvtPreset => "performance.svt_preset",
        ConfigField::NvencPreset => "performance.nvenc_preset",
        ConfigField::QualityPreset => "quality_preset",
        ConfigField::OutputSuffix => "output.suffix",
        ConfigField::OutputContainer => "output.container",
        ConfigField::SameDirectory => "output.same_directory",
        ConfigField::OutputDirectory => "output.output_directory",
        ConfigField::AudioLanguages => "tracks.preferred_audio_languages",
        ConfigField::SubtitleLanguages => "tracks.preferred_subtitle_languages",
        ConfigField::SelectAllFallback => "tracks.select_all_fallback",
        ConfigField::AudioDefaultMode => "audio.default_mode",
        ConfigField::OpusBitratePerChannel => "audio.opus_bitrate_per_channel",
        ConfigField::SkipAlreadyOpus => "audio.skip_already_opus",
        ConfigField::VideoCrop => "video.crop",
        ConfigField::VideoDeinterlace => "video.deinterlace",
        ConfigField::VideoInverseTelecine => "video.inverse_telecine",
        ConfigField::VideoDiscRipsOnly => "video.disc_rips_only",
        ConfigField::VideoDeleteProcessedSource => "video.delete_processed_source",
        ConfigField::VideoDeleteHdr10PlusSource => "video.delete_hdr10plus_source",
        ConfigField::DaemonBindAddress => "daemon.bind_address",
        ConfigField::DaemonPort => "daemon.port",
        ConfigField::DaemonBrowseRoot => "daemon.browse_root",
        ConfigField::DaemonAuthToken => "daemon.auth_token",
        ConfigField::DaemonAllowInsecureLan => "daemon.allow_insecure_lan",
        ConfigField::DaemonBehindProxy => "daemon.behind_proxy",
        ConfigField::DiscMakemkvconPath => "disc.makemkvcon_path",
        ConfigField::DiscStagingDirectory => "disc.staging_directory",
        ConfigField::DaemonAutostart | ConfigField::Theme => return None,
        ConfigField::Preset(tier, metric) => {
            let tier = match tier {
                PresetTier::Sd => "sd",
                PresetTier::Hd => "hd",
                PresetTier::FullHd => "full_hd",
                PresetTier::FullHdHdr => "full_hd_hdr",
                PresetTier::FullHdDv => "full_hd_dv",
                PresetTier::Uhd => "uhd",
                PresetTier::UhdHdr => "uhd_hdr",
                PresetTier::UhdDv => "uhd_dv",
            };
            let metric = match metric {
                PresetMetric::Crf => "crf",
                PresetMetric::FilmGrain => "film_grain",
                PresetMetric::NvencCq => "nvenc_cq",
                PresetMetric::QsvQuality => "qsv_quality",
                PresetMetric::AmfQuality => "amf_quality",
            };
            return Some(format!("presets.{tier}.{metric}"));
        }
    };
    Some(path.to_string())
}

/// Whether `field` is a host-level setting: `daemon.*`, `disc.*` or autostart.
pub fn is_host_field(field: ConfigField) -> bool {
    field == ConfigField::DaemonAutostart
        || config_field_path(field)
            .is_some_and(|path| path.starts_with("daemon.") || path.starts_with("disc."))
}

/// The config rows actually shown for the current config.
///
/// The per-tier rate-factor rows are only visible when the quality preset is
/// [`QualityPreset::Custom`]; otherwise their values are driven by the preset.
pub fn visible_config_items(config: &AppConfig) -> Vec<&'static ConfigItem> {
    let show_rf = config.quality_preset == QualityPreset::Custom;
    let show_film_grain = matches!(config.encoder, crate::config::Encoder::SvtAv1);
    CONFIG_ITEMS
        .iter()
        .filter(|item| show_rf || !is_rf_field(item.field))
        .filter(|item| {
            show_film_grain
                || !matches!(item.field, ConfigField::Preset(_, PresetMetric::FilmGrain))
        })
        .filter(|item| {
            config.quality.vmaf_enabled
                || !matches!(
                    item.field,
                    ConfigField::VmafThreshold | ConfigField::DeleteSource | ConfigField::CrfMode
                )
        })
        .filter(|item| picture_item_visible(config, item.field))
        .filter(|item| {
            item.field != ConfigField::DaemonAutostart || crate::daemon::service::supported()
        })
        .collect()
}

/// Whether a picture row is shown: inverse telecine with deinterlacing on,
/// the disc-only row with cropping or deinterlacing on, processed-source
/// deletion when source deletion is also on, and HDR10+ source deletion when
/// source deletion is on. Other rows are always shown.
fn picture_item_visible(config: &AppConfig, field: ConfigField) -> bool {
    let video = &config.video;
    let processing = video.crop || video.deinterlace;
    match field {
        ConfigField::VideoInverseTelecine => video.deinterlace,
        ConfigField::VideoDiscRipsOnly => processing,
        ConfigField::VideoDeleteProcessedSource => {
            processing && config.quality.vmaf_enabled && config.quality.delete_source_on_success
        }
        ConfigField::VideoDeleteHdr10PlusSource => {
            config.quality.vmaf_enabled && config.quality.delete_source_on_success
        }
        _ => true,
    }
}

/// Localized display name for a quality preset.
pub(super) fn quality_preset_name(
    lang: crate::i18n::Language,
    preset: QualityPreset,
) -> &'static str {
    t(
        lang,
        match preset {
            QualityPreset::Low => Msg::QpLow,
            QualityPreset::Medium => Msg::QpMedium,
            QualityPreset::High => Msg::QpHigh,
            QualityPreset::Custom => Msg::QpCustom,
        },
    )
}

/// Localized display name for a CRF mode.
fn crf_mode_name(lang: crate::i18n::Language, mode: CrfMode) -> &'static str {
    t(
        lang,
        match mode {
            CrfMode::Fixed => Msg::CrfModeFixed,
            CrfMode::Auto => Msg::CrfModeAuto,
        },
    )
}

/// Localized display name for an audio mode.
fn audio_mode_name(lang: crate::i18n::Language, mode: AudioMode) -> String {
    match mode {
        AudioMode::Copy => t(lang, Msg::CopyTracks).to_string(),
        AudioMode::Opus => t(lang, Msg::CfgAudioModeOpus).to_string(),
    }
}

/// Display a field from either the daemon draft or the local theme preview.
fn get_config_value(config: &AppConfig, field: ConfigField, theme: Theme) -> String {
    match field {
        ConfigField::Theme => theme.name().to_owned(),
        ConfigField::Language => config.language.display_name().to_string(),
        ConfigField::Encoder => config.encoder.display_name_in(config.language),
        ConfigField::QualityPreset => {
            quality_preset_name(config.language, config.quality_preset).to_string()
        }
        ConfigField::VmafThreshold => config.quality.vmaf_threshold.to_string(),
        ConfigField::VmafEnabled => bool_display(config.language, config.quality.vmaf_enabled),
        ConfigField::DeleteSource => {
            bool_display(config.language, config.quality.delete_source_on_success)
        }
        ConfigField::CrfMode => crf_mode_name(config.language, config.quality.crf_mode).to_string(),
        ConfigField::SvtPreset => config.performance.svt_preset.to_string(),
        ConfigField::NvencPreset => config.performance.nvenc_preset.clone(),
        ConfigField::Preset(tier, metric) => {
            preset_value(preset_for_tier(&config.presets, tier), metric).to_string()
        }
        ConfigField::OutputSuffix => config.output.suffix.clone(),
        ConfigField::OutputContainer => config.output.container.clone(),
        ConfigField::SameDirectory => bool_display(config.language, config.output.same_directory),
        ConfigField::OutputDirectory => config
            .output
            .output_directory
            .as_deref()
            .map_or_else(|| "—".to_string(), empty_as_dash),
        ConfigField::AudioLanguages => config.tracks.preferred_audio_languages.join(", "),
        ConfigField::SubtitleLanguages => config.tracks.preferred_subtitle_languages.join(", "),
        ConfigField::SelectAllFallback => {
            bool_display(config.language, config.tracks.select_all_fallback)
        }
        ConfigField::AudioDefaultMode => {
            audio_mode_name(config.language, config.audio.default_mode)
        }
        ConfigField::OpusBitratePerChannel => config.audio.opus_bitrate_per_channel.to_string(),
        ConfigField::SkipAlreadyOpus => {
            bool_display(config.language, config.audio.skip_already_opus)
        }
        ConfigField::VideoCrop => bool_display(config.language, config.video.crop),
        ConfigField::VideoDeinterlace => bool_display(config.language, config.video.deinterlace),
        ConfigField::VideoInverseTelecine => {
            bool_display(config.language, config.video.inverse_telecine)
        }
        ConfigField::VideoDiscRipsOnly => {
            bool_display(config.language, config.video.disc_rips_only)
        }
        ConfigField::VideoDeleteProcessedSource => {
            bool_display(config.language, config.video.delete_processed_source)
        }
        ConfigField::VideoDeleteHdr10PlusSource => {
            bool_display(config.language, config.video.delete_hdr10plus_source)
        }
        ConfigField::DaemonAutostart => {
            bool_display(config.language, crate::daemon::service::installed())
        }
        ConfigField::DaemonBindAddress => config.daemon.bind_address.clone(),
        ConfigField::DaemonPort => config.daemon.port.to_string(),
        ConfigField::DaemonBrowseRoot => empty_as_dash(&config.daemon.browse_root),
        ConfigField::DiscMakemkvconPath => config
            .disc
            .makemkvcon_path
            .as_deref()
            .map_or_else(|| "—".to_string(), empty_as_dash),
        ConfigField::DiscStagingDirectory => config
            .disc
            .staging_directory
            .as_deref()
            .map_or_else(|| "—".to_string(), empty_as_dash),
        // Shown as a placeholder rather than the secret itself.
        ConfigField::DaemonAuthToken => {
            if config.daemon.auth_token.is_empty() {
                "—".to_string()
            } else {
                "••••••••".to_string()
            }
        }
        ConfigField::DaemonAllowInsecureLan => {
            bool_display(config.language, config.daemon.allow_insecure_lan)
        }
        ConfigField::DaemonBehindProxy => bool_display(config.language, config.daemon.behind_proxy),
    }
}

/// Render an unset optional text field as a dash rather than as blank.
fn empty_as_dash(value: &str) -> String {
    if value.is_empty() {
        "—".to_string()
    } else {
        value.to_string()
    }
}

fn preset_for_tier(
    presets: &crate::config::EncodingPresetsConfig,
    tier: PresetTier,
) -> &EncodingPreset {
    match tier {
        PresetTier::Sd => &presets.sd,
        PresetTier::Hd => &presets.hd,
        PresetTier::FullHd => &presets.full_hd,
        PresetTier::FullHdHdr => &presets.full_hd_hdr,
        PresetTier::FullHdDv => &presets.full_hd_dv,
        PresetTier::Uhd => &presets.uhd,
        PresetTier::UhdHdr => &presets.uhd_hdr,
        PresetTier::UhdDv => &presets.uhd_dv,
    }
}

fn preset_value(preset: &EncodingPreset, metric: PresetMetric) -> u8 {
    match metric {
        PresetMetric::Crf => preset.crf,
        PresetMetric::FilmGrain => preset.film_grain,
        PresetMetric::NvencCq => preset.nvenc_cq,
        PresetMetric::QsvQuality => preset.qsv_quality,
        PresetMetric::AmfQuality => preset.amf_quality,
    }
}

fn bool_display(lang: crate::i18n::Language, v: bool) -> String {
    t(lang, if v { Msg::Yes } else { Msg::No }).to_string()
}

// ── Rendering ────────────────────────────────────────────────────────────────

/// Localized label for a dependency report key.
fn dep_label(key: &str) -> Msg {
    match key {
        "ffmpeg" => Msg::DepFfmpeg,
        "libsvtav1" => Msg::DepSvtAv1,
        "libvmaf" => Msg::DepVmaf,
        "libopus" => Msg::DepOpus,
        "libplacebo" => Msg::DepLibplacebo,
        _ => Msg::DepMakemkv,
    }
}

/// Render the read-only Dependencies screen: one row per prerequisite with
/// its status and the install command for this machine.
pub fn render_deps_screen(f: &mut Frame, app: &App) {
    let palette = app.palette;
    let lang = app.config.language;

    let help_text = Line::from(vec![
        Span::styled("y", palette.key_hint()),
        Span::raw(format!("\u{a0}{}  ", t(lang, Msg::DepCopyCommand))),
        Span::styled("Esc", palette.key_hint()),
        Span::raw(format!("\u{a0}{}", t(lang, Msg::Back))),
    ]);

    let notice = app.message.as_ref().map(|msg| {
        Line::from(Span::styled(
            msg.clone(),
            Style::default()
                .fg(palette.message(app.message_kind))
                .add_modifier(Modifier::BOLD),
        ))
    });

    let footer_width = f.area().width.saturating_sub(2);
    let notice_rows = notice.as_ref().map_or(0, |line| {
        wrapped_rows(&line.to_string(), footer_width).min(4)
    });
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(notice_rows),
            Constraint::Length(wrapped_rows(&help_text.to_string(), footer_width)),
        ])
        .margin(1)
        .split(f.area());

    let title = Paragraph::new(t(lang, Msg::DepsTitle))
        .style(palette.heading())
        .alignment(Alignment::Center)
        .block(palette.block(false));
    f.render_widget(title, chunks[0]);

    let items: Vec<ListItem> = app
        .deps_report
        .iter()
        .enumerate()
        .map(|(i, dep)| {
            let prefix = if i == app.deps_selected { "> " } else { "  " };
            let (mark, mark_color, status, status_color) = if dep.installed {
                ("✓", palette.success, Msg::DepInstalled, palette.success)
            } else {
                ("✗", palette.danger, Msg::DepMissing, palette.danger)
            };
            let first = Line::from(vec![
                Span::styled(format!("{prefix}{mark} "), Style::default().fg(mark_color)),
                Span::raw(format!("{:<34}", t(lang, dep_label(dep.key)))),
                Span::styled(t(lang, status), Style::default().fg(status_color)),
            ]);
            let mut lines = vec![first];
            if !dep.installed {
                let hint = match dep.command {
                    Some(cmd) => {
                        Span::styled(format!("   → {cmd}"), Style::default().fg(palette.muted))
                    }
                    None => Span::styled(
                        format!("   → {}", t(lang, Msg::DepNoCommand)),
                        Style::default().fg(palette.warning),
                    ),
                };
                lines.push(Line::from(hint));
            }
            ListItem::new(lines)
        })
        .collect();

    let mut list_state = ListState::default();
    list_state.select(Some(app.deps_selected));
    let list = List::new(items).block(
        palette
            .block(false)
            .title(format!(" {} ", t(lang, Msg::DepsTitle))),
    );
    f.render_stateful_widget(list, chunks[1], &mut list_state);

    if let Some(notice) = notice {
        f.render_widget(Paragraph::new(notice).wrap(Wrap { trim: true }), chunks[2]);
    }
    f.render_widget(
        Paragraph::new(help_text).wrap(Wrap { trim: true }),
        chunks[3],
    );
}

#[allow(clippy::too_many_lines)]
pub fn render_config_screen(f: &mut Frame, app: &App) {
    let palette = app.palette;
    let lang = app.config.language;

    let help_text = if app.config_edit_buffer.is_some() {
        Line::from(vec![
            Span::styled("←→", palette.key_hint()),
            Span::raw(format!("\u{a0}{}  ", t(lang, Msg::Navigate))),
            Span::styled("Enter", palette.key_hint()),
            Span::raw(format!("\u{a0}{}  ", t(lang, Msg::Confirm))),
            Span::styled("Esc", palette.key_hint()),
            Span::raw(format!("\u{a0}{}", t(lang, Msg::Cancel))),
        ])
    } else {
        let selected_item = visible_config_items(&app.config)
            .get(app.config_selected)
            .copied();
        let selected = selected_item.map(|item| item.kind);
        let mut spans = vec![
            Span::styled("↑↓", palette.key_hint()),
            Span::raw(format!("\u{a0}{}  ", t(lang, Msg::Navigate))),
            Span::styled("←→", palette.key_hint()),
            Span::raw(format!("\u{a0}{}  ", t(lang, Msg::Adjust))),
        ];
        if selected == Some(ConfigItemKind::Text) {
            spans.push(Span::styled("Enter", palette.key_hint()));
            spans.push(Span::raw(format!("\u{a0}{}  ", t(lang, Msg::EditText))));
        }
        if selected_item.is_some_and(|item| {
            matches!(
                item.field,
                ConfigField::OutputDirectory
                    | ConfigField::DaemonBrowseRoot
                    | ConfigField::DiscStagingDirectory
            )
        }) {
            spans.push(Span::styled("b", palette.key_hint()));
            spans.push(Span::raw(format!("\u{a0}{}  ", t(lang, Msg::Browse))));
        }
        spans.extend([
            Span::styled("d", palette.key_hint()),
            Span::raw(format!("\u{a0}{}  ", t(lang, Msg::DepsTitle))),
            Span::styled("s", palette.key_hint()),
            Span::raw(format!("\u{a0}{}  ", t(lang, Msg::Save))),
            Span::styled("Esc", palette.key_hint()),
            Span::raw(format!("\u{a0}{}  ", t(lang, Msg::Back))),
            Span::styled("q", palette.key_hint()),
            Span::raw(format!("\u{a0}{}", t(lang, Msg::Quit))),
        ]);
        Line::from(spans)
    };

    let notice = if let Some(ref msg) = app.message {
        Some(Line::from(Span::styled(
            msg.clone(),
            Style::default()
                .fg(palette.message(app.message_kind))
                .add_modifier(Modifier::BOLD),
        )))
    } else {
        selected_config_hint(app).map(|hint| {
            Line::from(Span::styled(
                t(lang, hint),
                Style::default().fg(palette.warning),
            ))
        })
    };

    // Footer text width: the frame minus the 1-cell margins.
    let footer_width = f.area().width.saturating_sub(2);
    let notice_rows = notice.as_ref().map_or(0, |line| {
        wrapped_rows(&line.to_string(), footer_width).min(4)
    });
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(notice_rows),
            Constraint::Length(wrapped_rows(&help_text.to_string(), footer_width)),
        ])
        .margin(1)
        .split(f.area());

    // Title
    let title = Paragraph::new(t(lang, Msg::Configuration))
        .style(palette.heading())
        .alignment(Alignment::Center)
        .block(palette.block(false));
    f.render_widget(title, chunks[0]);

    let mut list_area = chunks[1];
    if f.area().height >= 30
        && visible_config_items(&app.config)
            .get(app.config_selected)
            .is_some_and(|item| item.field == ConfigField::Theme)
    {
        let [list, preview] =
            Layout::vertical([Constraint::Min(5), Constraint::Length(5)]).areas(list_area);
        list_area = list;
        render_theme_preview(f, app, preview);
    }
    let items = build_config_items(app, list_area.width.saturating_sub(2) as usize);

    // Use a ListState to handle scrolling automatically
    let mut list_state = ListState::default();
    list_state.select(Some(app.config_selected));

    let list = List::new(items)
        .block(palette.block(false).title(if app.config_is_dirty() {
            format!(
                " {} · {} ",
                t(lang, Msg::Settings),
                t(lang, Msg::UnsavedChanges)
            )
        } else {
            format!(" {} ", t(lang, Msg::Settings))
        }))
        .highlight_style(Style::default());

    f.render_stateful_widget(list, list_area, &mut list_state);

    if let Some(notice) = notice {
        f.render_widget(
            Paragraph::new(notice)
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true }),
            chunks[2],
        );
    }
    f.render_widget(
        Paragraph::new(help_text)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        chunks[3],
    );
}

/// A static example, never connected to job progress.
fn render_theme_preview(f: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let p = app.palette;
    let lang = app.config.language;
    let block = p
        .block(false)
        .title(format!(" {} ", t(lang, Msg::ThemePreview)));
    let inner = block.inner(area);
    f.render_widget(block, area);
    let [labels, gauge] =
        Layout::vertical([Constraint::Length(2), Constraint::Length(1)]).areas(inner);
    let samples = Line::from(vec![
        Span::styled(format!(" {} ", t(lang, Msg::StatusReady)), p.selected()),
        Span::styled(
            format!("   ✓ {}", t(lang, Msg::Success)),
            Style::new().fg(p.success),
        ),
        Span::styled(
            format!("   ⚠ {}", t(lang, Msg::QualityWarning)),
            Style::new().fg(p.warning),
        ),
        Span::styled(
            format!("   ✗ {}", t(lang, Msg::Error)),
            Style::new().fg(p.danger),
        ),
    ]);
    f.render_widget(
        Paragraph::new(samples).centered().wrap(Wrap { trim: true }),
        labels,
    );
    f.render_widget(
        ratatui::widgets::Gauge::default()
            .gauge_style(p.progress())
            .percent(60),
        gauge,
    );
}

/// Footer context for the current row.
fn selected_config_hint(app: &App) -> Option<Msg> {
    let field = visible_config_items(&app.config)
        .get(app.config_selected)
        .map(|item| item.field);
    if app.host_settings_read_only() && field.is_some_and(is_host_field) {
        return Some(Msg::HostSettingsReadOnly);
    }
    match field {
        Some(ConfigField::Theme) => Some(Msg::ThemeHint),
        Some(ConfigField::DeleteSource) => Some(Msg::DeleteSourceWarning),
        Some(ConfigField::VideoDeleteProcessedSource) => Some(Msg::DeleteProcessedSourceWarning),
        Some(ConfigField::VideoDeleteHdr10PlusSource) => Some(Msg::DeleteHdr10PlusSourceWarning),
        Some(ConfigField::VideoInverseTelecine) => Some(Msg::InverseTelecineHint),
        Some(ConfigField::CrfMode) => Some(Msg::CrfModeHint),
        Some(ConfigField::DaemonAutostart) => Some(Msg::CfgDaemonAutostartHint),
        Some(
            ConfigField::DaemonBindAddress
            | ConfigField::DaemonPort
            | ConfigField::DaemonAllowInsecureLan,
        ) => Some(Msg::RestartRequired),
        _ => None,
    }
}

fn build_config_items(app: &App, row_width: usize) -> Vec<ListItem<'static>> {
    let config = &app.config;
    let palette = app.palette;
    let host_read_only = app.host_settings_read_only();
    let selected = app.config_selected;
    let editing = app.config_edit_buffer.is_some();
    let input_buffer = app.config_edit_buffer.as_deref().unwrap_or("");
    let input_cursor = app.config_edit_cursor;
    visible_config_items(config)
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let is_selected = i == selected;
            let is_text = item.kind == ConfigItemKind::Text;

            let prefix = if is_selected { "> " } else { "  " };
            let label = format!("{}{}: ", prefix, config_item_label(config.language, item));
            let locked = host_read_only && is_host_field(item.field);
            let hint = if is_text && is_selected && !editing && !locked {
                t(config.language, Msg::EnterToEdit)
            } else {
                ""
            };

            let value_width = row_width
                .saturating_sub(Line::raw(&label).width())
                .saturating_sub(Line::raw(hint).width());
            let display_value = if is_selected && editing && is_text {
                edit_display(item.field, input_buffer, input_cursor, value_width)
            } else if is_text {
                super::explorer::truncate_path_start(
                    &get_config_value(config, item.field, app.appearance.theme),
                    value_width,
                )
            } else {
                get_config_value(config, item.field, app.appearance.theme)
            };

            let (label_style, value_style) = if locked {
                (palette.disabled(), palette.disabled())
            } else if is_selected {
                (palette.selected(), palette.selected())
            } else {
                (Style::default(), Style::default().fg(palette.muted))
            };

            let row = Line::from(vec![
                Span::styled(label, label_style),
                Span::styled(display_value, value_style),
                Span::styled(hint.to_string(), Style::default().fg(palette.muted)),
            ]);
            let mut lines = Vec::new();
            if let Some(group) = config_group(item.field) {
                lines.push(Line::from(Span::styled(
                    t(config.language, group),
                    palette.heading(),
                )));
            }
            lines.push(row);
            ListItem::new(lines)
        })
        .collect()
}

fn config_item_label(lang: crate::i18n::Language, item: &ConfigItem) -> String {
    let tier = t(lang, item.label);
    match item.field {
        ConfigField::Preset(_, metric) => {
            let metric = match metric {
                PresetMetric::Crf => "CRF",
                PresetMetric::FilmGrain => t(lang, Msg::CfgFilmGrain),
                PresetMetric::NvencCq => "NVENC CQ",
                PresetMetric::QsvQuality => t(lang, Msg::CfgQsvQuality),
                PresetMetric::AmfQuality => t(lang, Msg::CfgAmfQuality),
            };
            format!("{tier} · {metric}")
        }
        _ => tier.to_string(),
    }
}

fn edit_display(field: ConfigField, value: &str, cursor: usize, max_width: usize) -> String {
    if max_width < 2 {
        return if max_width == 0 { "" } else { "|" }.to_string();
    }
    let mut characters: Vec<char> = if field == ConfigField::DaemonAuthToken {
        value.chars().map(|_| '•').collect()
    } else {
        value.chars().collect()
    };
    let cursor = cursor.min(characters.len());
    characters.insert(cursor, '|');
    let full: String = characters.iter().collect();
    if Line::raw(&full).width() <= max_width {
        return full;
    }

    let mut start = 0;
    while start < cursor {
        let prefix_width = usize::from(start > 0);
        let visible: String = characters[start..=cursor].iter().collect();
        if prefix_width + Line::raw(&visible).width() <= max_width {
            break;
        }
        start += 1;
    }

    let mut display = if start > 0 {
        "…".to_string()
    } else {
        String::new()
    };
    for (index, character) in characters.iter().enumerate().skip(start) {
        let more = index + 1 < characters.len();
        let candidate = format!("{display}{character}{}", if more { "…" } else { "" });
        if Line::raw(&candidate).width() > max_width {
            if more && Line::raw(format!("{display}…")).width() <= max_width {
                display.push('…');
            }
            break;
        }
        display.push(*character);
    }
    display
}

fn config_group(field: ConfigField) -> Option<Msg> {
    match field {
        ConfigField::Language => Some(Msg::GroupGeneral),
        ConfigField::Theme => Some(Msg::GroupAppearance),
        ConfigField::SvtPreset => Some(Msg::GroupPerformance),
        ConfigField::QualityPreset => Some(Msg::GroupQuality),
        ConfigField::Preset(PresetTier::Sd, PresetMetric::Crf) => Some(Msg::GroupRateFactors),
        ConfigField::OutputSuffix => Some(Msg::GroupOutput),
        ConfigField::AudioLanguages => Some(Msg::CfgGroupTracks),
        ConfigField::AudioDefaultMode => Some(Msg::GroupAudio),
        ConfigField::DaemonBindAddress => Some(Msg::GroupDaemon),
        ConfigField::DiscMakemkvconPath => Some(Msg::CfgGroupDisc),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rendered rows of the Configuration screen with the cursor on
    /// `field`, as (text, modifier of the row's first cell) per line.
    fn rendered_rows(app: &mut App, field: ConfigField) -> Vec<(String, Modifier)> {
        use ratatui::{Terminal, backend::TestBackend};
        app.config_selected = visible_config_items(&app.config)
            .iter()
            .position(|item| item.field == field)
            .unwrap();
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
        terminal.draw(|f| render_config_screen(f, app)).unwrap();
        let buffer = terminal.backend().buffer();
        (0..buffer.area.height)
            .map(|y| {
                let text: String = (0..buffer.area.width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect();
                let first = (0..buffer.area.width)
                    .find(|&x| buffer[(x, y)].symbol() == ">")
                    .map_or(Modifier::empty(), |x| buffer[(x, y)].modifier);
                (text, first)
            })
            .collect()
    }

    fn remote_attach(local: bool) -> App {
        let (mut app, _sent, events) = crate::app::tests::attached_app();
        events
            .send(crate::daemon::client::ClientEvent::Reply {
                request: crate::daemon::client::RequestKind::SettingsAccess,
                result: Ok(serde_json::json!({"local": local})),
            })
            .unwrap();
        app.process_client_events();
        app.clear_message();
        app
    }

    #[test]
    fn host_rows_render_dimmed_with_a_note_for_a_remote_attach() {
        let mut app = remote_attach(false);
        let lang = app.config.language;
        let note = t(lang, Msg::HostSettingsReadOnly);

        let rows = rendered_rows(&mut app, ConfigField::DaemonPort);
        let port = rows
            .iter()
            .find(|(text, _)| text.contains(&format!("> {}", t(lang, Msg::CfgDaemonPort))))
            .expect("the port row");
        assert!(port.1.contains(Modifier::DIM));
        let screen: String = rows.iter().map(|(text, _)| text.as_str()).collect();
        let start: String = note.chars().take(20).collect();
        assert!(screen.contains(&start), "{screen}");

        let rows = rendered_rows(&mut app, ConfigField::Language);
        let language = rows
            .iter()
            .find(|(text, _)| text.contains(&format!("> {}", t(lang, Msg::CfgLanguage))))
            .expect("the language row");
        assert!(!language.1.contains(Modifier::DIM));
        assert_eq!(selected_config_hint(&app), None);
    }

    #[test]
    fn host_rows_render_normally_for_a_local_attach() {
        let mut app = remote_attach(true);
        let lang = app.config.language;

        let rows = rendered_rows(&mut app, ConfigField::DaemonPort);
        let port = rows
            .iter()
            .find(|(text, _)| text.contains(&format!("> {}", t(lang, Msg::CfgDaemonPort))))
            .expect("the port row");
        assert!(!port.1.contains(Modifier::DIM));
        assert_ne!(selected_config_hint(&app), Some(Msg::HostSettingsReadOnly));
    }

    /// The CRF selection row shows its translated mode, carries its hint, and
    /// is hidden with VMAF off.
    #[test]
    fn the_crf_mode_row_follows_vmaf_and_names_its_mode() {
        let mut app = crate::app::tests::empty_app();
        app.config = AppConfig::default();
        let index = visible_config_items(&app.config)
            .iter()
            .position(|item| item.field == ConfigField::CrfMode)
            .unwrap();
        assert_eq!(
            get_config_value(&app.config, ConfigField::CrfMode, app.appearance.theme),
            "Fixed"
        );
        app.config.quality.crf_mode = CrfMode::Auto;
        assert_eq!(
            get_config_value(&app.config, ConfigField::CrfMode, app.appearance.theme),
            "Automatic"
        );
        app.config_selected = index;
        assert_eq!(selected_config_hint(&app), Some(Msg::CrfModeHint));

        app.config.quality.vmaf_enabled = false;
        assert!(
            !visible_config_items(&app.config)
                .iter()
                .any(|item| item.field == ConfigField::CrfMode)
        );
    }

    #[test]
    fn a_fractional_vmaf_threshold_keeps_its_decimals() {
        let mut config = AppConfig::default();
        config.quality.vmaf_threshold = 93.25;
        let index = visible_config_items(&config)
            .iter()
            .position(|item| item.field == ConfigField::VmafThreshold)
            .unwrap();

        let field = visible_config_items(&config)[index].field;
        assert_eq!(get_config_value(&config, field, Theme::default()), "93.25");
        config.quality.vmaf_threshold = 95.0;
        assert_eq!(get_config_value(&config, field, Theme::default()), "95");
    }

    #[test]
    fn daemon_tokens_are_masked_at_rest_and_while_editing() {
        let mut config = AppConfig::default();
        config.daemon.auth_token = "secret-value".to_string();
        let index = visible_config_items(&config)
            .iter()
            .position(|item| item.field == ConfigField::DaemonAuthToken)
            .unwrap();

        let field = visible_config_items(&config)[index].field;
        assert!(!get_config_value(&config, field, Theme::default()).contains("secret-value"));
        assert!(
            !edit_display(ConfigField::DaemonAuthToken, "secret-value", 6, 40)
                .contains("secret-value")
        );
    }

    #[test]
    fn edited_values_keep_the_cursor_inside_the_visible_row() {
        let display = edit_display(ConfigField::OutputDirectory, "/a/very/long/path", 17, 8);
        assert!(display.contains('|'));
        assert!(Line::raw(display).width() <= 8);
    }

    #[test]
    fn output_directory_row_is_shown_while_writing_next_to_the_source() {
        let config = AppConfig::default();
        assert!(config.output.same_directory);
        assert!(
            visible_config_items(&config)
                .iter()
                .any(|item| item.field == ConfigField::OutputDirectory)
        );
    }

    #[test]
    fn configuration_rows_have_section_boundaries() {
        assert_eq!(config_group(ConfigField::Language), Some(Msg::GroupGeneral));
        assert_eq!(config_group(ConfigField::NvencPreset), None);
        assert_eq!(
            config_group(ConfigField::DaemonBindAddress),
            Some(Msg::GroupDaemon)
        );
        assert_eq!(
            config_group(ConfigField::AudioLanguages),
            Some(Msg::CfgGroupTracks)
        );
        assert_eq!(
            config_group(ConfigField::AudioDefaultMode),
            Some(Msg::GroupAudio)
        );
        assert_eq!(
            config_group(ConfigField::DiscMakemkvconPath),
            Some(Msg::CfgGroupDisc)
        );
    }

    #[test]
    fn local_settings_have_rows_but_no_daemon_paths() {
        let local: Vec<_> = CONFIG_ITEMS
            .iter()
            .filter(|item| {
                item.field != ConfigField::DaemonAutostart
                    && config_field_path(item.field).is_none()
            })
            .map(|item| {
                assert!(!is_host_field(item.field));
                assert_eq!(item.kind, ConfigItemKind::Cycle);
                assert_eq!(config_group(item.field), Some(Msg::GroupAppearance));
                match item.field {
                    ConfigField::Theme => "theme",
                    other => panic!("unclassified setting {other:?}"),
                }
            })
            .collect();
        let serialized =
            toml::Table::try_from(crate::config::appearance::Appearance::default()).unwrap();
        assert_eq!(
            local,
            serialized.keys().map(String::as_str).collect::<Vec<_>>()
        );
    }

    #[test]
    fn theme_preview_keeps_the_value_and_keys_visible_at_minimum_size() {
        use ratatui::{Terminal, backend::TestBackend};
        let mut app = crate::app::tests::empty_app();
        app.clear_message();
        app.config_selected = visible_config_items(&app.config)
            .iter()
            .position(|item| item.field == ConfigField::Theme)
            .unwrap();
        app.preview_theme(Theme::CatppuccinLatte);
        assert_eq!(selected_config_hint(&app), Some(Msg::ThemeHint));
        for lang in crate::i18n::Language::ALL {
            app.config.language = lang;
            for (width, height) in [(80, 24), (100, 30)] {
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                terminal.draw(|f| render_config_screen(f, &app)).unwrap();
                // Skip continuation cells of double-width characters.
                let buffer = terminal.backend().buffer();
                let mut text = String::new();
                for y in 0..height {
                    let mut x = 0;
                    while x < width {
                        let symbol = buffer[(x, y)].symbol();
                        text.push_str(symbol);
                        x += u16::try_from(Line::raw(symbol).width().max(1)).unwrap();
                    }
                    text.push('\n');
                }
                for label in [
                    Msg::GroupAppearance,
                    Msg::CfgTheme,
                    Msg::UnsavedChanges,
                    Msg::Save,
                    Msg::Back,
                ] {
                    assert!(
                        text.contains(t(lang, label)),
                        "{lang:?} {label:?} at {width}×{height}"
                    );
                }
                assert!(text.contains(Theme::CatppuccinLatte.name()));
                assert_eq!(text.contains(t(lang, Msg::ThemePreview)), height >= 30);
                assert_eq!(text.contains("60%"), height >= 30);
            }
        }
    }

    #[test]
    fn configuration_rows_cover_every_serialized_setting() {
        let mut actual: Vec<String> = CONFIG_ITEMS
            .iter()
            .filter_map(|item| config_field_path(item.field))
            .collect();
        actual.sort();
        actual.dedup();

        let mut expected: Vec<String> = crate::config::settings::SERIALIZED_SETTING_PATHS
            .iter()
            .map(|path| (*path).to_string())
            .collect();
        expected.sort();

        assert_eq!(actual, expected);
    }
}
