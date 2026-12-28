use super::common::wrapped_rows;
use super::dashboard;
use super::icons::{Borders, Icon};
use crate::app::App;
use crate::config::appearance::Appearance;
use crate::config::{
    AppConfig, AudioConfig, AudioMode, CrfMode, Encoder, EncodingPreset, ProbeStatus,
    QualityPreset, VvcConfig,
};
use crate::i18n::{Msg, t};
use crate::utils::DependencyReport;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Gauge, List, ListItem, Paragraph, Wrap},
};

/// How a config item's value is changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigItemKind {
    /// ← → cycles through a fixed set of named options
    Cycle,
    /// ← → increments / decrements a number; Enter opens an inline editor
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
    Icons,
    Borders,
    Motion,
    Encoder,
    VmafThreshold,
    VmafEnabled,
    DeleteSource,
    CrfMode,
    SvtPreset,
    NvencPreset,
    VvcPreset,
    QualityPreset,
    VvcQp,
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
        label: Msg::CfgIcons,
        kind: ConfigItemKind::Cycle,
        field: ConfigField::Icons,
    },
    ConfigItem {
        label: Msg::CfgBorders,
        kind: ConfigItemKind::Cycle,
        field: ConfigField::Borders,
    },
    ConfigItem {
        label: Msg::CfgMotion,
        kind: ConfigItemKind::Toggle,
        field: ConfigField::Motion,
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
        label: Msg::CfgVvcPreset,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::VvcPreset,
    },
    ConfigItem {
        label: Msg::CfgVvcQp,
        kind: ConfigItemKind::Numeric,
        field: ConfigField::VvcQp,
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
        ConfigField::VvcQp => "vvc.qp",
        ConfigField::VvcPreset => "vvc.preset",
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
        ConfigField::DaemonAutostart
        | ConfigField::Theme
        | ConfigField::Icons
        | ConfigField::Borders
        | ConfigField::Motion => return None,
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
/// Rows of an encoder that is not selected are hidden and keep their values, as
/// are those an experimental codec ignores: quality presets, the CRF search and
/// source deletion.
pub fn visible_config_items(config: &AppConfig) -> Vec<&'static ConfigItem> {
    let show_rf = config.quality_preset == QualityPreset::Custom;
    CONFIG_ITEMS
        .iter()
        .filter(|item| show_rf || !matches!(item.field, ConfigField::Preset(_, _)))
        .filter(|item| field_encoder(item.field).is_none_or(|encoder| encoder == config.encoder))
        .filter(|item| {
            config.quality.vmaf_enabled
                || !matches!(
                    item.field,
                    ConfigField::VmafThreshold | ConfigField::DeleteSource | ConfigField::CrfMode
                )
        })
        .filter(|item| {
            config.encoder != Encoder::SvtAv2
                || !matches!(
                    item.field,
                    ConfigField::OutputContainer
                        | ConfigField::VmafEnabled
                        | ConfigField::VmafThreshold
                )
        })
        .filter(|item| picture_item_visible(config, item.field))
        .filter(|item| !config.encoder.codec().is_experimental() || !av1_only(item.field))
        .filter(|item| {
            item.field != ConfigField::DaemonAutostart || crate::daemon::service::supported()
        })
        .collect()
}

/// Whether experimental codecs ignore `field`.
fn av1_only(field: ConfigField) -> bool {
    matches!(
        field,
        ConfigField::QualityPreset
            | ConfigField::CrfMode
            | ConfigField::DeleteSource
            | ConfigField::VideoDeleteProcessedSource
            | ConfigField::VideoDeleteHdr10PlusSource
    )
}

/// The only encoder that uses `field`, if it is specific to one.
fn field_encoder(field: ConfigField) -> Option<Encoder> {
    match field {
        ConfigField::SvtPreset
        | ConfigField::Preset(_, PresetMetric::Crf | PresetMetric::FilmGrain) => {
            Some(Encoder::SvtAv1)
        }
        ConfigField::NvencPreset | ConfigField::Preset(_, PresetMetric::NvencCq) => {
            Some(Encoder::Nvenc)
        }
        ConfigField::Preset(_, PresetMetric::QsvQuality) => Some(Encoder::Qsv),
        ConfigField::Preset(_, PresetMetric::AmfQuality) => Some(Encoder::Amf),
        ConfigField::VvcQp | ConfigField::VvcPreset => Some(Encoder::Vvenc),
        _ => None,
    }
}

/// The lowest and highest value a numeric row accepts.
pub fn number_range(field: ConfigField) -> Option<(u16, u16)> {
    let max = match field {
        ConfigField::VmafThreshold => 100,
        ConfigField::SvtPreset => 13,
        ConfigField::VvcPreset => VvcConfig::MAX_PRESET.into(),
        ConfigField::OpusBitratePerChannel => {
            return Some((AudioConfig::MIN_PER_CHANNEL, AudioConfig::MAX_PER_CHANNEL));
        }
        ConfigField::Preset(_, PresetMetric::FilmGrain) => 50,
        ConfigField::VvcQp | ConfigField::Preset(..) => {
            u16::from(field_encoder(field)?.max_quality())
        }
        _ => return None,
    };
    Some((0, max))
}

/// The highlighted config row.
pub fn selected_config_item(app: &App) -> Option<&'static ConfigItem> {
    visible_config_items(&app.config)
        .get(app.config_selected)
        .copied()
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
fn audio_mode_name(lang: crate::i18n::Language, mode: AudioMode) -> &'static str {
    t(
        lang,
        match mode {
            AudioMode::Copy => Msg::CopyTracks,
            AudioMode::Opus => Msg::CfgAudioModeOpus,
        },
    )
}

