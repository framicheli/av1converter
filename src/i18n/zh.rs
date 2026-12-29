use super::Msg;

#[allow(clippy::too_many_lines)]
pub(super) fn t(msg: Msg) -> &'static str {
    match msg {
        Msg::Navigate => "导航",
        Msg::MoveUp => "上移",
        Msg::Select => "选择",
        Msg::Proceed | Msg::Continue => "继续",
        Msg::Back => "返回",
        Msg::Toggle => "切换",
        Msg::Quit => "退出",
        Msg::Cancel => "取消",
        Msg::Confirm => "确认",
        Msg::NewConversion => "新建转换",
        Msg::Adjust => "调整",
        Msg::EditText => "编辑文本",
        Msg::Save => "保存",
        Msg::SwitchPanel => "切换面板",
        Msg::SwitchMode => "切换模式",
        Msg::AllAudio => "全部音频",
        Msg::AllSubs => "全部字幕",
        Msg::CopyTracks => "复制",
        Msg::ToOpus => "转为 Opus",
        Msg::AllOpus => "全部转为 Opus",
        Msg::AddToQueue => "添加到队列",
        Msg::AlreadyOpus => "已是 Opus",
        Msg::SubtitleNotIncluded => "不包含：容器不支持",
        Msg::OpusUnavailable => "缺少 libopus",
        Msg::AudioMode | Msg::AudioTracks => "音频轨道",
        Msg::OpusBitratePerChannel => "每声道 Opus kbps",
        Msg::SkipAlreadyOpus => "跳过已是 Opus 的轨道",
        Msg::OpenFolderAction | Msg::HomeOpenFolder => "打开文件夹",
        Msg::SelectThisFolder => "选择此文件夹",
        Msg::SelectCurrentFolder => "选择当前文件夹",
        Msg::SwitchFile => "切换文件",
        Msg::Cancelling => "正在取消…",
        Msg::MenuTitle => "菜单",
        Msg::AppTitle => "AV1 视频转换器",
        Msg::Connected => "已连接",
        Msg::Disconnected => "连接中断",
        Msg::QueueEmpty => "队列为空",
        Msg::SelectedFile => "选中的文件",
        Msg::Session => "本次任务",
        Msg::DiscActivity => "正在处理光盘",
        Msg::VerificationFailed => "验证失败",
        Msg::HomeOpenFile => "打开视频文件",
        Msg::HomeOpenFolderRecursive => "打开文件夹（递归）",
        Msg::HomeRipDisc => "翻录 DVD / 蓝光",
        Msg::DiscSelectDrive => "选择光驱",
        Msg::DiscSelectTitles => "选择标题",
        Msg::DiscNothingSelected => "开始翻录前请用空格键标记标题。",
        Msg::DiscOpenFolder => "打开光盘文件夹…",
        Msg::DiscSelectFolder => "选择光盘文件夹",
        Msg::DiscScanThisFolder => "扫描此光盘",
        Msg::DiscScanThisImage => "扫描光盘映像",
        Msg::DiscScanning => "正在扫描光盘…",
        Msg::DiscDiscovering => "正在查找光驱…",
        Msg::DiscNoTitles => "此光盘上未找到标题",
        Msg::DiscRipAction => "翻录",
        Msg::DiscChapterCount => "{n} 个章节",
        Msg::StatusRipping => "翻录中",
        Msg::DiscNotInstalled => {
            "未找到 MakeMKV。请从 makemkv.com 安装，或在 config.toml 的 [disc] 中设置 makemkvcon_path。"
        }
        Msg::DiscNoDrive => "未找到光驱",
        Msg::DiscDriveEmpty => "光驱是空的。请放入光盘后重试。",
        Msg::DiscPermissionDenied => {
            "无法打开光驱：权限被拒绝。在 Linux 上，请将您的用户加入 cdrom 组。"
        }
        Msg::DiscKeyExpired => {
            "MakeMKV 的蓝光密钥已过期。请在 MakeMKV 中更新，这不是本工具的问题。DVD 不受影响。"
        }
        Msg::DiscUnreadable => "无法读取光盘。它可能已损坏、不受支持或已被弹出。",
        Msg::DiscInsufficientSpace => "暂存目录中没有足够空间存放此标题",
        Msg::DiscChanged => "光驱中的光盘不是之前扫描的那张。请重新扫描。",
        Msg::DiscNoDestination => "翻录前请在设置中指定输出目录：编码结果不能写入暂存目录。",
        Msg::DiscNotADiscFolder => {
            "这不是已复制的光盘：请选择包含 VIDEO_TS 或 BDMV 的文件夹，或一个 ISO 映像。"
        }
        Msg::DiscFailedPrefix => "MakeMKV 报告",
        Msg::Configuration => "配置",
        Msg::EncoderLabel => "编码器",
        Msg::VmafDisabled => "VMAF 质量验证已禁用",
        Msg::VmafEnabledOpen => "VMAF 质量验证已启用（阈值：",
        Msg::DepsNotAvailable => "所需依赖项不可用",
        Msg::CurrentDirectory => "当前目录",
        Msg::SelectVideoFile => "选择视频文件",
        Msg::SelectFolder => "选择文件夹",
        Msg::SelectedCount => "已选择 {n} 个",
        Msg::NoVideoFiles => "此文件夹中未找到视频文件",
        Msg::ScanningFiles => "正在扫描文件…",
        Msg::ConfirmSelection => "确认选择",
        Msg::Files | Msg::FileLabel => "文件",
        Msg::FilesSelectedCount => "已选择 {n} 个文件",
        Msg::ResolutionLabel => "分辨率",
        Msg::TypeLabel => "类型",
        Msg::ModeLabel => "模式",
        Msg::OutputFileLabel => "输出文件",
        Msg::RemuxOnly => "仅重封装（复制视频）",
        Msg::EncodeVideo => "编码视频（AV1）",
        Msg::VideoInfo => "视频信息",
        Msg::ScrollDetails => "滚动详情",
        Msg::DiscOperationRunning => "已有光盘操作正在进行",
        Msg::DetectingEncoder => "正在检测 AV1 编码器…",
        Msg::SubtitleTracks => "字幕轨道",
        Msg::SpaceToToggle => "空格切换",
        Msg::ForcedTag => "强制",
        Msg::Unknown => "未知",
        Msg::DvDialogTitle => "杜比视界源",
        Msg::DvDialogPrompt => "此文件包含杜比视界。要如何转换？",
        Msg::DvOptionKeep => "AV1 保留杜比视界（Profile 10）",
        Msg::DvOptionKeepDesc => "在 AV1 流中保留动态元数据",
        Msg::DvOptionHdr10 => "AV1 转为真正的 HDR10",
        Msg::DvOptionHdr10Desc => "移除 DV 层，保留 HDR10 静态元数据",
        Msg::DvP5Warning => {
            "Profile 5 没有 HDR10 基础层：保留 DV 需要支持 DV 的播放器；转 HDR10 将使用 GPU 色调映射（Vulkan）。"
        }
        Msg::DvRecommended => "推荐",
        Msg::DvRequiresSvt => "杜比视界直通需要 SVT-AV1 编码器",
        Msg::DvModeHelp => "DV 模式",
        Msg::DvKeptTag => "保留",
        Msg::DvConvertedTag => "转为 HDR10",
        Msg::UseRecommended => "使用推荐设置",
        Msg::AnalyzingFilesTitle => "正在分析文件...",
        Msg::Encoding => "编码中",
        Msg::ConversionQueue => "转换队列",
        Msg::Waiting => "等待中...",
        Msg::Complete => "完成！",
        Msg::StatusAnalyzing => "分析中...",
        Msg::StatusConfiguring => "等待选择轨道",
        Msg::StatusReady => "就绪",
        Msg::StatusVerifying => "正在验证质量...",
        Msg::StatusSearching => "正在寻找 CRF...",
        Msg::StatusDone => "完成",
        Msg::Elapsed => "已用时",
        Msg::Eta => "预计剩余",
        Msg::Cancelled => "已取消",
        Msg::Error | Msg::Errors => "错误",
        Msg::ConversionComplete => "转换完成！",
        Msg::Success => "成功",
        Msg::QualityWarning => "质量警告",
        Msg::SourceLabel => "源文件",
        Msg::OutputLabel | Msg::GroupOutput => "输出",
        Msg::ReductionLabel => "减少",
        Msg::SizeIncrease => "大小增加",
        Msg::SourceFileDeleted => "已删除源文件",
        Msg::SourceKept => "已保留源文件",
        Msg::KeepDvConverted => "Dolby Vision 已转换为 HDR10",
        Msg::KeepAudioTranscoded => "音频已转码，VMAF 无法验证",
        Msg::KeepSubtitleChanged => "所选字幕轨道被转换或丢弃",
        Msg::KeepDvProfile7 => "Dolby Vision profile 7 增强层未保留",
        Msg::KeepChromaOrBitDepth => "4:2:0 10 位编码可能降低色度或位深",
        Msg::KeepStreamsUnchecked => "无法检查源文件的流",
        Msg::KeepExtraStreams => "源文件含有输出未包含的视频或数据流",
        Msg::KeepAttachments => "封面或附件未写入输出",
        Msg::KeepCancelled => "已请求取消",
        Msg::KeepOutputChanged => "编码输出在删除前发生变化",
        Msg::KeepFlushFailed => "编码输出无法写入磁盘",
        Msg::KeepSymlink => "源文件是符号链接",
        Msg::KeepSourceChanged => "任务运行期间源文件发生变化",
        Msg::KeepDeleteFailed => "删除源文件失败",
        Msg::KeepLedgerUnwritable => "无法写入删除记录",
        Msg::KeepPictureProcessed => "输出已裁剪或去隔行",
        Msg::KeepHdr10PlusDropped => "其 HDR10+ 动态元数据未带入输出",
        Msg::TimeLabel => "用时",
        Msg::ResultTitle | Msg::Results => "结果",
        Msg::Summary => "摘要",
        Msg::Converted => "已转换",
        Msg::Skipped => "已跳过",
        Msg::TotalSpaceSaved => "总共节省空间",
        Msg::TotalSpaceIncreased => "总大小增加",
        Msg::TotalTime => "总用时",
        Msg::ThresholdLabel => "阈值",
        Msg::SourceDeletedTag => "源文件已删除",
        Msg::SourceKeptTag => "源文件已保留",
        Msg::QualExcellent => "优秀",
        Msg::QualVeryGood => "很好",
        Msg::QualGood => "良好",
        Msg::QualFair => "一般",
        Msg::QualPoor => "较差",
        Msg::QualBad => "差",
        Msg::CancelEncodingTitle => "取消编码",
        Msg::CancelEncodingPrompt => "取消当前编码？等待编码的任务也会被取消。",
        Msg::CancelDiscTitle => "取消光盘操作",
        Msg::CancelDiscPrompt => "取消当前的光盘扫描或翻录吗？",
        Msg::ExitAppTitle => "退出应用程序",
        Msg::ExitAppPrompt => "未确认的文件或轨道选择将丢失。仍要退出吗？",
        Msg::ExitAppUnsavedPrompt => "未保存的设置将丢失。仍要退出吗？",
        Msg::DiscardConfigTitle => "放弃更改",
        Msg::DiscardConfigPrompt => "有未保存的更改。是否放弃并返回主页？",
        Msg::CancelAnalysisTitle => "取消分析",
        Msg::CancelAnalysisPrompt => "取消其余文件的分析吗？",
        Msg::FinishResetPrompt => "清空队列并返回主屏幕？",
        Msg::Yes => "是",
        Msg::No => "否",
        Msg::Settings => "设置",
        Msg::SavedExclaim => "已保存！",
        Msg::UnsavedChanges => "未保存的更改",
        Msg::InvalidAddress => "请输入有效的 IP 地址",
        Msg::InvalidPort => "请输入 1 到 65535 之间的端口",
        Msg::InvalidContainer => "容器必须是 mkv、mp4 或 webm",
        Msg::InvalidAuthToken => "访问令牌只能使用可打印的 ASCII 字符，且不能包含空格",
        Msg::OutputDirectoryMissing => {
            "已保存，但输出目录不存在：在创建或更改该目录之前，写入该目录的编码和光盘翻录将会失败"
        }
        Msg::OutputDirectoryInvalid => "输出目录必须是已存在的目录",
        Msg::BrowseRootRequired => {
            "绑定到非回环地址时必须设置守护进程浏览根目录（daemon.browse_root）"
        }
        Msg::QueueUnreadable => "无法读取已保存的队列；其内容已保留在 {path}",
        Msg::BrowseRootInvalid => "守护进程浏览根目录必须是已存在的目录",
        Msg::StagingDirectoryInvalid => "光盘暂存目录必须是已存在的目录",
        Msg::MakemkvconInvalid => "MakeMKV 路径必须是名为 makemkvcon 或 makemkvcon64 的已存在文件",
        Msg::TokenTooShort => "访问令牌必须至少包含 32 个字符",
        Msg::OutputDirectoryOutsideBrowseRoot => "输出目录必须是守护进程浏览根目录内的现有目录",
        Msg::SettingsRestoreFailed => {
            "设置已被拒绝，但 config.toml 中仍保存着它们：无法写回之前的设置"
        }
        Msg::BrowseRootExcludesJobs => "新的浏览根目录不包含一个或多个排队中的任务",
        Msg::QueuedRipsNeedOutputDirectory => "队列中的光盘翻录需要输出目录",
        Msg::QueuedRipsPinStagingDirectory => "队列中的光盘翻录保存在当前暂存目录中",
        Msg::ThresholdTooLowToDelete => {
            "VMAF 阈值为 0 无法证明任何内容：请提高阈值或关闭删除源文件"
        }
        Msg::CfgGroupTracks | Msg::TracksTitle => "轨道",
        Msg::CfgGroupDisc => "光盘",
        Msg::CfgVmafThreshold => "VMAF 阈值",
        Msg::CfgVmafEnabled => "启用 VMAF",
        Msg::CfgDeleteSource => "VMAF 达标后删除源文件",
        Msg::CfgCrfMode => "CRF 选择",
        Msg::CrfModeFixed => "固定",
        Msg::CrfModeAuto | Msg::ValueAutomatic => "自动",
        Msg::CrfModeHint => {
            "自动模式会用多个 CRF 值编码短片段，并选择达到 VMAF 阈值的最高值。完整编码仍未达标时，会以更低的 CRF 重新编码一次。"
        }
        Msg::CfgSvtPreset => "SVT-AV1 预设",
        Msg::CfgNvencPreset => "NVENC 预设",
        Msg::CfgQualityPreset => "质量预设",
        Msg::QpLow => "低",
        Msg::QpMedium => "中",
        Msg::QpHigh => "高",
        Msg::QpCustom => "自定义",
        Msg::CfgRfSd => "SD",
        Msg::CfgRfHd => "HD (720p)",
        Msg::CfgRfFullHd => "1080p SDR",
        Msg::CfgRfFullHdHdr => "1080p HDR",
        Msg::CfgRfFullHdDv => "1080p DV",
        Msg::CfgRfUhd => "4K SDR",
        Msg::CfgRfUhdHdr => "4K HDR",
        Msg::CfgRfUhdDv => "4K DV",
        Msg::CfgFilmGrain => "胶片颗粒",
        Msg::CfgQsvQuality => "QSV 质量",
        Msg::CfgAmfQuality => "AMF 质量",
        Msg::EncoderSvtAv1 => "SVT-AV1（软件）",
        Msg::VmafMinScore => "（最低 {score}）",
        Msg::CfgOutputSuffix => "输出后缀",
        Msg::CfgOutputContainer => "输出容器",
        Msg::CfgSameDirectory => "输出到同一目录",
        Msg::CfgAudioLanguages => "首选音频语言",
        Msg::CfgSubtitleLanguages => "首选字幕语言",
        Msg::CfgLanguage => "语言",
        Msg::GroupAppearance => "外观",
        Msg::CfgTheme => "主题",
        Msg::ThemePreview => "主题预览",
        Msg::ThemeHint => "按 ←/→ 预览主题。主题仅保存到你的账户，不影响守护进程。",
        Msg::CfgIcons => "图标",
        Msg::CfgBorders => "边框",
        Msg::CfgMotion => "活动动画",
        Msg::BordersRounded => "圆角",
        Msg::BordersPlain => "直角",
        Msg::IconsHint => "Nerd Font 需要终端安装补丁字体。ASCII 还会简化边框和标点。",
        Msg::MotionHint => "为没有百分比的工作（如分析和验证）显示动画。",
        Msg::AppearanceLoadFailed => "无法加载 appearance.toml，已使用默认外观。",
        Msg::AppearanceSaveFailed => "无法保存 appearance.toml，未向守护进程发送设置：{error}",
        Msg::AppearanceOnlySaved => "外观已保存到本地，守护进程设置尚未确认：{error}",
        Msg::SettingsSavePending => "正在等待上次保存的结果。请在守护进程响应后重试。",
        Msg::CfgDaemonAutostart | Msg::DaemonAutostartOn => "登录时启动",
        Msg::CfgDaemonAutostartHint => {
            "登录时启动守护进程，无需打开终端界面即可恢复队列中的任务。立即生效，无需保存。"
        }
        Msg::CfgDaemonBindAddress => "守护进程监听地址",
        Msg::CfgDaemonPort => "守护进程端口",
        Msg::CfgDaemonBrowseRoot => "守护进程浏览根目录",
        Msg::CfgMakemkvconPath => "MakeMKV 可执行文件",
        Msg::CfgStagingDirectory => "光盘暂存目录",
        Msg::CfgCrop => "裁剪黑边",
        Msg::CfgDeinterlace => "去隔行",
        Msg::CfgInverseTelecine => "反胶转视",
        Msg::CfgDiscRipsOnly => "仅对光盘提取裁剪/去隔行",
        Msg::CfgDeleteProcessedSource => "删除已裁剪/去隔行的源文件",
        Msg::DeleteProcessedSourceWarning => {
            "VMAF 与以相同方式裁剪或去隔行的源进行比较：无法证明裁剪或去隔行本身是正确的。"
        }
        Msg::CfgDeleteHdr10PlusSource => "删除 HDR10+ 源文件",
        Msg::DeleteHdr10PlusSourceWarning => {
            "AV1 输出不包含 HDR10+ 动态元数据。删除源文件会使其永久丢失。"
        }
        Msg::Hdr10PlusDroppedHint => "HDR10+ 动态元数据不会带入输出文件。",
        Msg::InverseTelecineHint => {
            "胶转视影片（NTSC DVD）恢复为原始帧，而不是去隔行。需要开启去隔行。"
        }
        Msg::CfgDaemonAuthToken => "守护进程访问令牌",
        Msg::CfgDaemonAllowInsecureLan => "允许不安全的局域网绑定（明文 HTTP）",
        Msg::CfgDaemonBehindProxy => "位于反向代理之后",
        Msg::DaemonLegacyConsent => {
            "守护进程之前已禁用。启动后可能会恢复已保存的转换任务。请运行一次 `av1converter --start` 以继续。"
        }
        Msg::DaemonManualLan => {
            "自动启动需要回环地址。要在网络上监听，请运行 `av1converter --start`。"
        }
        Msg::DaemonListening => "守护进程监听于",
        Msg::DaemonPublicHttp => {
            "警告：此网络守护进程使用未加密的 HTTP。请在前端配置 HTTPS，或仅在可信网络中使用。"
        }
        Msg::DaemonPublicHttpRefused => {
            "拒绝在非回环地址上使用明文 HTTP。请设置 daemon.allow_insecure_lan = true，或绑定到 127.0.0.1 并使用 HTTPS 反向代理。"
        }
        Msg::DaemonTokenGenerated => {
            "未设置安全的访问令牌，已生成一个并保存到配置中。守护进程会从配置中读取它。"
        }
        Msg::EncoderUnavailable => "警告：所选编码器不在此 FFmpeg 构建中；所有转换都将失败。",
        Msg::ConfigUnreadableRefused => "无法读取 config.toml；请修复或删除该文件后重试",
        Msg::DaemonShuttingDown => "正在关闭，停止当前编码...",
        Msg::DaemonStarted => "守护进程已在后台启动",
        Msg::DaemonStartFailed => "守护进程启动失败；请查看日志：",
        Msg::DaemonAlreadyRunning => "守护进程已在运行",
        Msg::DaemonRefusedTuiEncoding => {
            "TUI（pid {pid}）正在编码。请先完成或退出它，再启动守护进程。"
        }
        Msg::DaemonRunning => "守护进程正在运行",
        Msg::DaemonNotRunning => "守护进程未运行",
        Msg::DaemonStopped => "守护进程已停止",
        Msg::DaemonStopFailed => "无法停止守护进程：",
        Msg::DaemonStopHint => "使用 av1converter --stop 停止",
        Msg::DaemonServiceInstalled => "守护进程将在登录时启动",
        Msg::DaemonServiceStillStarting => {
            "守护进程仍在启动；稍后运行 av1converter --status 查看状态。"
        }
        Msg::DaemonServiceUninstalled => "守护进程不再于登录时启动",
        Msg::DaemonServiceFailed => "无法更新登录自启动：",
        Msg::DaemonServiceUnsupported => "登录时启动仅支持 Linux（systemd）和 macOS",
        Msg::DaemonServiceLingerHint => "在无图形会话的机器上请运行：loginctl enable-linger $USER",
        Msg::DaemonAutostartOff => "登录时不启动",
        Msg::ClearFinished => "清除已完成",
        Msg::SelectFolderRecursive => "选择文件夹（递归）",
        Msg::TracksLocked => "此任务正在编码 — 无法更改轨道。",
        Msg::ApplyRemaining => "应用于剩余文件",
        Msg::TracksApplied => "已应用于 {n} 个文件",
        Msg::SelectAll => "全选",
        Msg::ClearAll => "全部取消",
        Msg::RemovedFinished => "已移除 {n} 个已完成任务",
        Msg::NothingAdded => "未添加任何文件",
        Msg::RemoveFromQueue => "从队列中移除",
        Msg::GroupGeneral => "常规",
        Msg::GroupQuality => "质量",
        Msg::GroupPerformance => "性能",
        Msg::GroupAudio => "音频",
        Msg::GroupDaemon => "守护进程",
        Msg::GroupVideo => "画面",
        Msg::PictureCropped => "已裁剪为 {width}×{height}",
        Msg::PictureDeinterlaced => "已去隔行",
        Msg::PictureInverseTelecined => "已反胶转视",
        Msg::GroupRateFactors => "码率因子",
        Msg::CfgOutputDirectory => "输出目录",
        Msg::CfgSelectAllFallback => "回退时选择所有轨道",
        Msg::CfgAudioModeOpus => "转换为 Opus",
        Msg::RestartRequired => "需要重启守护进程。",
        Msg::DeleteSourceWarning => {
            "永久操作：视频质量检查通过后将删除源文件。音频、字幕和元数据不会进行质量检查。"
        }
        Msg::BackToQueue => "返回队列",
        Msg::ConfirmTracks => "确认轨道",
        Msg::ErrOutsideBrowseRoot => "该路径不在配置的浏览根目录内。",
        Msg::ErrPathMissing => "该路径不存在。",
        Msg::ErrNotVideoFile => "该文件不是视频文件。",
        Msg::ErrNotDirectory => "该路径不是文件夹。",
        Msg::ErrReadDirectory => "无法读取该文件夹：{error}",
        Msg::ErrJobEncoding => "该文件正在编码中。",
        Msg::ErrJobNotEditable => "该文件正在编码或已完成。",
        Msg::ErrTargetChanged => "设置中的输出编解码器已更改。编码前请重新检查此文件。",
        Msg::ErrExperimentalSource => {
            "H.266 不支持光盘标题、仅转封装或此类杜比视界。请在设置中为此文件选择 AV1 编码器。"
        }
        Msg::ErrExperimentalDisc => {
            "光盘标题只能编码为 AV1。请先完成或移除它们，再选择实验性编解码器；如需提取光盘，请选择 AV1 编码器。"
        }
        Msg::ErrCodecChecking => {
            "仍在检查 FFmpeg 能否写入 {container} 格式的 {codec}。请稍后重试。"
        }
        Msg::ErrCodecUnavailable => {
            "守护进程的 FFmpeg 无法写入可用的 {container} 格式 {codec} 文件。请安装支持的版本并重启守护进程，或选择其他格式。"
        }
        Msg::EncoderSvtAv2 => "AV2（实验性）",
        Msg::DescSvtAv2 => {
            "MP4 · CRF 120 · 仅限 SDR。播放支持有限。保留源文件。需要兼容的补丁版 FFmpeg。"
        }
        Msg::Av2Notice => "AV2（实验性） · MP4 · 仅限 SDR。播放支持有限。保留源文件。",
        Msg::ErrAv2Source => "AV2 需要 SDR 文件，不支持重新封装或光盘提取。",
        Msg::ErrAv2Movie => "AV2 MP4 验证失败。已保留源文件。",
        Msg::EncoderVvenc => "H.266 / VVC（实验性）",
        Msg::CfgVvcPreset => "VVC 预设",
        Msg::CfgVvcQp => "VVC QP",
        Msg::DescVvenc => "比 AV1 慢得多，且只是有时更小。绝不删除源文件。",
        Msg::DescVvcPreset => "0 最快；4 最慢且压缩率最高。默认值：2。",
        Msg::DescVvcQp => "0 到 63 的固定质量。值越低，质量越高，文件越大。默认值：24。",
        Msg::ProbeChecking => "守护进程正在检查其 FFmpeg 能写入哪些格式。",
        Msg::ProbeMissingEncoder => "守护进程的 FFmpeg 不包含此编码器。",
        Msg::ProbeDecodeFailed => "守护进程的 FFmpeg 无法解码此格式，因此无法检查输出。",
        Msg::ProbeFailed => "守护进程上使用此容器的测试编码失败。",
        Msg::VvcNotice => "实验性 H.266 / VVC 编码：速度慢，支持的播放器很少。源文件始终保留。",
        Msg::VvcDolbyVisionDropped => "H.266 无法保留杜比视界。输出将使用此文件中的标准画面。",
        Msg::VvcDolbyVisionToneMapped => {
            "H.266 无法保留杜比视界。此 Profile 5 文件将在 GPU 上转换为 HDR10，且不进行 VMAF 检查。"
        }
        Msg::ErrJobRipping => "该文件正在从光盘提取。",
        Msg::ErrScanRunning => "已有另一个递归文件夹扫描在运行。",
        Msg::ErrScanDiscFirst => "请先扫描光盘再进行提取。",
        Msg::ErrAutostartLocalOnly => "自动启动只能在运行守护进程的计算机上更改。",
        Msg::ErrIo => "在“{path}”上执行“{operation}”时发生 I/O 错误：{message}",
        Msg::ErrAnalysisFailed => "视频分析失败：{message}",
        Msg::ErrConfigFailed => "配置错误：{message}",
        Msg::ErrVmafFailed => "VMAF 计算失败：{message}",
        Msg::ErrParseFailed => "{context} 解析错误：{message}",
        Msg::ErrCommandFailed => "命令执行失败：{message}",
        Msg::ErrAnalysisPanicked => "分析在 {path} 上崩溃",
        Msg::ErrNoVideoStream => "该文件没有视频流",
        Msg::ErrMissingDecoder => {
            "此 FFmpeg 无法解码 {codec}。请安装完整版 FFmpeg，然后重新添加该文件"
        }
        Msg::ErrSourceChangedSinceAnalysis => "源文件在分析后已更改；请移除后重新添加",
        Msg::ErrSourceChangedWhilePreparing => "任务准备期间源文件已更改；请移除后重新添加",
        Msg::ErrSourceHoldFailed => "无法保持源文件处于打开状态：{error}",
        Msg::ErrOutputIsInput => "输出路径与输入文件相同；请检查输出后缀和封装格式",
        Msg::ErrOutputExists => "输出文件已存在，不会被覆盖",
        Msg::ErrOutputAppeared => "输出文件在编码期间出现，不会被覆盖",
        Msg::ErrEncodeShort => "FFmpeg 比源的 {duration} 秒提前 {missing} 秒结束，却报告成功",
        Msg::ErrFfmpegFailed => "FFmpeg 失败（{status}）",
        Msg::ErrPathNotUtf8 => "文件路径不是有效的 UTF-8：{path}",
        Msg::ErrEncodePanicked => "编码在 {path} 上崩溃",
        Msg::Browse => "浏览…",
        Msg::RemoveRipPrompt => "移除此任务？从光盘翻录的文件将被删除。",
        Msg::ClearFinishedRipPrompt => "清除已完成的任务？其中从光盘翻录的文件将被删除。",
        Msg::TerminalTooSmall => "终端太小。请调整到至少 {w} × {h}。按 q 退出。",
        Msg::DaemonVersionMismatch => {
            "正在运行的守护进程版本为 {daemon}，此 TUI 版本为 {tui}。请运行 `av1converter --restart`。"
        }
        Msg::DaemonUnreachable => "守护进程正在运行，但在 {addr} 上没有响应。",
        Msg::DaemonUnreachableRetrying => "无法连接守护进程，正在重试…",
        Msg::DaemonTokenRejected => {
            "守护进程拒绝了此 TUI 的访问令牌。请检查 config.toml 中的 `daemon.auth_token`。"
        }
        Msg::JobRemovedByDaemon => "此任务已不在守护进程的队列中。",
        Msg::TracksNotConfirmed => "轨道更改尚未应用。请重新打开该文件并按 Enter 应用。",
        Msg::NoAudioSelected => "未选择音频：输出文件将没有声音。",
        Msg::DaemonRestartedEditDiscarded => "守护进程已重启；音轨选择已被丢弃。",
        Msg::DaemonRequestFailed => "守护进程没有响应：{error}",
        Msg::HostSettingsReadOnly => "主机设置为只读：守护进程将此 TUI 视为远程客户端。",
        Msg::DepsTitle => "依赖项",
        Msg::DepFfmpeg => "FFmpeg 和 FFprobe（8.0+）",
        Msg::DepHevc => "HEVC (H.265) 解码器",
        Msg::DepH264 => "H.264 解码器",
        Msg::DepVc1 => "VC-1 解码器",
        Msg::DepSvtAv1 => "SVT-AV1 编码器",
        Msg::DepVmaf => "VMAF 验证",
        Msg::DepOpus => "Opus 音频转码",
        Msg::DepLibplacebo => "libplacebo（DV 配置文件 5 色调映射）",
        Msg::DepMakemkv => "MakeMKV（光盘抓取）",
        Msg::DepInstalled => "已安装",
        Msg::DepMissing => "缺失",
        Msg::DepCopyCommand => "复制命令",
        Msg::DepCopied => "命令已复制到剪贴板",
        Msg::DepNoCommand => "此平台没有一键安装命令 — 请参阅文档",
        Msg::Retry => "重试",
        Msg::RetryAll => "全部重试",
        Msg::RetryRefused => "{n} 个文件无法重试",
        Msg::ErrJobNotEncoding => "该文件当前未在编码。",
        Msg::SkipFile => "跳过当前文件",
        Msg::SkipFilePrompt => "停止编码 {file}？其他文件将继续。",
        Msg::CopyPath => "复制输出路径",
        Msg::PathCopied => "已复制输出路径",
        Msg::FinishedWithErrors => "已完成，但有错误",
        Msg::ApplyRemainingPrompt => {
            "将这些选择用于此文件和另外 {n} 个文件并加入编码队列？轨道按位置匹配。"
        }
        Msg::ApplyRemainingDiffers => "轨道不同的文件：{m} 个。请先检查。",
        Msg::ValueNone => "无",
        Msg::DescRateFactorAuto => "自动 CRF 从此值开始搜索达到 VMAF 阈值的最高值。",
        Msg::ValueNotSet => "未设置",
        Msg::ValueUnrestricted => "不限制",
        Msg::ValueSystemTemp => "系统临时文件夹",
        Msg::ValueAllTracks => "所有轨道",
        Msg::DescLanguage => "界面和守护进程消息的语言。",
        Msg::DescEncoder => {
            "SVT-AV1 在 CPU 上运行。其他编码器需要受支持的 NVIDIA、Intel 或 AMD GPU。"
        }
        Msg::DescBorders => "面板和对话框的边角样式。",
        Msg::DescSvtPreset => "0 最慢，压缩效果最好；13 最快。默认值：4。",
        Msg::DescNvencPreset => "p1 最快；p7 最慢，质量最好。默认值：p4。",
        Msg::DescQualityPreset => "质量越高，文件越大。选择自定义可自行设置每种分辨率。",
        Msg::DescVmafEnabled => "编码后将每个输出与源文件比较。自动 CRF 和删除源文件需要此项。",
        Msg::DescVmafThreshold => {
            "最低分数（0 到 100），平均值和最差的采样帧都必须达到。默认值：90。"
        }
        Msg::DescRateFactor => "数值越低，质量越好，文件越大。",
        Msg::DescFilmGrain => "重建胶片颗粒的强度，从 0（关闭）到 50。",
        Msg::DescOutputSuffix => "添加到输出文件名的末尾。",
        Msg::DescOutputContainer => "新输出文件的格式。",
        Msg::DescSameDirectory => "将每个输出保存在源文件旁。关闭时使用输出目录。",
        Msg::DescOutputDirectory => "输出不保存在源文件旁时使用的现有文件夹。光盘提取始终使用它。",
        Msg::DescTrackLanguages => "以逗号分隔的语言代码，例如 eng, ita。匹配的轨道会被选中。",
        Msg::DescSelectAllFallback => {
            "没有匹配的轨道时全部选中。关闭时保留第一条音频轨道，不保留字幕。"
        }
        Msg::DescAudioMode => "新文件的初始设置。可以为每条轨道单独更改。",
        Msg::DescOpusBitrate => "立体声使用此值的两倍，5.1 使用六倍。默认值：64。",
        Msg::DescSkipOpus => "复制 Opus 轨道，而不是重新编码。",
        Msg::DescCrop => "检测并移除黑边。",
        Msg::DescDeinterlace => "检测 DVD 上常见的隔行视频，并转换为完整帧。",
        Msg::DescDiscRipsOnly => "您自行添加的文件不会被裁剪或去隔行。",
        Msg::DescBindAddress => "守护进程监听的地址。127.0.0.1 仅允许本机访问。",
        Msg::DescPort => "守护进程监听的端口。默认值：8399。",
        Msg::DescBrowseRoot => "只能浏览或转换此文件夹中的文件。网络访问时必填。",
        Msg::DescAccessToken => "客户端连接守护进程时使用的密码。自动创建。留空则保留当前密码。",
        Msg::InsecureLanWarning => {
            "启用并绑定网络地址后，其他设备可以访问守护进程，且访问令牌以明文传输。"
        }
        Msg::DescBehindProxy => {
            "当本机上的反向代理转发到守护进程时启用。此后所有客户端都视为远程，因此这里的守护进程和光盘设置也会变为只读。要关闭它，请停止守护进程并编辑 config.toml。"
        }
        Msg::DescMakemkvconPath => "makemkvcon 的位置。留空则自动查找。",
        Msg::DescStagingDirectory => "提取的标题在此等待编码。",
        Msg::EditValue => "输入数值",
        Msg::InvalidNumber => "请输入 {min} 到 {max} 之间的数字",
        Msg::InvalidWholeNumber => "请输入 {min} 到 {max} 之间的整数",
        Msg::NextSection => "下一部分",
        Msg::PreviousSection => "上一部分",
        Msg::ShowHidden => "显示隐藏项",
        Msg::HideHidden => "隐藏隐藏项",
        Msg::Search => "搜索",
        Msg::RemoveFromList => "从列表中移除",
        Msg::WorkContinues => {
            "任务将在后台继续。运行 av1converter 查看，或运行 av1converter --stop 停止。"
        }
        Msg::FinishingRequests => "正在等待守护进程接受最后的更改。按 Ctrl+C 停止等待。",
        Msg::ExitAppAllPrompt => "未保存的设置以及未确认的文件或轨道选择将丢失。仍要退出吗？",
        Msg::Help => "帮助",
        Msg::HelpShiftNote => "大写字母需按住 Shift。",
        Msg::FirstLast => "第一项 / 最后一项",
        Msg::TenRows => "移动 10 行",
    }
}
