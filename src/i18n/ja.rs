use super::Msg;

#[allow(clippy::too_many_lines)]
pub(super) fn t(msg: Msg) -> &'static str {
    match msg {
        Msg::Navigate => "移動",
        Msg::MoveUp => "上へ",
        Msg::Select => "選択",
        Msg::Proceed => "次へ",
        Msg::Back => "戻る",
        Msg::Toggle => "切替",
        Msg::Quit => "終了",
        Msg::Continue => "続行",
        Msg::Cancel => "キャンセル",
        Msg::Confirm => "確定",
        Msg::NewConversion => "新規変換",
        Msg::Adjust => "調整",
        Msg::EditText => "テキスト編集",
        Msg::Save => "保存",
        Msg::SwitchPanel => "パネル切替",
        Msg::SwitchMode => "モード切替",
        Msg::AllAudio => "全音声",
        Msg::AllSubs => "全字幕",
        Msg::CopyTracks => "コピー",
        Msg::ToOpus | Msg::CfgAudioModeOpus => "Opus に変換",
        Msg::AllOpus => "すべて Opus に",
        Msg::AddToQueue => "キューに追加",
        Msg::AlreadyOpus => "変換前から Opus",
        Msg::SubtitleNotIncluded => "除外：コンテナ非対応",
        Msg::OpusUnavailable => "libopus なし",
        Msg::AudioMode | Msg::AudioTracks => "音声トラック",
        Msg::OpusBitratePerChannel => "Opus kbps/チャンネル",
        Msg::SkipAlreadyOpus => "Opus のトラックは変換しない",
        Msg::OpenFolderAction | Msg::HomeOpenFolder => "フォルダーを開く",
        Msg::SelectThisFolder => "このフォルダーを選択",
        Msg::SelectCurrentFolder => "現在のフォルダーを選択",
        Msg::SwitchFile => "ファイル切替",
        Msg::Cancelling => "キャンセル中…",
        Msg::MenuTitle => "メニュー",
        Msg::AppTitle => "AV1 動画変換",
        Msg::Connected => "接続済み",
        Msg::Disconnected => "未接続",
        Msg::QueueEmpty => "キューは空です",
        Msg::SelectedFile => "選択中のファイル",
        Msg::Session => "セッション",
        Msg::DiscActivity => "ディスク処理中",
        Msg::VerificationFailed => "検証失敗",
        Msg::HomeOpenFile => "動画ファイルを開く",
        Msg::HomeOpenFolderRecursive => "フォルダーを開く（サブフォルダー含む）",
        Msg::HomeRipDisc => "DVD / Blu-ray を取り込む",
        Msg::DiscSelectDrive => "ドライブ選択",
        Msg::DiscSelectTitles => "タイトル選択",
        Msg::DiscNothingSelected => "取り込むタイトルを Space で選択してください。",
        Msg::DiscOpenFolder => "ディスクフォルダーを開く…",
        Msg::DiscSelectFolder => "ディスクフォルダー選択",
        Msg::DiscScanThisFolder => "このディスクをスキャン",
        Msg::DiscScanThisImage => "イメージをスキャン",
        Msg::DiscScanning => "ディスクをスキャン中…",
        Msg::DiscDiscovering => "光学ドライブを検索中…",
        Msg::DiscNoTitles => "このディスクにタイトルがありません",
        Msg::DiscRipAction => "取込",
        Msg::DiscChapterCount => "{n} チャプター",
        Msg::StatusRipping => "取込中",
        Msg::DiscNotInstalled => {
            "MakeMKV が見つかりません。makemkv.com からインストールするか、config.toml の [disc] で makemkvcon_path を設定してください。"
        }
        Msg::DiscNoDrive => "光学ドライブが見つかりません",
        Msg::DiscDriveEmpty => "ドライブは空です。ディスクを入れて再試行してください。",
        Msg::DiscPermissionDenied => {
            "権限がないためドライブを開けません。Linux ではユーザーを cdrom グループに追加してください。"
        }
        Msg::DiscKeyExpired => {
            "MakeMKV の Blu-ray キーが期限切れです。MakeMKV で更新してください。本ツールの不具合ではなく、DVD に影響はありません。"
        }
        Msg::DiscUnreadable => {
            "ディスクを読めません。破損、非対応、または取り出された可能性があります。"
        }
        Msg::DiscInsufficientSpace => "作業フォルダーにこのタイトルを保存する空き容量がありません",
        Msg::DiscChanged => "スキャン後にディスクが変わりました。再スキャンしてください。",
        Msg::DiscNoDestination => {
            "取り込む前に設定で出力先を指定してください。作業フォルダーには出力できません。"
        }
        Msg::DiscNotADiscFolder => {
            "ディスクのコピーではありません。VIDEO_TS または BDMV を含むフォルダーか ISO イメージを選択してください。"
        }
        Msg::DiscFailedPrefix => "MakeMKV からの報告",
        Msg::Configuration | Msg::Settings => "設定",
        Msg::EncoderLabel => "エンコーダー",
        Msg::VmafDisabled => "VMAF 品質検証は無効です",
        Msg::VmafEnabledOpen => "VMAF 品質検証は有効です (しきい値: ",
        Msg::DepsNotAvailable => "必要な依存ソフトがありません",
        Msg::CurrentDirectory => "現在のフォルダー",
        Msg::SelectVideoFile => "動画ファイルを選択",
        Msg::SelectFolder => "フォルダーを選択",
        Msg::SelectedCount => "{n} 件選択中",
        Msg::NoVideoFiles => "このフォルダーに動画がありません",
        Msg::ScanningFiles => "ファイルを検索中…",
        Msg::ConfirmSelection => "選択を確認",
        Msg::Files | Msg::FileLabel => "ファイル",
        Msg::FilesSelectedCount => "{n} ファイル選択中",
        Msg::ResolutionLabel => "解像度",
        Msg::TypeLabel => "種類",
        Msg::ModeLabel => "モード",
        Msg::OutputFileLabel => "出力ファイル",
        Msg::RemuxOnly => "再多重化のみ（映像コピー）",
        Msg::EncodeVideo => "映像をエンコード (AV1)",
        Msg::VideoInfo => "動画情報",
        Msg::ScrollDetails => "詳細をスクロール",
        Msg::DiscOperationRunning => "ディスク処理が既に実行中です",
        Msg::DetectingEncoder => "AV1 エンコーダーを検出中…",
        Msg::SubtitleTracks => "字幕トラック",
        Msg::SpaceToToggle => "Space で切替",
        Msg::ForcedTag => "強制",
        Msg::Unknown => "不明",
        Msg::DvDialogTitle => "Dolby Vision ソース",
        Msg::DvDialogPrompt => "Dolby Vision を含むファイルです。変換方法を選んでください。",
        Msg::DvOptionKeep => "Dolby Vision 付き AV1（プロファイル 10）",
        Msg::DvOptionKeepDesc => "動的メタデータを AV1 に保持",
        Msg::DvOptionHdr10 => "真の HDR10 で AV1 に変換",
        Msg::DvOptionHdr10Desc => "DV 層を除去し、HDR10 静的メタデータを保持",
        Msg::DvP5Warning => {
            "プロファイル 5 に HDR10 基本層はありません。DV の保持には対応プレーヤーが必要です。HDR10 は GPU (Vulkan) で階調変換します。"
        }
        Msg::DvRecommended => "推奨",
        Msg::DvRequiresSvt => "Dolby Vision の保持には SVT-AV1 が必要です",
        Msg::DvModeHelp => "DV モード",
        Msg::DvKeptTag => "保持",
        Msg::DvConvertedTag => "HDR10 に変換",
        Msg::UseRecommended => "推奨を使用",
        Msg::AnalyzingFilesTitle => "ファイルを解析中…",
        Msg::Encoding => "エンコード中",
        Msg::ConversionQueue => "変換キュー",
        Msg::Waiting => "待機中…",
        Msg::Complete => "完了！",
        Msg::StatusAnalyzing => "解析中…",
        Msg::StatusConfiguring => "トラック選択待ち",
        Msg::StatusReady => "準備完了",
        Msg::StatusVerifying => "品質検証中…",
        Msg::StatusSearching => "CRF 検索中…",
        Msg::StatusDone => "完了",
        Msg::Elapsed => "経過",
        Msg::Eta => "残り",
        Msg::Cancelled => "キャンセル済み",
        Msg::Error | Msg::Errors => "エラー",
        Msg::ConversionComplete => "変換が完了しました！",
        Msg::Success => "成功",
        Msg::QualityWarning => "品質に関する警告",
        Msg::SourceLabel => "元ファイル",
        Msg::OutputLabel | Msg::GroupOutput => "出力",
        Msg::ReductionLabel => "削減量",
        Msg::SizeIncrease => "増加量",
        Msg::SourceFileDeleted => "元ファイルを削除しました",
        Msg::SourceKept | Msg::SourceKeptTag => "元ファイルを保持",
        Msg::KeepDvConverted => "Dolby Vision を HDR10 に変換しました",
        Msg::KeepAudioTranscoded => "音声を再エンコードしました。VMAF は音声を検証しません",
        Msg::KeepSubtitleChanged => "選択した字幕が変換または除外されました",
        Msg::KeepDvProfile7 => "Dolby Vision プロファイル 7 の拡張層は引き継がれません",
        Msg::KeepChromaOrBitDepth => {
            "4:2:0 10 ビットへの変換で色差解像度やビット深度が低下する可能性があります"
        }
        Msg::KeepStreamsUnchecked => "元のストリームを確認できませんでした",
        Msg::KeepExtraStreams => "元の映像またはデータの一部のストリームが出力にありません",
        Msg::KeepAttachments => "カバー画像または添付ファイルが出力にありません",
        Msg::KeepCancelled => "キャンセルが要求されました",
        Msg::KeepOutputChanged => "削除前に出力ファイルが変更されました",
        Msg::KeepFlushFailed => "出力のディスクへの書き込みを完了できませんでした",
        Msg::KeepSymlink => "元ファイルはシンボリックリンクです",
        Msg::KeepSourceChanged => "処理中に元ファイルが変更されました",
        Msg::KeepDeleteFailed => "元ファイルを削除できませんでした",
        Msg::KeepLedgerUnwritable => "削除記録を書き込めませんでした",
        Msg::KeepPictureProcessed => "映像の切り抜きまたはインターレース解除を行いました",
        Msg::KeepHdr10PlusDropped => "HDR10+ の動的メタデータが出力にありません",
        Msg::TimeLabel => "時間",
        Msg::ResultTitle => "結果",
        Msg::Summary => "概要",
        Msg::Results => "結果一覧",
        Msg::Converted => "変換済み",
        Msg::Skipped => "スキップ",
        Msg::TotalSpaceSaved => "合計削減量",
        Msg::TotalSpaceIncreased => "合計増加量",
        Msg::TotalTime => "合計時間",
        Msg::ThresholdLabel => "しきい値",
        Msg::SourceDeletedTag => "元ファイル削除済み",
        Msg::QualExcellent => "最高",
        Msg::QualVeryGood => "非常に良い",
        Msg::QualGood => "良い",
        Msg::QualFair => "普通",
        Msg::QualPoor => "低い",
        Msg::QualBad => "非常に低い",
        Msg::CancelEncodingTitle => "エンコード中止",
        Msg::CancelEncodingPrompt => {
            "実行中のエンコードを中止しますか？待機中のジョブも中止します。"
        }
        Msg::CancelDiscTitle => "ディスク処理中止",
        Msg::CancelDiscPrompt => "ディスクのスキャンまたは取り込みを中止しますか？",
        Msg::ExitAppTitle => "アプリを終了",
        Msg::ExitAppPrompt => "未確定のファイルやトラックの選択は失われます。終了しますか？",
        Msg::ExitAppUnsavedPrompt => "未保存の設定は失われます。終了しますか？",
        Msg::DiscardConfigTitle => "変更を破棄",
        Msg::DiscardConfigPrompt => "未保存の変更を破棄してホームに戻りますか？",
        Msg::CancelAnalysisTitle => "解析中止",
        Msg::CancelAnalysisPrompt => "残りのファイルの解析を中止しますか？",
        Msg::FinishResetPrompt => "キューを空にしてホームに戻りますか？",
        Msg::Yes => "はい",
        Msg::No => "いいえ",
        Msg::SavedExclaim => "保存しました！",
        Msg::UnsavedChanges => "未保存の変更",
        Msg::InvalidAddress => "有効な IP アドレスを入力してください",
        Msg::InvalidPort => "ポートは 1～65535 で指定してください",
        Msg::InvalidContainer => "コンテナは mkv、mp4、webm のいずれかです",
        Msg::InvalidAuthToken => {
            "アクセストークンには空白を除く印字可能な ASCII 文字を使用してください"
        }
        Msg::OutputDirectoryMissing => {
            "保存しましたが、出力先がありません。作成または変更するまで、そこへのエンコードとディスク取り込みは失敗します"
        }
        Msg::OutputDirectoryInvalid => "既存の出力フォルダーを指定してください",
        Msg::BrowseRootRequired => {
            "ループバック以外で待ち受けるには daemon.browse_root の設定が必要です"
        }
        Msg::QueueUnreadable => "保存済みキューを読み込めません。内容は {path} に保存しました",
        Msg::BrowseRootInvalid => "デーモンの閲覧ルートには既存のフォルダーを指定してください",
        Msg::StagingDirectoryInvalid => "ディスクの作業用には既存のフォルダーを指定してください",
        Msg::MakemkvconInvalid => {
            "MakeMKV には既存の makemkvcon または makemkvcon64 ファイルを指定してください"
        }
        Msg::TokenTooShort => "アクセストークンは 32 文字以上必要です",
        Msg::OutputDirectoryOutsideBrowseRoot => {
            "デーモンの閲覧ルート内にある既存の出力フォルダーを指定してください"
        }
        Msg::SettingsRestoreFailed => {
            "設定は拒否されましたが、元に戻せなかったため config.toml には拒否された設定が残っています"
        }
        Msg::BrowseRootExcludesJobs => "新しい閲覧ルートの外にキュー内のジョブがあります",
        Msg::QueuedRipsNeedOutputDirectory => "キュー内のディスク取り込みには出力先が必要です",
        Msg::QueuedRipsPinStagingDirectory => {
            "キュー内の取り込みデータは現在の作業フォルダーにあります"
        }
        Msg::ThresholdTooLowToDelete => {
            "VMAF のしきい値が 0 では品質を確認できません。値を上げるか元ファイルの削除を無効にしてください"
        }
        Msg::CfgGroupTracks | Msg::TracksTitle => "トラック",
        Msg::CfgGroupDisc => "ディスク",
        Msg::CfgVmafThreshold => "VMAF しきい値",
        Msg::CfgVmafEnabled => "VMAF を有効化",
        Msg::CfgDeleteSource => "VMAF 合格時に元ファイルを削除",
        Msg::CfgCrfMode => "CRF の選択",
        Msg::CrfModeFixed => "固定",
        Msg::CrfModeAuto | Msg::ValueAutomatic => "自動",
        Msg::CrfModeHint => {
            "自動では短いサンプルを複数の CRF で変換し、VMAF のしきい値を満たす最大値を使います。本番で未達なら CRF を下げて 1 回再試行します。"
        }
        Msg::CfgSvtPreset => "SVT-AV1 プリセット",
        Msg::CfgNvencPreset => "NVENC プリセット",
        Msg::CfgQualityPreset => "品質プリセット",
        Msg::QpLow => "低",
        Msg::QpMedium => "中",
        Msg::QpHigh => "高",
        Msg::QpCustom => "カスタム",
        Msg::CfgRfSd => "SD",
        Msg::CfgRfHd => "HD (720p)",
        Msg::CfgRfFullHd => "1080p SDR",
        Msg::CfgRfFullHdHdr => "1080p HDR",
        Msg::CfgRfFullHdDv => "1080p DV",
        Msg::CfgRfUhd => "4K SDR",
        Msg::CfgRfUhdHdr => "4K HDR",
        Msg::CfgRfUhdDv => "4K DV",
        Msg::CfgFilmGrain => "フィルムグレイン",
        Msg::CfgQsvQuality => "QSV 品質",
        Msg::CfgAmfQuality => "AMF 品質",
        Msg::EncoderSvtAv1 => "SVT-AV1（ソフトウェア）",
        Msg::VmafMinScore => "(最低 {score})",
        Msg::CfgOutputSuffix => "出力名の接尾辞",
        Msg::CfgOutputContainer => "出力コンテナ",
        Msg::CfgSameDirectory => "同じフォルダーに出力",
        Msg::CfgAudioLanguages => "優先音声言語",
        Msg::CfgSubtitleLanguages => "優先字幕言語",
        Msg::CfgLanguage => "言語",
        Msg::GroupAppearance => "外観",
        Msg::CfgTheme => "テーマ",
        Msg::ThemePreview => "テーマのプレビュー",
        Msg::ThemeHint => {
            "←/→ でテーマをプレビュー。保存すると自分のアカウントにのみ適用され、デーモンには影響しません。"
        }
        Msg::CfgIcons => "アイコン",
        Msg::CfgBorders => "枠線",
        Msg::CfgMotion => "動作中のアニメーション",
        Msg::BordersRounded => "角丸",
        Msg::BordersPlain => "角形",
        Msg::IconsHint => {
            "Nerd Font には端末側で対応フォントが必要です。ASCII では枠線と句読点も簡略化されます。"
        }
        Msg::MotionHint => "解析や検証など進捗率のない処理で動作中の表示を動かします。",
        Msg::AppearanceLoadFailed => "appearance.toml を読み込めません。標準の外観を使用します。",
        Msg::AppearanceSaveFailed => {
            "appearance.toml を保存できません。設定をデーモンに送信しませんでした: {error}"
        }
        Msg::AppearanceOnlySaved => {
            "外観はローカルに保存しました。デーモンの設定は未確認です: {error}"
        }
        Msg::SettingsSavePending => "前回の保存処理中です。デーモンの応答後に再試行してください。",
        Msg::CfgDaemonAutostart | Msg::DaemonAutostartOn => "ログイン時に起動",
        Msg::CfgDaemonAutostartHint => {
            "ログイン時にデーモンを起動し、TUI を開かずにキューを再開します。保存せずにすぐ反映されます。"
        }
        Msg::CfgDaemonBindAddress => "デーモンの待受アドレス",
        Msg::CfgDaemonPort => "デーモンのポート",
        Msg::CfgDaemonBrowseRoot => "デーモンの閲覧ルート",
        Msg::CfgMakemkvconPath => "MakeMKV 実行ファイル",
        Msg::CfgStagingDirectory => "ディスク作業フォルダー",
        Msg::CfgCrop => "黒帯を除去",
        Msg::CfgDeinterlace => "インターレース解除",
        Msg::CfgInverseTelecine => "逆テレシネ",
        Msg::CfgDiscRipsOnly => "切り抜き・解除はディスクのみ",
        Msg::CfgDeleteProcessedSource => "切り抜き・解除時も元を削除",
        Msg::DeleteProcessedSourceWarning => {
            "VMAF は同じ切り抜きやインターレース解除を施した元映像と比較するため、処理自体の正しさは確認できません。"
        }
        Msg::CfgDeleteHdr10PlusSource => "HDR10+ の元ファイルを削除",
        Msg::DeleteHdr10PlusSourceWarning => {
            "AV1 出力には HDR10+ 動的メタデータが含まれません。元ファイルを削除すると永久に失われます。"
        }
        Msg::Hdr10PlusDroppedHint => "出力には HDR10+ 動的メタデータが含まれません。",
        Msg::InverseTelecineHint => {
            "テレシネ映像（NTSC DVD）を通常の解除処理ではなく元のフレームに戻します。インターレース解除を有効にしてください。"
        }
        Msg::CfgDaemonAuthToken => "デーモンのアクセストークン",
        Msg::CfgDaemonAllowInsecureLan => "安全でない LAN 接続 (HTTP)",
        Msg::CfgDaemonBehindProxy => "リバースプロキシ経由",
        Msg::DaemonLegacyConsent => {
            "デーモンは無効でした。起動すると保存済みの変換を再開することがあります。続行するには `av1converter --start` を一度実行してください。"
        }
        Msg::DaemonManualLan => {
            "自動起動にはループバックアドレスが必要です。ネットワークで待ち受けるには `av1converter --start` を実行してください。"
        }
        Msg::DaemonListening => "デーモンの待受先",
        Msg::DaemonPublicHttp => {
            "警告：ネットワークに公開されたデーモンは暗号化なしの HTTP を使用しています。HTTPS 経由にするか信頼できるネットワークでのみ使用してください。"
        }
        Msg::DaemonPublicHttpRefused => {
            "ループバック以外での平文 HTTP 接続を拒否しました。許可するには daemon.allow_insecure_lan = true を設定するか、127.0.0.1 で待ち受け HTTPS リバースプロキシを使用してください。"
        }
        Msg::DaemonTokenGenerated => {
            "強力なアクセストークンが未設定のため生成し、設定ファイルに保存しました。デーモンはそこから読み込みます。"
        }
        Msg::EncoderUnavailable => {
            "警告：この FFmpeg に選択したエンコーダーがありません。すべてのエンコードが失敗します。"
        }
        Msg::ConfigUnreadableRefused => {
            "config.toml を読めません。修正または削除して再試行してください"
        }
        Msg::DaemonShuttingDown => "終了処理中。エンコードを停止しています…",
        Msg::DaemonStarted => "デーモンをバックグラウンドで起動しました",
        Msg::DaemonStartFailed => "デーモンを起動できません。ログを確認してください:",
        Msg::DaemonAlreadyRunning => "デーモンは既に実行中です",
        Msg::DaemonRefusedTuiEncoding => {
            "TUI (PID {pid}) でエンコード中です。完了を待つか TUI を終了してからデーモンを起動してください。"
        }
        Msg::DaemonRunning => "デーモンは実行中です",
        Msg::DaemonNotRunning => "デーモンは実行されていません",
        Msg::DaemonStopped => "デーモンを停止しました",
        Msg::DaemonStopFailed => "デーモンを停止できません:",
        Msg::DaemonStopHint => "停止コマンド: av1converter --stop",
        Msg::DaemonServiceInstalled => "ログイン時にデーモンが起動します",
        Msg::DaemonServiceStillStarting => {
            "デーモンを起動中です。しばらくしてから av1converter --status で確認してください。"
        }
        Msg::DaemonServiceUninstalled => "ログイン時にデーモンは起動しません",
        Msg::DaemonServiceFailed => "ログイン時の自動起動を変更できません:",
        Msg::DaemonServiceUnsupported => {
            "ログイン時の起動は Linux (systemd) と macOS のみ対応しています"
        }
        Msg::DaemonServiceLingerHint => "ヘッドレス環境では次を実行: loginctl enable-linger $USER",
        Msg::DaemonAutostartOff => "ログイン時に起動しない",
        Msg::ClearFinished => "完了分を消去",
        Msg::SelectFolderRecursive => "サブフォルダーも含めて選択",
        Msg::TracksLocked => "エンコード中のためトラックは変更できません。",
        Msg::ApplyRemaining => "残りにも適用",
        Msg::TracksApplied => "{n} ファイルに適用済み",
        Msg::SelectAll => "すべて選択",
        Msg::ClearAll => "すべて解除",
        Msg::RemovedFinished => "完了したジョブを {n} 件削除しました",
        Msg::NothingAdded => "追加はありません",
        Msg::RemoveFromQueue => "キューから削除",
        Msg::GroupGeneral => "一般",
        Msg::GroupQuality => "品質",
        Msg::GroupPerformance => "パフォーマンス",
        Msg::GroupAudio => "音声",
        Msg::GroupDaemon => "デーモン",
        Msg::GroupVideo => "映像",
        Msg::PictureCropped => "{width}×{height} に切り抜き",
        Msg::PictureDeinterlaced => "インターレース解除済み",
        Msg::PictureInverseTelecined => "逆テレシネ適用済み",
        Msg::GroupRateFactors => "レート係数",
        Msg::CfgOutputDirectory => "出力フォルダー",
        Msg::CfgSelectAllFallback => "該当なしなら全トラックを選択",
        Msg::RestartRequired => "デーモンの再起動が必要です。",
        Msg::DeleteSourceWarning => {
            "映像品質の合格後に元ファイルを完全に削除します。音声、字幕、メタデータの品質は検証しません。"
        }
        Msg::BackToQueue => "キューに戻る",
        Msg::ConfirmTracks => "トラック確定",
        Msg::ErrOutsideBrowseRoot => "閲覧ルートの外にあるパスです。",
        Msg::ErrPathMissing => "パスが存在しません。",
        Msg::ErrNotVideoFile => "動画ファイルではありません。",
        Msg::ErrNotDirectory => "フォルダーではありません。",
        Msg::ErrReadDirectory => "フォルダーを読めません: {error}",
        Msg::ErrJobEncoding => "このファイルは既にエンコード中です。",
        Msg::ErrJobNotEditable => "このファイルはエンコード中か処理済みです。",
        Msg::ErrTargetChanged => {
            "設定の出力コーデックが変更されました。エンコード前にこのファイルをもう一度確認してください。"
        }
        Msg::ErrJobRipping => "ディスクから取り込み中のファイルです。",
        Msg::ErrExperimentalSource => {
            "H.266 では、ディスクのタイトル、リマックス、この種類の Dolby Vision は扱えません。このファイルには設定で AV1 エンコーダーを選択してください。"
        }
        Msg::ErrExperimentalDisc => {
            "ディスクのタイトルは AV1 にのみエンコードできます。実験的なコーデックを選ぶ前に完了または削除するか、取り込みには AV1 エンコーダーを選択してください。"
        }
        Msg::ErrCodecChecking => {
            "FFmpeg が {codec} を {container} に書き込めるか確認中です。しばらくしてからもう一度お試しください。"
        }
        Msg::ErrCodecUnavailable => {
            "デーモンの FFmpeg は {container} で有効な {codec} ファイルを書き込めません。対応するビルドをインストールしてデーモンを再起動するか、別の形式を選択してください。"
        }
        Msg::EncoderSvtAv2 => "AV2（実験的）",
        Msg::DescSvtAv2 => {
            "MP4 · CRF 120 · SDR のみ。再生環境に制限あり。元ファイルを保持。VMAF は無効。"
        }
        Msg::Av2Notice => {
            "AV2（実験的） · MP4 · SDR のみ。再生環境に制限あり。元ファイルを保持。VMAF は無効。"
        }
        Msg::ErrAv2Source => "AV2 にはリマックスやディスク抽出を伴わない SDR ファイルが必要です。",
        Msg::ErrAv2Movie => "AV2 MP4 の検証に失敗しました。元ファイルを保持しました。",
        Msg::EncoderVvenc => "H.266 / VVC（実験的）",
        Msg::CfgVvcPreset => "VVC プリセット",
        Msg::CfgVvcQp => "VVC QP",
        Msg::DescVvenc => {
            "AV1 よりはるかに遅く、小さくなるとは限りません。元のファイルは削除しません。"
        }
        Msg::DescVvcPreset => "0 が最速、4 が最も遅く圧縮率が最高です。既定値: 2。",
        Msg::DescVvcQp => {
            "0 から 63 の固定品質です。小さいほど高品質でファイルが大きくなります。既定値: 24。"
        }
        Msg::ProbeChecking => "デーモンが FFmpeg で書き込める形式を確認しています。",
        Msg::ProbeMissingEncoder => "デーモンの FFmpeg にはこのエンコーダーが含まれていません。",
        Msg::ProbeDecodeFailed => {
            "デーモンの FFmpeg はこの形式をデコードできないため、出力を検証できません。"
        }
        Msg::ProbeFailed => "このコンテナーでのテストエンコードがデーモンで失敗しました。",
        Msg::VvcNotice => {
            "実験的な H.266 / VVC エンコード: 時間がかかり、対応プレーヤーも限られます。元のファイルは常に保持されます。"
        }
        Msg::VvcDolbyVisionDropped => {
            "H.266 では Dolby Vision を保持できません。出力にはこのファイルに含まれる標準の映像を使います。"
        }
        Msg::VvcDolbyVisionToneMapped => {
            "H.266 では Dolby Vision を保持できません。このプロファイル 5 のファイルは GPU で HDR10 に変換され、VMAF では検証されません。"
        }
        Msg::ErrScanRunning => "別のフォルダーを再帰的にスキャン中です。",
        Msg::ErrScanDiscFirst => "取り込む前にディスクをスキャンしてください。",
        Msg::ErrAutostartLocalOnly => "自動起動はデーモンが動作するマシンでのみ変更できます。",
        Msg::ErrIo => "「{path}」で「{operation}」中に入出力エラー: {message}",
        Msg::ErrAnalysisFailed => "動画解析失敗: {message}",
        Msg::ErrConfigFailed => "設定エラー: {message}",
        Msg::ErrVmafFailed => "VMAF 計算失敗: {message}",
        Msg::ErrParseFailed => "{context} の解析エラー: {message}",
        Msg::ErrCommandFailed => "コマンド実行失敗: {message}",
        Msg::ErrAnalysisPanicked => "{path} の解析中に異常終了しました",
        Msg::ErrNoVideoStream => "映像ストリームがありません",
        Msg::ErrMissingDecoder => {
            "この FFmpeg は {codec} をデコードできません。完全版をインストールし、ファイルを再追加してください"
        }
        Msg::ErrSourceChangedSinceAnalysis => {
            "解析後に元ファイルが変わりました。一度リストから外して再追加してください"
        }
        Msg::ErrSourceChangedWhilePreparing => {
            "準備中に元ファイルが変わりました。一度リストから外して再追加してください"
        }
        Msg::ErrSourceHoldFailed => "元ファイルを開いたままにできません: {error}",
        Msg::ErrOutputIsInput => "入出力のパスが同じです。接尾辞とコンテナを確認してください",
        Msg::ErrOutputExists => "出力ファイルは既に存在するため上書きしません",
        Msg::ErrOutputAppeared => "エンコード中に出力ファイルが作成されたため上書きしません",
        Msg::ErrEncodeShort => {
            "FFmpeg は元の {duration} 秒より {missing} 秒早く停止しましたが成功を報告しました"
        }
        Msg::ErrFfmpegFailed => "FFmpeg 失敗 ({status})",
        Msg::ErrPathNotUtf8 => "ファイルパスが正しい UTF-8 ではありません: {path}",
        Msg::ErrEncodePanicked => "{path} のエンコード中に異常終了しました",
        Msg::Browse => "参照…",
        Msg::RemoveRipPrompt => {
            "このジョブを取り除きますか？ディスクから取り込んだファイルも削除されます。"
        }
        Msg::ClearFinishedRipPrompt => {
            "完了したジョブを消去しますか？該当するディスク取り込みファイルも削除されます。"
        }
        Msg::TerminalTooSmall => "端末が小さすぎます。{w} × {h} 以上にしてください。q で終了。",
        Msg::DaemonVersionMismatch => {
            "デーモンは {daemon}、TUI は {tui} です。`av1converter --restart` を実行してください。"
        }
        Msg::DaemonUnreachable => "デーモンは実行中ですが {addr} で応答しません。",
        Msg::DaemonUnreachableRetrying => "デーモンに接続できません。再試行中…",
        Msg::DaemonTokenRejected => {
            "デーモンが TUI のトークンを拒否しました。config.toml の `daemon.auth_token` を確認してください。"
        }
        Msg::JobRemovedByDaemon => "このジョブはデーモンのキューにもうありません。",
        Msg::TracksNotConfirmed => {
            "トラックの変更は未適用です。ファイルを開き直し、Enter で適用してください。"
        }
        Msg::NoAudioSelected => "音声未選択：出力は無音になります。",
        Msg::DaemonRestartedEditDiscarded => "デーモンの再起動でトラックの選択が破棄されました。",
        Msg::DaemonRequestFailed => "デーモンから応答がありません: {error}",
        Msg::HostSettingsReadOnly => {
            "デーモンがこの TUI をリモートと判定したため、ホスト設定は読み取り専用です。"
        }
        Msg::DepsTitle => "依存ソフト",
        Msg::DepFfmpeg => "FFmpeg と FFprobe (8.0 以上)",
        Msg::DepHevc => "HEVC (H.265) デコーダー",
        Msg::DepH264 => "H.264 デコーダー",
        Msg::DepVc1 => "VC-1 デコーダー",
        Msg::DepSvtAv1 => "SVT-AV1 エンコーダー",
        Msg::DepVmaf => "VMAF 検証",
        Msg::DepOpus => "Opus 音声変換",
        Msg::DepLibplacebo => "libplacebo（DV 5 階調変換）",
        Msg::DepMakemkv => "MakeMKV（ディスク取込）",
        Msg::DepInstalled => "導入済み",
        Msg::DepMissing => "未導入",
        Msg::DepCopyCommand => "コマンドをコピー",
        Msg::DepCopied => "コマンドをクリップボードにコピーしました",
        Msg::DepNoCommand => "この環境では単一コマンドで導入できません。ドキュメントをご覧ください",
        Msg::Retry => "再試行",
        Msg::RetryAll => "すべて再試行",
        Msg::RetryRefused => "{n} ファイルを再試行できませんでした",
        Msg::ErrJobNotEncoding => "このファイルはエンコード中ではありません。",
        Msg::SkipFile => "現在のファイルをスキップ",
        Msg::SkipFilePrompt => "{file} の変換を停止しますか？他のファイルは続行します。",
        Msg::CopyPath => "出力パスをコピー",
        Msg::PathCopied => "出力パスをコピーしました",
        Msg::FinishedWithErrors => "エラーありで完了",
        Msg::ApplyRemainingPrompt => {
            "このファイルと他の {n} 件に適用し、変換キューに追加しますか？トラックは位置順に対応します。"
        }
        Msg::ApplyRemainingDiffers => {
            "トラック構成が異なるファイル: {m} 件。先に確認してください。"
        }
        Msg::ValueNone => "なし",
        Msg::DescRateFactorAuto => {
            "VMAF のしきい値を満たす最大の CRF を自動検索する際の開始値です。"
        }
        Msg::ValueNotSet => "未設定",
        Msg::ValueUnrestricted => "制限なし",
        Msg::ValueSystemTemp => "システムの一時フォルダー",
        Msg::ValueAllTracks => "全トラック",
        Msg::DescLanguage => "画面表示とデーモンのメッセージに使う言語です。",
        Msg::DescEncoder => {
            "SVT-AV1 は CPU で動作します。他は対応する NVIDIA、Intel、AMD の GPU が必要です。"
        }
        Msg::DescBorders => "パネルやダイアログの角の形です。",
        Msg::DescSvtPreset => "0 は最も低速で圧縮率が最高、13 は最速です。既定値: 4。",
        Msg::DescNvencPreset => "p1 は最速、p7 は最も低速で最高画質です。既定値: p4。",
        Msg::DescQualityPreset => {
            "高画質ほどファイルは大きくなります。カスタムでは解像度ごとに設定できます。"
        }
        Msg::DescVmafEnabled => {
            "エンコード後に元ファイルと比較します。CRF 自動選択と元ファイルの削除に必要です。"
        }
        Msg::DescVmafThreshold => {
            "平均とサンプル中の最低フレームの両方に必要な点数です (0～100)。既定値: 90。"
        }
        Msg::DescRateFactor => "値が小さいほど画質が上がりファイルが大きくなります。",
        Msg::DescFilmGrain => "再現するフィルム粒子の強さ。0（無効）～50。",
        Msg::DescOutputSuffix => "出力ファイル名の末尾に追加します。",
        Msg::DescOutputContainer => "新しい出力ファイルの形式です。",
        Msg::DescSameDirectory => {
            "元ファイルと同じ場所に保存します。無効時は出力フォルダーを使います。"
        }
        Msg::DescOutputDirectory => {
            "元ファイルと同じ場所に保存しない場合の既存フォルダーです。ディスク取り込みでは常に使います。"
        }
        Msg::DescTrackLanguages => {
            "eng, ita のように言語コードをカンマで区切ります。一致するトラックを選択します。"
        }
        Msg::DescSelectAllFallback => {
            "一致しなければすべて選択します。無効時は最初の音声のみで字幕は選択しません。"
        }
        Msg::DescAudioMode => "新規ファイルの初期設定です。トラックごとに変更できます。",
        Msg::DescOpusBitrate => "ステレオはこの値の 2 倍、5.1 は 6 倍です。既定値: 64。",
        Msg::DescSkipOpus => "Opus トラックは再エンコードせずコピーします。",
        Msg::DescCrop => "黒帯を検出して除去します。",
        Msg::DescDeinterlace => {
            "DVD に多いインターレース映像を検出し、完全なフレームに変換します。"
        }
        Msg::DescDiscRipsOnly => {
            "自分で追加したファイルには切り抜きやインターレース解除を行いません。"
        }
        Msg::DescBindAddress => {
            "デーモンの待受アドレスです。127.0.0.1 ではこの端末からのみ接続できます。"
        }
        Msg::DescPort => "デーモンの待受ポートです。既定値: 8399。",
        Msg::DescBrowseRoot => {
            "このフォルダー内のみ閲覧・変換できます。ネットワーク接続には必須です。"
        }
        Msg::DescAccessToken => {
            "デーモン接続用のパスワードです。自動生成されます。空欄で現在の値を保持します。"
        }
        Msg::InsecureLanWarning => {
            "ネットワークアドレスで有効にすると他の端末から接続でき、トークンは暗号化されずに送信されます。"
        }
        Msg::DescBehindProxy => {
            "この端末のリバースプロキシから転送する場合に有効化。全接続がリモート扱いになり、ここでも「デーモン」と「ディスク」は読取専用になります。解除にはデーモンを停止し config.toml を編集してください。"
        }
        Msg::DescMakemkvconPath => "makemkvcon の場所です。空欄なら自動検出します。",
        Msg::DescStagingDirectory => "取り込んだタイトルをエンコードまで保管する場所です。",
        Msg::EditValue => "値を入力",
        Msg::InvalidNumber => "{min}～{max} の数値を入力してください",
        Msg::InvalidWholeNumber => "{min}～{max} の整数を入力してください",
        Msg::NextSection => "次のセクション",
        Msg::PreviousSection => "前のセクション",
        Msg::ShowHidden => "隠し項目を表示",
        Msg::HideHidden => "隠し項目を隠す",
        Msg::Search => "検索",
        Msg::RemoveFromList => "リストから除外",
        Msg::WorkContinues => {
            "処理はバックグラウンドで続きます。確認は av1converter、停止は av1converter --stop を実行してください。"
        }
        Msg::FinishingRequests => {
            "デーモンが最後の変更を受理するのを待っています。Ctrl+C で待機を終了します。"
        }
        Msg::ExitAppAllPrompt => {
            "未保存の設定と未確定のファイルやトラックの選択は失われます。終了しますか？"
        }
        Msg::Help => "ヘルプ",
        Msg::HelpShiftNote => "大文字は Shift を押しながら入力します。",
        Msg::FirstLast => "先頭 / 末尾",
        Msg::TenRows => "10 行移動",
    }
}