/// Display a field from either the daemon draft or the local appearance preview.
pub fn get_config_value(config: &AppConfig, field: ConfigField, look: &Appearance) -> String {
    let value = match field {
        ConfigField::Theme => look.theme.name().to_owned(),
        ConfigField::Icons => look.icons.name().to_owned(),
        ConfigField::Borders => t(
            config.language,
            match look.borders {
                Borders::Rounded => Msg::BordersRounded,
                Borders::Plain => Msg::BordersPlain,
            },
        )
        .to_owned(),
        ConfigField::Motion => bool_display(config.language, look.motion),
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
        ConfigField::VvcQp => config.vvc.qp.to_string(),
        ConfigField::VvcPreset => config.vvc.preset.to_string(),
        ConfigField::Preset(tier, metric) => {
            preset_value(preset_for_tier(&config.presets, tier), metric).to_string()
        }
        ConfigField::OutputSuffix => config.output.suffix.clone(),
        ConfigField::OutputContainer => config.output.container.clone(),
        ConfigField::SameDirectory => bool_display(config.language, config.output.same_directory),
        ConfigField::OutputDirectory => config.output.output_directory.clone().unwrap_or_default(),
        ConfigField::AudioLanguages => config.tracks.preferred_audio_languages.join(", "),
        ConfigField::SubtitleLanguages => config.tracks.preferred_subtitle_languages.join(", "),
        ConfigField::SelectAllFallback => {
            bool_display(config.language, config.tracks.select_all_fallback)
        }
        ConfigField::AudioDefaultMode => {
            audio_mode_name(config.language, config.audio.default_mode).to_string()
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
        ConfigField::DaemonBrowseRoot => config.daemon.browse_root.clone(),
        ConfigField::DiscMakemkvconPath => config.disc.makemkvcon_path.clone().unwrap_or_default(),
        ConfigField::DiscStagingDirectory => {
            config.disc.staging_directory.clone().unwrap_or_default()
        }
        // Never the secret itself. The daemon always has one, but does not send it.
        ConfigField::DaemonAuthToken => "••••••••".to_string(),
        ConfigField::DaemonAllowInsecureLan => {
            bool_display(config.language, config.daemon.allow_insecure_lan)
        }
        ConfigField::DaemonBehindProxy => bool_display(config.language, config.daemon.behind_proxy),
    };
    let meaning = match field {
        _ if !value.is_empty() => return value,
        ConfigField::OutputSuffix => Msg::ValueNone,
        ConfigField::OutputDirectory => Msg::ValueNotSet,
        ConfigField::DaemonBrowseRoot => Msg::ValueUnrestricted,
        ConfigField::DiscMakemkvconPath => Msg::ValueAutomatic,
        ConfigField::DiscStagingDirectory => Msg::ValueSystemTemp,
        ConfigField::AudioLanguages | ConfigField::SubtitleLanguages => Msg::ValueAllTracks,
        _ => return value,
    };
    t(config.language, meaning).to_owned()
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

/// Localized label for a dependency report key.
fn dep_label(key: &str) -> Msg {
    match key {
        "ffmpeg" => Msg::DepFfmpeg,
        "hevc" => Msg::DepHevc,
        "h264" => Msg::DepH264,
        "vc1" => Msg::DepVc1,
        "libsvtav1" => Msg::DepSvtAv1,
        "libvmaf" => Msg::DepVmaf,
        "libopus" => Msg::DepOpus,
        "libplacebo" => Msg::DepLibplacebo,
        _ => Msg::DepMakemkv,
    }
}

/// Dependencies rows of experimental outputs. The daemon's sample encodes give
/// their state, not a check on this machine.
pub const CODEC_ROWS: [DependencyReport; 3] = [
    DependencyReport {
        key: "vvc_mkv",
        installed: false,
        command: None,
    },
    DependencyReport {
        key: "vvc_mp4",
        installed: false,
        command: None,
    },
    DependencyReport {
        key: "av2_mp4",
        installed: false,
        command: None,
    },
];

/// Label and daemon result of a row of [`CODEC_ROWS`].
fn codec_row(app: &App, key: &str) -> Option<(String, ProbeStatus)> {
    let (encoder, container) = match key {
        "vvc_mkv" => (Encoder::Vvenc, "mkv"),
        "vvc_mp4" => (Encoder::Vvenc, "mp4"),
        "av2_mp4" => (Encoder::SvtAv2, "mp4"),
        _ => return None,
    };
    let name = encoder.display_name_in(app.config.language);
    let status = app.session.codec_support.status(encoder.codec(), container);
    Some((format!("{name} · {}", container.to_uppercase()), status))
}

/// Render the read-only Dependencies screen: one row per prerequisite with
/// its status and the install command for this machine.
pub(super) fn deps_keys(app: &App) -> Vec<(&'static str, Msg)> {
    let mut keys = vec![("↑↓", Msg::Navigate)];
    if app
        .deps_report
        .get(app.deps_selected)
        .is_some_and(|dep| dep.command.is_some())
    {
        keys.push(("y", Msg::DepCopyCommand));
    }
    keys.extend([("Esc", Msg::Back), ("q", Msg::Quit)]);
    keys
}

pub fn render_deps_screen(f: &mut Frame, app: &mut App) {
    let palette = app.palette;
    let lang = app.config.language;
    let area = dashboard::page(f, app, Msg::DepsTitle, &deps_keys(app), 8);
    // Experimental outputs are optional and do not count as missing.
    let missing = app
        .deps_report
        .iter()
        .filter(|dep| !dep.installed && codec_row(app, dep.key).is_none())
        .count();
    let mut panel = palette.block(true);
    if missing > 0 {
        panel = panel.title(Line::styled(
            format!(
                " {} {}: {missing} ",
                palette.icon(Icon::Error),
                t(lang, Msg::DepMissing)
            ),
            Style::new().fg(palette.danger),
        ));
    }
    let inner = panel.inner(area);
    let width = inner.width;
    let items = app.deps_report.iter().enumerate().map(|(i, dep)| {
        let codec = codec_row(app, dep.key);
        let problem = codec.as_ref().and_then(|(_, status)| status.problem());
        let (mark, status, color) = if problem.is_some() {
            (Icon::Waiting, Msg::DepsNotAvailable, palette.muted)
        } else if dep.installed || codec.is_some() {
            (Icon::Success, Msg::DepInstalled, palette.success)
        } else {
            (Icon::Error, Msg::DepMissing, palette.danger)
        };
        let cursor = if i == app.deps_selected { ">" } else { " " };
        let row = dashboard::file_row(
            &format!("{cursor} {} ", palette.icon(mark)),
            codec
                .as_ref()
                .map_or_else(|| t(lang, dep_label(dep.key)), |(label, _)| label),
            &format!(" {}", t(lang, status)),
            width,
        );
        let style = if i == app.deps_selected {
            palette.selected()
        } else {
            Style::new().fg(color)
        };
        let mut lines = vec![Line::styled(row, style)];
        if problem.is_some() || (codec.is_none() && !dep.installed) {
            let (hint, color) = match (problem, dep.command) {
                (Some(problem), _) => (t(lang, problem), palette.muted),
                (None, Some(command)) => (command, palette.text),
                (None, None) => (t(lang, Msg::DepNoCommand), palette.warning),
            };
            lines.extend(
                wrap_words(hint, usize::from(width).saturating_sub(6))
                    .into_iter()
                    .enumerate()
                    .map(|(n, text)| {
                        let mark = if n == 0 { "→" } else { " " };
                        Line::styled(format!("    {mark} {text}"), Style::new().fg(color))
                    }),
            );
        }
        ListItem::new(lines)
    });
    let items: Vec<ListItem> = items.collect();
    app.deps_list_state.select(Some(app.deps_selected));
    dashboard::fill_panel(&mut app.deps_list_state, &items, inner.height);
    f.render_stateful_widget(
        List::new(items).block(panel),
        area,
        &mut app.deps_list_state,
    );
}

/// Break text at spaces, and inside a word wider than a line, so a long install
/// command stays readable in full.
fn wrap_words(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split(' ') {
        let line = lines.last_mut().unwrap();
        if Line::raw(word).width() > width {
            if !line.is_empty() {
                lines.push(String::new());
            }
            for c in word.chars() {
                let line = lines.last_mut().unwrap();
                if !line.is_empty() && Line::raw(format!("{line}{c}")).width() > width {
                    lines.push(String::from(c));
                } else {
                    line.push(c);
                }
            }
        } else if line.is_empty() {
            line.push_str(word);
        } else if Line::raw(line.as_str()).width() + 1 + Line::raw(word).width() <= width {
            line.push(' ');
            line.push_str(word);
        } else {
            lines.push(word.to_owned());
        }
    }
    lines
}

/// The actions the highlighted row accepts, or those of the inline editor.
pub(super) fn config_keys(app: &App) -> Vec<(&'static str, Msg)> {
    if app.config_edit_buffer.is_some() {
        return vec![
            ("←→", Msg::Navigate),
            ("Enter", Msg::Confirm),
            ("Esc", Msg::Cancel),
        ];
    }
    row_keys(app, selected_config_item(app))
}

fn row_keys(app: &App, item: Option<&ConfigItem>) -> Vec<(&'static str, Msg)> {
    let mut keys = vec![("↑↓", Msg::Navigate), ("Tab", Msg::NextSection)];
    if let Some(item) = item
        && !app.daemon_blocked()
        && !(app.host_settings_read_only() && is_host_field(item.field))
    {
        if item.kind == ConfigItemKind::Text {
            keys.push(("Enter", Msg::EditText));
        } else {
            keys.push(("←→", Msg::Adjust));
        }
        if item.kind == ConfigItemKind::Numeric {
            keys.push(("Enter", Msg::EditValue));
        }
        if matches!(
            item.field,
            ConfigField::OutputDirectory
                | ConfigField::DaemonBrowseRoot
                | ConfigField::DiscStagingDirectory
        ) {
            keys.push(("b", Msg::Browse));
        }
    }
    keys.extend([
        ("d", Msg::DepsTitle),
        ("s", Msg::Save),
        ("Esc", Msg::Back),
        ("q", Msg::Quit),
    ]);
    keys
}

/// The footer, padded to the tallest one of any row, so the list keeps its
/// height as the cursor moves and while a value is typed.
fn config_footer(app: &App, width: u16) -> Vec<Line<'static>> {
    let mut footer = dashboard::footer(app, width, &config_keys(app));
    let tallest = visible_config_items(&app.config)
        .into_iter()
        .map(|item| dashboard::help_footer(app, width, &row_keys(app, Some(item))).len())
        .max()
        .unwrap_or(0);
    footer.resize(tallest.max(footer.len()), Line::default());
    footer
}

pub fn render_config_screen(f: &mut Frame, app: &mut App) {
    let palette = app.palette;
    let lang = app.config.language;
    let item = selected_config_item(app);
    let footer = config_footer(app, dashboard::page_width(f));
    let area = dashboard::page_with_footer(f, app, Msg::Configuration, footer, 8);

    let hints: Vec<Line> = selected_config_hints(app)
        .into_iter()
        .map(|(hint, warning)| {
            let color = if warning {
                palette.warning
            } else {
                palette.text
            };
            Line::styled(t(lang, hint), Style::new().fg(color))
        })
        .collect();
    let preview_rows = if f.area().height >= 30
        && item.is_some_and(|item| config_section(item.field) == Msg::GroupAppearance)
    {
        5
    } else {
        0
    };
    let [list_area, preview, hint_area] = Layout::vertical([
        Constraint::Min(5),
        Constraint::Length(preview_rows),
        Constraint::Length(hint_rows(app, area.width)),
    ])
    .areas(area);
    if preview_rows > 0 {
        render_theme_preview(f, app, preview);
    }

    // The title names the section even when its heading has scrolled away.
    let mut title = format!(" {} ", t(lang, Msg::Settings));
    if let Some(item) = item {
        title = format!("{title}· {} ", t(lang, config_section(item.field)));
    }
    let items = build_config_items(app, list_area.width.saturating_sub(2) as usize);
    app.config_list_state.select(Some(app.config_selected));
    dashboard::fill_panel(
        &mut app.config_list_state,
        &items,
        list_area.height.saturating_sub(2),
    );
    let list = List::new(items)
        .block(palette.block(true).title(title))
        .scroll_padding(1);
    f.render_stateful_widget(list, list_area, &mut app.config_list_state);
    f.render_widget(
        Paragraph::new(hints).centered().wrap(Wrap { trim: true }),
        hint_area,
    );
}

/// A static example, never connected to job progress.
fn render_theme_preview(f: &mut Frame, app: &App, area: Rect) {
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
            format!("   {} {}", p.icon(Icon::Success), t(lang, Msg::Success)),
            Style::new().fg(p.success),
        ),
        Span::styled(
            format!(
                "   {} {}",
                p.icon(Icon::Warning),
                t(lang, Msg::QualityWarning)
            ),
            Style::new().fg(p.warning),
        ),
        Span::styled(
            format!("   {} {}", p.icon(Icon::Error), t(lang, Msg::Error)),
            Style::new().fg(p.danger),
        ),
        Span::styled(
            format!(
                "   {} {}",
                p.busy(Icon::Busy),
                t(lang, Msg::StatusAnalyzing)
            ),
            Style::new().fg(p.info),
        ),
    ]);
    f.render_widget(
        Paragraph::new(samples).centered().wrap(Wrap { trim: true }),
        labels,
    );
    f.render_widget(
        Gauge::default().gauge_style(p.progress()).percent(60),
        gauge,
    );
}

/// Descriptions of the current row; `true` marks a warning.
fn selected_config_hints(app: &App) -> Vec<(Msg, bool)> {
    selected_config_item(app).map_or_else(Vec::new, |item| config_hints(app, item.field))
}

fn config_hints(app: &App, field: ConfigField) -> Vec<(Msg, bool)> {
    if app.host_settings_read_only() && is_host_field(field) {
        return vec![(Msg::HostSettingsReadOnly, false)];
    }
    let hint = match field {
        ConfigField::DeleteSource => return vec![(Msg::DeleteSourceWarning, true)],
        ConfigField::VideoDeleteProcessedSource => {
            return vec![(Msg::DeleteProcessedSourceWarning, true)];
        }
        ConfigField::VideoDeleteHdr10PlusSource => {
            return vec![(Msg::DeleteHdr10PlusSourceWarning, true)];
        }
        // Once saved, this TUI can no longer turn it off.
        ConfigField::DaemonBehindProxy => return vec![(Msg::DescBehindProxy, true)],
        ConfigField::DaemonAllowInsecureLan => {
            return vec![
                (Msg::InsecureLanWarning, true),
                (Msg::RestartRequired, false),
            ];
        }
        ConfigField::DaemonBindAddress => {
            return vec![(Msg::DescBindAddress, false), (Msg::RestartRequired, false)];
        }
        ConfigField::DaemonPort => {
            return vec![(Msg::DescPort, false), (Msg::RestartRequired, false)];
        }
        ConfigField::Language => Msg::DescLanguage,
        ConfigField::Theme => Msg::ThemeHint,
        ConfigField::Icons => Msg::IconsHint,
        ConfigField::Borders => Msg::DescBorders,
        ConfigField::Motion => Msg::MotionHint,
        ConfigField::Encoder if app.config.encoder.codec().is_experimental() => {
            let mut hints = vec![(
                if app.config.encoder == Encoder::SvtAv2 {
                    Msg::DescSvtAv2
                } else {
                    Msg::DescVvenc
                },
                true,
            )];
            hints.extend(codec_problem(app).map(|problem| (problem, true)));
            return hints;
        }
        ConfigField::Encoder => Msg::DescEncoder,
        ConfigField::VmafThreshold => Msg::DescVmafThreshold,
        ConfigField::VmafEnabled => Msg::DescVmafEnabled,
        ConfigField::CrfMode => Msg::CrfModeHint,
        ConfigField::SvtPreset => Msg::DescSvtPreset,
        ConfigField::NvencPreset => Msg::DescNvencPreset,
        ConfigField::VvcQp => Msg::DescVvcQp,
        ConfigField::VvcPreset => Msg::DescVvcPreset,
        ConfigField::QualityPreset => Msg::DescQualityPreset,
        ConfigField::Preset(_, PresetMetric::FilmGrain) => Msg::DescFilmGrain,
        ConfigField::Preset(..) if app.config.quality.searches_crf() => Msg::DescRateFactorAuto,
        ConfigField::Preset(..) => Msg::DescRateFactor,
        ConfigField::OutputSuffix => Msg::DescOutputSuffix,
        ConfigField::OutputContainer => {
            if let Some(problem) = codec_problem(app) {
                return vec![(problem, true)];
            }
            Msg::DescOutputContainer
        }
        ConfigField::SameDirectory => Msg::DescSameDirectory,
        ConfigField::OutputDirectory => Msg::DescOutputDirectory,
        ConfigField::AudioLanguages | ConfigField::SubtitleLanguages => Msg::DescTrackLanguages,
        ConfigField::SelectAllFallback => Msg::DescSelectAllFallback,
        ConfigField::AudioDefaultMode => Msg::DescAudioMode,
        ConfigField::OpusBitratePerChannel => Msg::DescOpusBitrate,
        ConfigField::SkipAlreadyOpus => Msg::DescSkipOpus,
        ConfigField::VideoCrop => Msg::DescCrop,
        ConfigField::VideoDeinterlace => Msg::DescDeinterlace,
        ConfigField::VideoInverseTelecine => Msg::InverseTelecineHint,
        ConfigField::VideoDiscRipsOnly => Msg::DescDiscRipsOnly,
        ConfigField::DaemonAutostart => Msg::CfgDaemonAutostartHint,
        ConfigField::DaemonBrowseRoot => Msg::DescBrowseRoot,
        ConfigField::DaemonAuthToken => Msg::DescAccessToken,
        ConfigField::DiscMakemkvconPath => Msg::DescMakemkvconPath,
        ConfigField::DiscStagingDirectory => Msg::DescStagingDirectory,
    };
    vec![(hint, false)]
}

/// Why the daemon cannot write the drafted codec in the drafted container.
fn codec_problem(app: &App) -> Option<Msg> {
    let codec = app.config.encoder.codec();
    let container = app.config.output.for_codec(codec).container;
    let support = app.session.codec_support;
    support.status(codec, &container).problem()
}

/// The rows of the tallest description at `width`, so the list keeps its
/// height as the cursor moves.
fn hint_rows(app: &App, width: u16) -> u16 {
    visible_config_items(&app.config)
        .iter()
        .map(|item| {
            config_hints(app, item.field)
                .iter()
                .map(|(hint, _)| wrapped_rows(t(app.config.language, *hint), width))
                .sum()
        })
        .max()
        .unwrap_or(0)
        .min(4)
}

/// Tells which settings differ from the saved ones, by stored value: the
/// displayed text is translated and masked.
fn changed_fields(app: &App) -> impl Fn(ConfigField) -> bool {
    let json = |config| serde_json::to_value(config).unwrap_or_default();
    let (draft, saved) = (json(&app.config), json(&app.saved_config));
    let (look, saved_look) = (app.appearance.clone(), app.saved_appearance.clone());
    move |field| match field {
        ConfigField::Theme => look.theme != saved_look.theme,
        ConfigField::Icons => look.icons != saved_look.icons,
        ConfigField::Borders => look.borders != saved_look.borders,
        ConfigField::Motion => look.motion != saved_look.motion,
        _ => config_field_path(field).is_some_and(|path| {
            let path = format!("/{}", path.replace('.', "/"));
            draft.pointer(&path) != saved.pointer(&path)
        }),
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
    let changed = changed_fields(app);
    let items = visible_config_items(config);
    // Three cells after the widest label, the last two for the arrow.
    let widest = items
        .iter()
        .map(|item| Line::raw(config_item_label(config.language, item)).width())
        .max();
    let column = (4 + widest.unwrap_or(0) + 3).min(row_width / 2);
    let mut section = None;
    items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let is_selected = i == selected;
            let is_text = item.kind == ConfigItemKind::Text;

            let cursor = if is_selected { '>' } else { ' ' };
            let mark = if changed(item.field) { '*' } else { ' ' };
            let mut label = format!(
                "{cursor} {mark} {}",
                config_item_label(config.language, item)
            );
            let padding = column.saturating_sub(Line::raw(&label).width() + 2).max(1);
            label.push_str(&" ".repeat(padding));
            let locked = host_read_only && is_host_field(item.field);
            let adjustable =
                is_selected && !is_text && !editing && !locked && !app.daemon_blocked();
            label.push_str(if adjustable { "‹ " } else { "  " });

            let value_width = row_width.saturating_sub(Line::raw(&label).width());
            let display_value = if is_selected && editing {
                edit_display(item.field, input_buffer, input_cursor, value_width)
            } else if is_text {
                super::explorer::truncate_path_start(
                    &get_config_value(config, item.field, &app.appearance),
                    value_width,
                )
            } else {
                get_config_value(config, item.field, &app.appearance)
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
                Span::styled(if adjustable { " ›" } else { "" }, value_style),
            ]);
            let mut lines = Vec::new();
            let group = config_section(item.field);
            if section.replace(group) != Some(group) {
                lines.push(Line::styled(t(config.language, group), palette.heading()));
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

/// The first row of the section after the one at `selected`, or before it,
/// wrapping at both ends.
pub fn adjacent_section(config: &AppConfig, selected: usize, forward: bool) -> usize {
    let mut section = None;
    let firsts: Vec<usize> = visible_config_items(config)
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            let group = config_section(item.field);
            section.replace(group) != Some(group)
        })
        .map(|(row, _)| row)
        .collect();
    let current = firsts.iter().rposition(|&row| row <= selected);
    crate::utils::cycle(&firsts, current.unwrap_or(0), forward)
}

/// The section a row belongs to. Its heading is drawn above the first visible
/// row, whichever rows the encoder and other settings hide.
fn config_section(field: ConfigField) -> Msg {
    match field {
        ConfigField::Language | ConfigField::Encoder => Msg::GroupGeneral,
        ConfigField::Theme | ConfigField::Icons | ConfigField::Borders | ConfigField::Motion => {
            Msg::GroupAppearance
        }
        ConfigField::SvtPreset | ConfigField::NvencPreset | ConfigField::VvcPreset => {
            Msg::GroupPerformance
        }
        ConfigField::QualityPreset
        | ConfigField::VvcQp
        | ConfigField::VmafEnabled
        | ConfigField::VmafThreshold
        | ConfigField::DeleteSource
        | ConfigField::CrfMode => Msg::GroupQuality,
        ConfigField::Preset(..) => Msg::GroupRateFactors,
        ConfigField::OutputSuffix
        | ConfigField::OutputContainer
        | ConfigField::SameDirectory
        | ConfigField::OutputDirectory => Msg::GroupOutput,
        ConfigField::AudioLanguages
        | ConfigField::SubtitleLanguages
        | ConfigField::SelectAllFallback => Msg::CfgGroupTracks,
        ConfigField::AudioDefaultMode
        | ConfigField::OpusBitratePerChannel
        | ConfigField::SkipAlreadyOpus => Msg::GroupAudio,
        ConfigField::VideoCrop
        | ConfigField::VideoDeinterlace
        | ConfigField::VideoInverseTelecine
        | ConfigField::VideoDiscRipsOnly
        | ConfigField::VideoDeleteProcessedSource
        | ConfigField::VideoDeleteHdr10PlusSource => Msg::GroupVideo,
        ConfigField::DaemonAutostart
        | ConfigField::DaemonBindAddress
        | ConfigField::DaemonPort
        | ConfigField::DaemonBrowseRoot
        | ConfigField::DaemonAuthToken
        | ConfigField::DaemonAllowInsecureLan
        | ConfigField::DaemonBehindProxy => Msg::GroupDaemon,
        ConfigField::DiscMakemkvconPath | ConfigField::DiscStagingDirectory => Msg::CfgGroupDisc,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::Modifier;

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

    fn drawn_lines(
        terminal: &mut ratatui::Terminal<ratatui::backend::TestBackend>,
        app: &mut App,
    ) -> Vec<String> {
        terminal.draw(|f| render_config_screen(f, app)).unwrap();
        let buffer = terminal.backend().buffer();
        (0..buffer.area.height)
            .map(|y| {
                (0..buffer.area.width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect()
            })
            .collect()
    }

    fn cursor_lines(lines: &[String]) -> Vec<usize> {
        (0..lines.len())
            .filter(|&y| lines[y].contains("> "))
            .collect()
    }

    #[test]
    fn moving_up_moves_the_cursor_before_the_list() {
        use ratatui::{Terminal, backend::TestBackend};
        let mut app = crate::app::tests::empty_app();
        // Wide enough for a one-line footer on every row, so the panel keeps its height.
        let mut terminal = Terminal::new(TestBackend::new(120, 24)).unwrap();
        app.config_selected = visible_config_items(&app.config).len() - 1;
        let before = drawn_lines(&mut terminal, &mut app);
        let top = before
            .iter()
            .position(|line| line.contains(t(app.config.language, Msg::Settings)))
            .unwrap()
            + 1;

        app.config_selected -= 2;
        let after = drawn_lines(&mut terminal, &mut app);

        assert_eq!(after[top], before[top]);
        // Two rows and the Disc heading between them.
        assert_eq!(cursor_lines(&after), [cursor_lines(&before)[0] - 3]);
    }

    #[test]
    fn dependencies_keep_their_scroll_position() {
        use ratatui::{Terminal, backend::TestBackend};
        let mut app = crate::app::tests::empty_app();
        app.clear_message();
        let keys = [
            "ffmpeg",
            "hevc",
            "h264",
            "vc1",
            "libsvtav1",
            "libvmaf",
            "libopus",
            "libplacebo",
            "makemkv",
        ];
        app.deps_report = keys
            .map(|key| crate::utils::DependencyReport {
                key,
                installed: false,
                command: None,
            })
            .to_vec();
        let mut terminal = Terminal::new(TestBackend::new(60, 21)).unwrap();
        let mut first_line = |app: &mut App| -> String {
            terminal.draw(|f| super::super::render(f, app)).unwrap();
            let buffer = terminal.backend().buffer();
            let line = |y: u16| -> String { (0..60).map(|x| buffer[(x, y)].symbol()).collect() };
            let title = (0..21).find(|&y| line(y).contains('╭')).unwrap();
            line(title + 1)
        };
        app.current_screen = crate::app::Screen::Dependencies;
        let top = first_line(&mut app);
        app.deps_selected = keys.len() - 1;
        let scrolled = first_line(&mut app);
        assert_ne!(scrolled, top);

        app.deps_selected -= 1;

        assert_eq!(first_line(&mut app), scrolled);
    }

    #[test]
    fn a_taller_panel_is_filled_when_the_last_row_is_selected() {
        use ratatui::{Terminal, backend::TestBackend};
        let mut app = crate::app::tests::empty_app();
        let mut fresh = crate::app::tests::empty_app();
        for app in [&mut app, &mut fresh] {
            app.clear_message();
            app.config_selected = visible_config_items(&app.config).len() - 1;
        }
        let draw_at = |app: &mut App, height| {
            drawn_lines(
                &mut Terminal::new(TestBackend::new(80, height)).unwrap(),
                app,
            )
        };
        draw_at(&mut app, 24);

        assert_eq!(draw_at(&mut app, 45), draw_at(&mut fresh, 45));
    }

    #[test]
    fn a_shrinking_list_keeps_the_cursor_on_screen() {
        use ratatui::{Terminal, backend::TestBackend};
        let mut app = crate::app::tests::empty_app();
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        app.config.quality_preset = QualityPreset::Custom;
        app.config_selected = visible_config_items(&app.config).len() - 1;
        drawn_lines(&mut terminal, &mut app);

        app.config.quality_preset = QualityPreset::High;
        app.clamp_settings_cursor();
        let lines = drawn_lines(&mut terminal, &mut app);

        let cursor = cursor_lines(&lines);
        assert_eq!(cursor.len(), 1, "{lines:#?}");
        let label = t(
            app.config.language,
            selected_config_item(&app).unwrap().label,
        );
        assert!(lines[cursor[0]].contains(label), "{lines:#?}");
    }

    /// Text of each line, without the continuation cells of wide characters.
    fn screen(app: &mut App, width: u16, height: u16) -> Vec<String> {
        use ratatui::{Terminal, backend::TestBackend};
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|f| super::super::render(f, app)).unwrap();
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| {
                let mut line = String::new();
                let mut x = 0;
                while x < width {
                    let symbol = buffer[(x, y)].symbol();
                    line.push_str(symbol);
                    x += u16::try_from(Line::raw(symbol).width().max(1)).unwrap();
                }
                line
            })
            .collect()
    }

    /// Settings with every row an encoder can show.
    fn full_settings(encoder: Encoder) -> App {
        let mut app = crate::app::tests::empty_app();
        app.clear_message();
        app.current_screen = crate::app::Screen::Configuration;
        app.config.quality_preset = QualityPreset::Custom;
        app.config.encoder = encoder;
        app.config.quality.delete_source_on_success = true;
        app.config.video.crop = true;
        app.config.video.deinterlace = true;
        app.saved_config.clone_from(&app.config);
        app
    }

    fn select(app: &mut App, field: ConfigField) {
        app.config_selected = visible_config_items(&app.config)
            .iter()
            .position(|item| item.field == field)
            .unwrap();
    }

    /// The labels of the rows marked as changed.
    fn marked(app: &mut App) -> Vec<String> {
        screen(app, 120, 100)
            .iter()
            .filter_map(|line| {
                let row = line.strip_prefix(" │")?;
                let row = row.strip_prefix("> * ").or(row.strip_prefix("  * "))?;
                Some(row.split("  ").next()?.to_owned())
            })
            .collect()
    }

    #[test]
    fn values_line_up_in_every_language() {
        // The cell where the value drawn after `label` starts, and the value.
        let value_at = |lines: &[String], label: &str| {
            let row = lines.iter().find_map(|line| {
                let row = line.strip_prefix(" │")?.strip_suffix("│ ")?;
                let row = row.strip_prefix("> ").or(row.strip_prefix("  "))?;
                let row = row.strip_prefix("  ").or(row.strip_prefix("* "))?;
                let rest = row.strip_prefix(label)?;
                rest.starts_with("  ")
                    .then_some(rest)
                    .or(rest.starts_with(" ‹").then_some(rest))
            });
            let row = row.unwrap_or_else(|| panic!("{label}\n{}", lines.join("\n")));
            let value = row.trim_start_matches([' ', '‹']);
            let gap = Line::raw(&row[..row.len() - value.len()]).width();
            (
                4 + Line::raw(label).width() + gap,
                value.trim_end_matches([' ', '›']).to_owned(),
            )
        };
        let mut app = full_settings(Encoder::SvtAv1);
        let path = "/a/folder/with/a/very/long/name/on/some/external/disk/Movies";
        app.config.output.output_directory = Some(path.into());
        for lang in crate::i18n::Language::ALL {
            app.config.language = lang;
            let items = visible_config_items(&app.config);
            let mut columns = Vec::new();
            for (index, item) in items.iter().enumerate() {
                let label = config_item_label(lang, item);
                app.config_selected = index;
                let (column, shown) = value_at(&screen(&mut app, 80, 24), &label);
                let value = get_config_value(&app.config, item.field, &app.appearance);
                if item.field == ConfigField::OutputDirectory {
                    assert!(shown.starts_with('…') && shown.ends_with("/disk/Movies"));
                } else {
                    assert_eq!(shown, value, "{lang:?} {label}");
                }
                let label_end = 4 + Line::raw(&label).width() + 3;
                if label_end <= 38 {
                    columns.push(column);
                } else {
                    assert_eq!(column, label_end, "{lang:?} {label}");
                }
                // Moving the cursor away does not move the value.
                app.config_selected = if index == 0 { 1 } else { index - 1 };
                let unselected = value_at(&screen(&mut app, 80, 24), &label);
                assert_eq!(unselected.0, column, "{lang:?} {label}");
            }
            columns.dedup();
            assert_eq!(columns.len(), 1, "{lang:?} {columns:?}");
        }
    }

    #[test]
    fn only_edited_rows_are_marked() {
        use crate::ui::theme::Theme;
        let label = |app: &App, msg| t(app.config.language, msg).to_owned();
        let mut app = full_settings(Encoder::SvtAv1);
        assert_eq!(marked(&mut app), Vec::<String>::new());

        app.config.output.suffix = "_new".into();
        assert_eq!(marked(&mut app), [label(&app, Msg::CfgOutputSuffix)]);
        app.config.clone_from(&app.saved_config);
        assert_eq!(marked(&mut app), Vec::<String>::new());

        app.preview_appearance(|draft| draft.theme = Theme::Nord);
        assert_eq!(marked(&mut app), [label(&app, Msg::CfgTheme)]);
        app.discard_settings();

        app.config.daemon.auth_token = "typed-secret".into();
        assert_eq!(marked(&mut app), [label(&app, Msg::CfgDaemonAuthToken)]);
        let lines = screen(&mut app, 120, 100).join("\n");
        assert!(!lines.contains("typed-secret"), "{lines}");
        app.discard_settings();

        app.config.language = crate::i18n::Language::Italian;
        assert_eq!(marked(&mut app), [label(&app, Msg::CfgLanguage)]);
        app.discard_settings();

        app.config.presets.uhd.crf += 1;
        assert_eq!(marked(&mut app), ["4K SDR · CRF"]);
    }

    #[test]
    fn only_the_selected_adjustable_row_has_arrows() {
        let arrows = |app: &mut App| -> Vec<String> {
            screen(app, 100, 40)
                .into_iter()
                .filter(|line| line.contains(['‹', '›']))
                .collect()
        };
        let mut app = full_settings(Encoder::SvtAv1);
        select(&mut app, ConfigField::VideoCrop);
        let rows = arrows(&mut app);
        assert_eq!(rows.len(), 1, "{rows:#?}");
        assert!(rows[0].contains("> ") && rows[0].contains("‹ Yes ›"));

        select(&mut app, ConfigField::VmafThreshold);
        assert!(arrows(&mut app)[0].contains("‹ 90 ›"));
        app.config_edit_buffer = Some("90".into());
        assert_eq!(arrows(&mut app), Vec::<String>::new());
        app.config_edit_buffer = None;
        app.session.reachable = false;
        assert_eq!(arrows(&mut app), Vec::<String>::new());

        select(&mut app, ConfigField::OutputSuffix);
        app.session.reachable = true;
        assert_eq!(arrows(&mut app), Vec::<String>::new());

        let mut remote = remote_attach(false);
        remote.current_screen = crate::app::Screen::Configuration;
        select(&mut remote, ConfigField::DaemonBehindProxy);
        assert_eq!(arrows(&mut remote), Vec::<String>::new());
        select(&mut remote, ConfigField::VmafEnabled);
        assert_eq!(arrows(&mut remote).len(), 1);

        app.preview_appearance(|draft| draft.icons = crate::ui::icons::Icons::Ascii);
        select(&mut app, ConfigField::VideoCrop);
        assert_eq!(arrows(&mut app), Vec::<String>::new());
        let lines = screen(&mut app, 100, 40).join("\n");
        assert!(lines.contains("< Yes >"), "{lines}");
    }

    #[test]
    fn empty_settings_say_what_they_mean() {
        use crate::i18n::Language;
        let mut app = full_settings(Encoder::SvtAv1);
        app.config.output.suffix.clear();
        app.config.output.output_directory = None;
        app.config.tracks.preferred_audio_languages.clear();
        app.config.tracks.preferred_subtitle_languages.clear();
        app.config.daemon.browse_root.clear();
        app.config.daemon.auth_token.clear();
        app.config.disc.makemkvcon_path = None;
        app.config.disc.staging_directory = None;
        for (field, meaning) in [
            (ConfigField::OutputSuffix, Msg::ValueNone),
            (ConfigField::OutputDirectory, Msg::ValueNotSet),
            (ConfigField::DaemonBrowseRoot, Msg::ValueUnrestricted),
            (ConfigField::DiscMakemkvconPath, Msg::ValueAutomatic),
            (ConfigField::DiscStagingDirectory, Msg::ValueSystemTemp),
            (ConfigField::AudioLanguages, Msg::ValueAllTracks),
            (ConfigField::SubtitleLanguages, Msg::ValueAllTracks),
        ] {
            for lang in Language::ALL {
                app.config.language = lang;
                let value = get_config_value(&app.config, field, &app.appearance);
                assert_eq!(value, t(lang, meaning), "{lang:?} {field:?}");
            }
            select(&mut app, field);
            crate::handle_key(&mut app, crossterm::event::KeyCode::Enter);
            assert_eq!(app.config_edit_buffer.as_deref(), Some(""), "{field:?}");
            crate::handle_key(&mut app, crossterm::event::KeyCode::Esc);
        }
        for item in visible_config_items(&app.config) {
            let value = get_config_value(&app.config, item.field, &app.appearance);
            assert!(!["", "—"].contains(&value.as_str()), "{:?}", item.field);
        }
        assert_eq!(
            get_config_value(&app.config, ConfigField::DaemonAuthToken, &app.appearance),
            "••••••••"
        );
    }

    #[test]
    fn every_setting_has_a_description() {
        let mut described = Vec::new();
        for encoder in Encoder::ALL {
            let mut app = full_settings(encoder);
            for (index, item) in visible_config_items(&app.config).iter().enumerate() {
                app.config_selected = index;
                assert_ne!(selected_config_hints(&app), [], "{:?}", item.field);
                described.push(item.field);
            }
        }
        for item in CONFIG_ITEMS {
            assert!(
                described.contains(&item.field)
                    || (item.field == ConfigField::DaemonAutostart
                        && !crate::daemon::service::supported()),
                "{:?} was never shown",
                item.field
            );
        }
    }

    #[test]
    fn rate_factors_are_described_as_a_starting_point_for_automatic_crf() {
        let mut app = full_settings(Encoder::SvtAv1);
        select(
            &mut app,
            ConfigField::Preset(PresetTier::Uhd, PresetMetric::Crf),
        );
        assert_eq!(selected_config_hints(&app), [(Msg::DescRateFactor, false)]);
        app.config.quality.crf_mode = CrfMode::Auto;
        assert_eq!(
            selected_config_hints(&app),
            [(Msg::DescRateFactorAuto, false)]
        );
        // Automatic CRF does nothing without VMAF.
        app.config.quality.vmaf_enabled = false;
        select(
            &mut app,
            ConfigField::Preset(PresetTier::Uhd, PresetMetric::Crf),
        );
        assert_eq!(selected_config_hints(&app), [(Msg::DescRateFactor, false)]);
    }

    #[test]
    fn deletion_and_network_risks_are_warnings() {
        let mut app = full_settings(Encoder::SvtAv1);
        let mut warnings = Vec::new();
        for index in 0..visible_config_items(&app.config).len() {
            app.config_selected = index;
            let hints = selected_config_hints(&app);
            warnings.extend(
                hints
                    .iter()
                    .filter(|(_, warning)| *warning)
                    .map(|(msg, _)| *msg),
            );
        }
        assert_eq!(
            warnings,
            [
                Msg::DeleteSourceWarning,
                Msg::DeleteProcessedSourceWarning,
                Msg::DeleteHdr10PlusSourceWarning,
                Msg::InsecureLanWarning,
                Msg::DescBehindProxy,
            ]
        );
        select(&mut app, ConfigField::DeleteSource);
        let warning = app.palette.warning;
        assert_eq!(hint_color(&mut app, Msg::DeleteSourceWarning), warning);
        select(&mut app, ConfigField::VideoCrop);
        let text = app.palette.text;
        assert_ne!(text, warning);
        assert_eq!(hint_color(&mut app, Msg::DescCrop), text);
    }

    /// The color of the line where `hint` starts.
    fn hint_color(app: &mut App, hint: Msg) -> ratatui::style::Color {
        use ratatui::{Terminal, backend::TestBackend};
        let hint: String = t(app.config.language, hint).chars().take(20).collect();
        let y = screen(app, 100, 24)
            .iter()
            .position(|line| line.contains(&hint))
            .unwrap();
        let mut terminal = Terminal::new(TestBackend::new(100, 24)).unwrap();
        terminal.draw(|f| super::super::render(f, app)).unwrap();
        terminal.backend().buffer()[(50, u16::try_from(y).unwrap())].fg
    }

    #[test]
    fn descriptions_fit_the_minimum_size() {
        let squash =
            |text: &str| -> String { text.chars().filter(|c| !c.is_whitespace()).collect() };
        for encoder in [Encoder::SvtAv1, Encoder::Nvenc] {
            let mut app = full_settings(encoder);
            for lang in crate::i18n::Language::ALL {
                app.config.language = lang;
                for (index, item) in visible_config_items(&app.config).iter().enumerate() {
                    app.config_selected = index;
                    let lines = screen(&mut app, 80, 24);
                    let text = squash(&lines.concat());
                    for (hint, _) in selected_config_hints(&app) {
                        let hint = squash(t(lang, hint));
                        assert!(
                            text.contains(&hint),
                            "{lang:?} {hint}\n{}",
                            lines.join("\n")
                        );
                    }
                    let label = config_item_label(lang, item);
                    let row = lines.iter().find(|line| line.starts_with(" │> "));
                    assert!(
                        row.is_some_and(|row| row.contains(&label)),
                        "{lang:?} {label}"
                    );
                    assert!(text.contains(&squash(&format!("s {}", t(lang, Msg::Save)))));
                }
            }
        }
    }

    #[test]
    fn the_list_keeps_its_height_on_every_row() {
        let bottom = |app: &mut App, width| {
            let lines = screen(app, width, 24);
            lines.iter().position(|line| line.contains('╰')).unwrap()
        };
        for encoder in [Encoder::SvtAv1, Encoder::Nvenc] {
            let mut app = full_settings(encoder);
            for lang in crate::i18n::Language::ALL {
                app.config.language = lang;
                app.saved_config.language = lang;
                for width in [80, 100, 120] {
                    app.config_selected = 0;
                    let expected = bottom(&mut app, width);
                    for index in 0..visible_config_items(&app.config).len() {
                        app.config_selected = index;
                        assert_eq!(
                            bottom(&mut app, width),
                            expected,
                            "{lang:?} {width} {index}"
                        );
                    }
                    select(&mut app, ConfigField::OutputSuffix);
                    crate::handle_key(&mut app, crossterm::event::KeyCode::Enter);
                    assert!(app.config_edit_buffer.is_some());
                    assert_eq!(bottom(&mut app, width), expected, "{lang:?} {width} typing");
                    crate::handle_key(&mut app, crossterm::event::KeyCode::Esc);
                }
            }
        }
    }

    #[test]
    fn the_proxy_description_says_how_to_undo_it() {
        for lang in crate::i18n::Language::ALL {
            let text = t(lang, Msg::DescBehindProxy);
            for part in [
                t(lang, Msg::GroupDaemon),
                t(lang, Msg::CfgGroupDisc),
                "config.toml",
            ] {
                assert!(text.contains(part), "{lang:?} {part}: {text}");
            }
        }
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
            .find(|(text, _)| text.contains(&format!(">   {}", t(lang, Msg::CfgDaemonPort))))
            .expect("the port row");
        assert!(port.1.contains(Modifier::DIM));
        let screen: String = rows.iter().map(|(text, _)| text.as_str()).collect();
        let start: String = note.chars().take(20).collect();
        assert!(screen.contains(&start), "{screen}");

        let rows = rendered_rows(&mut app, ConfigField::Language);
        let language = rows
            .iter()
            .find(|(text, _)| text.contains(&format!(">   {}", t(lang, Msg::CfgLanguage))))
            .expect("the language row");
        assert!(!language.1.contains(Modifier::DIM));
        assert_eq!(selected_config_hints(&app), [(Msg::DescLanguage, false)]);
    }

    #[test]
    fn host_rows_render_normally_for_a_local_attach() {
        let mut app = remote_attach(true);
        let lang = app.config.language;

        let rows = rendered_rows(&mut app, ConfigField::DaemonPort);
        let port = rows
            .iter()
            .find(|(text, _)| text.contains(&format!(">   {}", t(lang, Msg::CfgDaemonPort))))
            .expect("the port row");
        assert!(!port.1.contains(Modifier::DIM));
        assert_eq!(
            selected_config_hints(&app),
            [(Msg::DescPort, false), (Msg::RestartRequired, false)]
        );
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
            get_config_value(&app.config, ConfigField::CrfMode, &app.appearance),
            "Fixed"
        );
        app.config.quality.crf_mode = CrfMode::Auto;
        assert_eq!(
            get_config_value(&app.config, ConfigField::CrfMode, &app.appearance),
            "Automatic"
        );
        app.config_selected = index;
        assert_eq!(selected_config_hints(&app), [(Msg::CrfModeHint, false)]);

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
        assert_eq!(
            get_config_value(&config, field, &Appearance::default()),
            "93.25"
        );
        config.quality.vmaf_threshold = 95.0;
        assert_eq!(
            get_config_value(&config, field, &Appearance::default()),
            "95"
        );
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
        assert!(!get_config_value(&config, field, &Appearance::default()).contains("secret-value"));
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

    /// Hidden rows never take their section's heading with them, and no
    /// section is split in two.
    #[test]
    fn every_section_has_one_heading_for_every_encoder() {
        use crate::config::Encoder;
        let mut app = crate::app::tests::empty_app();
        app.config.quality_preset = QualityPreset::Custom;
        for encoder in Encoder::ALL {
            app.config.encoder = encoder;
            let mut sections: Vec<Msg> = visible_config_items(&app.config)
                .iter()
                .map(|item| config_section(item.field))
                .collect();
            sections.dedup();
            let mut expected = vec![
                Msg::GroupGeneral,
                Msg::GroupAppearance,
                Msg::GroupPerformance,
                Msg::GroupQuality,
                Msg::GroupRateFactors,
                Msg::GroupOutput,
                Msg::CfgGroupTracks,
                Msg::GroupAudio,
                Msg::GroupVideo,
                Msg::GroupDaemon,
                Msg::CfgGroupDisc,
            ];
            if matches!(encoder, Encoder::Qsv | Encoder::Amf) {
                expected.retain(|section| *section != Msg::GroupPerformance);
            }
            // H.266 has one quality value for every resolution.
            if encoder == Encoder::SvtAv2 {
                expected.retain(|section| {
                    !matches!(section, Msg::GroupPerformance | Msg::GroupQuality)
                });
            }
            if encoder.codec().is_experimental() {
                expected.retain(|section| *section != Msg::GroupRateFactors);
            }
            assert_eq!(sections, expected, "{encoder:?}");
            let headings = build_config_items(&app, 100)
                .iter()
                .filter(|item| item.height() == 2)
                .count();
            assert_eq!(headings, expected.len(), "{encoder:?}");
        }
    }

    #[test]
    fn only_the_active_encoders_rows_are_shown() {
        use crate::config::Encoder;
        let mut config = AppConfig {
            quality_preset: QualityPreset::Custom,
            ..AppConfig::default()
        };
        for (encoder, metrics, speed) in [
            (
                Encoder::SvtAv1,
                &[PresetMetric::Crf, PresetMetric::FilmGrain][..],
                Some(ConfigField::SvtPreset),
            ),
            (
                Encoder::Nvenc,
                &[PresetMetric::NvencCq],
                Some(ConfigField::NvencPreset),
            ),
            (Encoder::Qsv, &[PresetMetric::QsvQuality], None),
            (Encoder::Amf, &[PresetMetric::AmfQuality], None),
            (Encoder::Vvenc, &[], Some(ConfigField::VvcPreset)),
            (Encoder::SvtAv2, &[], None),
        ] {
            config.encoder = encoder;
            let fields: Vec<_> = visible_config_items(&config)
                .iter()
                .map(|item| item.field)
                .collect();
            let shown: Vec<_> = fields
                .iter()
                .filter_map(|field| match field {
                    ConfigField::Preset(_, metric) => Some(*metric),
                    _ => None,
                })
                .collect();
            assert_eq!(shown.len(), 8 * metrics.len(), "{encoder:?}");
            assert!(shown.iter().all(|metric| metrics.contains(metric)));
            for field in [
                ConfigField::SvtPreset,
                ConfigField::NvencPreset,
                ConfigField::VvcPreset,
            ] {
                let expected = speed == Some(field);
                assert_eq!(fields.contains(&field), expected, "{encoder:?} {field:?}");
            }
        }
    }

    #[test]
    fn vvc_hides_the_settings_it_ignores_and_says_what_the_daemon_lacks() {
        let mut app = full_settings(Encoder::Vvenc);
        let fields: Vec<_> = visible_config_items(&app.config)
            .iter()
            .map(|item| item.field)
            .collect();
        for hidden in [
            ConfigField::QualityPreset,
            ConfigField::CrfMode,
            ConfigField::DeleteSource,
            ConfigField::VideoDeleteProcessedSource,
            ConfigField::VideoDeleteHdr10PlusSource,
        ] {
            assert!(!fields.contains(&hidden), "{hidden:?}");
        }
        for shown in [ConfigField::VvcQp, ConfigField::VideoDiscRipsOnly] {
            assert!(fields.contains(&shown), "{shown:?}");
        }
        assert!(app.config.quality.delete_source_on_success);

        app.session.codec_support.vvc_mkv = ProbeStatus::Available;
        app.session.codec_support.vvc_mp4 = ProbeStatus::DecodeFailed;
        app.config.output.container = "mkv".to_string();
        assert_eq!(
            config_hints(&app, ConfigField::Encoder),
            [(Msg::DescVvenc, true)]
        );
        app.config.output.container = "mp4".to_string();
        assert_eq!(
            config_hints(&app, ConfigField::Encoder),
            [(Msg::DescVvenc, true), (Msg::ProbeDecodeFailed, true)]
        );
        assert_eq!(
            config_hints(&app, ConfigField::OutputContainer),
            [(Msg::ProbeDecodeFailed, true)]
        );
    }

    #[test]
    fn dependencies_show_what_the_daemon_found_about_h266() {
        use ratatui::{Terminal, backend::TestBackend};
        let mut app = crate::app::tests::empty_app();
        app.clear_message();
        app.config.language = crate::i18n::Language::English;
        app.current_screen = crate::app::Screen::Dependencies;
        app.deps_report = CODEC_ROWS.to_vec();
        app.session.codec_support.vvc_mkv = ProbeStatus::Available;
        app.session.codec_support.vvc_mp4 = ProbeStatus::MissingEncoder;
        let mut terminal = Terminal::new(TestBackend::new(90, 24)).unwrap();
        terminal
            .draw(|f| super::super::render(f, &mut app))
            .unwrap();
        let buffer = terminal.backend().buffer();
        let row = |text: &str| {
            (0..24)
                .map(|y| (0..90).map(|x| buffer[(x, y)].symbol()).collect::<String>())
                .find(|line| line.contains(text))
        };
        let installed = t(app.config.language, Msg::DepInstalled);
        assert!(row("AV2 (Experimental) · MP4").is_some());
        assert!(row("· MKV").unwrap().contains(installed));
        assert!(!row("· MP4").unwrap().contains(installed));
        let reason = t(app.config.language, Msg::ProbeMissingEncoder);
        assert!(row(reason).is_some());
        // Optional outputs do not add to the count of missing prerequisites.
        assert_eq!(row(t(app.config.language, Msg::DepMissing)), None);
    }

    #[test]
    fn local_settings_have_rows_but_no_daemon_paths() {
        let mut local: Vec<_> = CONFIG_ITEMS
            .iter()
            .filter(|item| {
                item.field != ConfigField::DaemonAutostart
                    && config_field_path(item.field).is_none()
            })
            .map(|item| {
                assert!(!is_host_field(item.field));
                assert_ne!(item.kind, ConfigItemKind::Text);
                assert_eq!(config_section(item.field), Msg::GroupAppearance);
                match item.field {
                    ConfigField::Theme => "theme",
                    ConfigField::Icons => "icons",
                    ConfigField::Borders => "borders",
                    ConfigField::Motion => "motion",
                    other => panic!("unclassified setting {other:?}"),
                }
            })
            .collect();
        local.sort_unstable();
        let serialized =
            toml::Table::try_from(crate::config::appearance::Appearance::default()).unwrap();
        assert_eq!(
            local,
            serialized.keys().map(String::as_str).collect::<Vec<_>>()
        );
    }

    #[test]
    fn theme_preview_keeps_the_value_and_keys_visible_at_minimum_size() {
        use crate::ui::theme::Theme;
        use ratatui::{Terminal, backend::TestBackend};
        let mut app = crate::app::tests::empty_app();
        app.clear_message();
        app.config_selected = visible_config_items(&app.config)
            .iter()
            .position(|item| item.field == ConfigField::Theme)
            .unwrap();
        app.preview_appearance(|draft| draft.theme = Theme::CatppuccinLatte);
        assert_eq!(selected_config_hints(&app), [(Msg::ThemeHint, false)]);
        for lang in crate::i18n::Language::ALL {
            app.config.language = lang;
            for (width, height) in [(80, 24), (100, 30)] {
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                terminal
                    .draw(|f| render_config_screen(f, &mut app))
                    .unwrap();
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
