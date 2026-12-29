//! A zero-width joiner (U+200D) between lam and alef keeps Ratatui's measured
//! width in sync with the two cells it draws for those letters.

use super::Msg;

#[allow(clippy::too_many_lines)]
pub(super) fn t(msg: Msg) -> &'static str {
    match msg {
        Msg::Navigate => "تنقل",
        Msg::MoveUp => "ل‍أعلى",
        Msg::Select => "اختيار",
        Msg::Proceed => "التالي",
        Msg::Back => "رجوع",
        Msg::Toggle => "تبديل",
        Msg::Quit => "خروج",
        Msg::Continue => "متابعة",
        Msg::Cancel => "إلغاء",
        Msg::Confirm => "تأكيد",
        Msg::NewConversion => "تحويل جديد",
        Msg::Adjust => "ضبط",
        Msg::EditText => "تحرير النص",
        Msg::Save => "حفظ",
        Msg::SwitchPanel => "تبديل اللوحة",
        Msg::SwitchMode => "تبديل الوضع",
        Msg::AllAudio => "كل الصوتيات",
        Msg::AllSubs => "كل الترجمات",
        Msg::CopyTracks => "نسخ",
        Msg::ToOpus => "إلى Opus",
        Msg::AllOpus => "الكل إلى Opus",
        Msg::AddToQueue => "إضافة للطابور",
        Msg::AlreadyOpus => "بصيغة Opus أصل‍ا",
        Msg::SubtitleNotIncluded => "مستبعد: الحاوية ل‍ا تدعمه",
        Msg::OpusUnavailable => "libopus غير متاح",
        Msg::AudioMode | Msg::AudioTracks => "مسارات الصوت",
        Msg::OpusBitratePerChannel => "معدل Opus لكل قناة (كبت/ث)",
        Msg::SkipAlreadyOpus => "تخطي مسارات Opus",
        Msg::OpenFolderAction | Msg::HomeOpenFolder => "فتح مجلد",
        Msg::SelectThisFolder => "اختيار هذا المجلد",
        Msg::SelectCurrentFolder => "اختيار المجلد الحالي",
        Msg::SwitchFile => "تبديل الملف",
        Msg::Cancelling => "جار ال‍إلغاء…",
        Msg::MenuTitle => "القائمة",
        Msg::AppTitle => "محول الفيديو إلى AV1",
        Msg::Connected => "متصل",
        Msg::Disconnected => "غير متصل",
        Msg::QueueEmpty => "الطابور فارغ",
        Msg::SelectedFile => "الملف المحدد",
        Msg::Session => "الجلسة",
        Msg::DiscActivity => "عملية على القرص جارية",
        Msg::VerificationFailed => "فشل التحقق",
        Msg::HomeOpenFile => "فتح ملف فيديو",
        Msg::HomeOpenFolderRecursive => "فتح مجلد ومجلداته الفرعية",
        Msg::HomeRipDisc => "استخراج DVD / Blu-ray",
        Msg::DiscSelectDrive => "اختيار محرك ال‍أقراص",
        Msg::DiscSelectTitles => "اختيار العناوين",
        Msg::DiscNothingSelected => "حدد عنوانا بمفتاح المسافة قبل ال‍استخراج.",
        Msg::DiscOpenFolder => "فتح مجلد قرص…",
        Msg::DiscSelectFolder => "اختيار مجلد القرص",
        Msg::DiscScanThisFolder => "فحص هذا القرص",
        Msg::DiscScanThisImage => "فحص صورة القرص",
        Msg::DiscScanning => "جار فحص القرص…",
        Msg::DiscDiscovering => "جار البحث عن محركات أقراص ضوئية…",
        Msg::DiscNoTitles => "لم يعثر على عناوين في القرص",
        Msg::DiscRipAction => "استخراج",
        Msg::DiscChapterCount => "الفصول: {n}",
        Msg::StatusRipping => "جار ال‍استخراج",
        Msg::DiscNotInstalled => {
            "لم يتم العثور على MakeMKV. ثبته من makemkv.com أو اضبط makemkvcon_path في قسم [disc] من config.toml."
        }
        Msg::DiscNoDrive => "لم يتم العثور على محرك أقراص ضوئي",
        Msg::DiscDriveEmpty => "المحرك فارغ. أدخل قرصا وحاول مجددا.",
        Msg::DiscPermissionDenied => "ل‍ا إذن بفتح المحرك. على Linux أضف المستخدم إلى مجموعة cdrom.",
        Msg::DiscKeyExpired => {
            "انتهت صل‍احية مفتاح Blu-ray في MakeMKV. جدده في MakeMKV. هذا ليس خلل‍ا في المحول ول‍ا يؤثر على أقراص DVD."
        }
        Msg::DiscUnreadable => "تعذرت قراءة القرص. قد يكون تالفا أو غير مدعوم أو تم إخراجه.",
        Msg::DiscInsufficientSpace => "ل‍ا توجد مساحة كافية لهذا العنوان في مجلد التجهيز",
        Msg::DiscChanged => "تغير القرص بعد الفحص. افحصه مجددا.",
        Msg::DiscNoDestination => {
            "حدد مجلد ال‍إخراج في ال‍إعدادات قبل ال‍استخراج. ل‍ا يمكن حفظ الناتج في مجلد التجهيز."
        }
        Msg::DiscNotADiscFolder => {
            "هذه ليست نسخة قرص. اختر مجلدا يحوي VIDEO_TS أو BDMV أو صورة ISO."
        }
        Msg::DiscFailedPrefix => "رسالة من MakeMKV",
        Msg::Configuration => "الضبط",
        Msg::EncoderLabel => "المرمز",
        Msg::VmafDisabled => "التحقق من الجودة عبر VMAF معطل",
        Msg::VmafEnabledOpen => "التحقق عبر VMAF مفعل (الحد: ",
        Msg::DepsNotAvailable => "بعض المتطلبات غير متاحة",
        Msg::CurrentDirectory => "المجلد الحالي",
        Msg::SelectVideoFile => "اختيار ملف فيديو",
        Msg::SelectFolder => "اختيار مجلد",
        Msg::SelectedCount => "المحدد: {n}",
        Msg::NoVideoFiles => "ل‍ا ملفات فيديو في هذا المجلد",
        Msg::ScanningFiles => "جار فحص الملفات…",
        Msg::ConfirmSelection => "تأكيد ال‍اختيار",
        Msg::Files => "الملفات",
        Msg::FilesSelectedCount => "الملفات المحددة: {n}",
        Msg::FileLabel => "الملف",
        Msg::ResolutionLabel => "الدقة",
        Msg::TypeLabel => "النوع",
        Msg::ModeLabel => "الوضع",
        Msg::OutputFileLabel => "ملف ال‍إخراج",
        Msg::RemuxOnly => "إعادة تغليف فقط (نسخ الفيديو)",
        Msg::EncodeVideo => "ترميز الفيديو (AV1)",
        Msg::VideoInfo => "معلومات الفيديو",
        Msg::ScrollDetails => "تمرير التفاصيل",
        Msg::DiscOperationRunning => "هناك عملية جارية على القرص",
        Msg::DetectingEncoder => "جار اكتشاف مرمز AV1…",
        Msg::SubtitleTracks => "مسارات الترجمة",
        Msg::SpaceToToggle => "المسافة للتبديل",
        Msg::ForcedTag => "إجبارية",
        Msg::Unknown => "مجهول",
        Msg::DvDialogTitle => "مصدر Dolby Vision",
        Msg::DvDialogPrompt => "يحتوي الملف على Dolby Vision. كيف تريد تحويله؟",
        Msg::DvOptionKeep => "AV1 مع Dolby Vision (ملف تعريف 10)",
        Msg::DvOptionKeepDesc => "يبقي البيانات الوصفية الديناميكية في AV1",
        Msg::DvOptionHdr10 => "AV1 مع HDR10 حقيقي",
        Msg::DvOptionHdr10Desc => "يحذف طبقة DV ويبقي بيانات HDR10 الوصفية الثابتة",
        Msg::DvP5Warning => {
            "ل‍ا طبقة HDR10 أساسية في ملف التعريف 5. يتطلب DV مشغل‍ا يدعمه. يستخدم HDR10 تعيين الدرجات على GPU (Vulkan)."
        }
        Msg::DvRecommended => "موصى به",
        Msg::DvRequiresSvt => "يتطلب تمرير Dolby Vision مرمز SVT-AV1",
        Msg::DvModeHelp => "وضع DV",
        Msg::DvKeptTag => "محفوظ",
        Msg::DvConvertedTag => "إلى HDR10",
        Msg::UseRecommended => "استخدام الموصى به",
        Msg::AnalyzingFilesTitle => "جار تحليل الملفات…",
        Msg::Encoding => "جار الترميز",
        Msg::ConversionQueue => "طابور التحويل",
        Msg::Waiting => "قيد ال‍انتظار…",
        Msg::Complete => "اكتمل!",
        Msg::StatusAnalyzing => "جار التحليل…",
        Msg::StatusConfiguring => "بانتظار المسارات",
        Msg::StatusReady => "جاهز",
        Msg::StatusVerifying => "جار فحص الجودة…",
        Msg::StatusSearching => "جار تحديد CRF…",
        Msg::StatusDone => "مكتمل",
        Msg::Elapsed => "المنقضي",
        Msg::Eta => "المتبقي",
        Msg::Cancelled => "ملغى",
        Msg::Error => "خطأ",
        Msg::ConversionComplete => "اكتمل التحويل!",
        Msg::Success => "نجاح",
        Msg::QualityWarning => "تحذير بشأن الجودة",
        Msg::SourceLabel => "المصدر",
        Msg::OutputLabel | Msg::GroupOutput => "ال‍إخراج",
        Msg::ReductionLabel => "التوفير",
        Msg::SizeIncrease => "زيادة الحجم",
        Msg::SourceFileDeleted => "تم حذف الملف ال‍أصلي",
        Msg::SourceKept | Msg::SourceKeptTag => "تم ال‍احتفاظ بال‍أصل",
        Msg::KeepDvConverted => "تم تحويل Dolby Vision إلى HDR10",
        Msg::KeepAudioTranscoded => "أعيد ترميز الصوت ول‍ا يتحقق منه VMAF",
        Msg::KeepSubtitleChanged => "تم تحويل مسار ترجمة محدد أو استبعاده",
        Msg::KeepDvProfile7 => "لم تنقل طبقة التحسين لملف تعريف Dolby Vision 7",
        Msg::KeepChromaOrBitDepth => "قد يقلل ترميز 4:2:0 بعشرة بتات دقة ال‍ألوان أو عمق البت",
        Msg::KeepStreamsUnchecked => "تعذر فحص تدفقات المصدر",
        Msg::KeepExtraStreams => "بعض تدفقات الفيديو أو البيانات ال‍أصلية غير موجودة في الناتج",
        Msg::KeepAttachments => "لم تنقل صورة الغل‍اف أو المرفقات إلى الناتج",
        Msg::KeepCancelled => "تم طلب ال‍إلغاء",
        Msg::KeepOutputChanged => "تغير ملف ال‍إخراج قبل الحذف",
        Msg::KeepFlushFailed => "تعذر إتمام كتابة الناتج على القرص",
        Msg::KeepSymlink => "المصدر رابط رمزي",
        Msg::KeepSourceChanged => "تغير المصدر أثناء تنفيذ المهمة",
        Msg::KeepDeleteFailed => "تعذر حذف المصدر",
        Msg::KeepLedgerUnwritable => "تعذرت كتابة سجل الحذف",
        Msg::KeepPictureProcessed => "تم قص الصورة أو إزالة تشابكها",
        Msg::KeepHdr10PlusDropped => "لم تنقل بيانات HDR10+ الوصفية الديناميكية إلى الناتج",
        Msg::TimeLabel => "الوقت",
        Msg::ResultTitle => "النتيجة",
        Msg::Summary => "الملخص",
        Msg::Results => "النتائج",
        Msg::Converted => "تم تحويله",
        Msg::Skipped => "تم تخطيه",
        Msg::Errors => "أخطاء",
        Msg::TotalSpaceSaved => "إجمالي المساحة الموفرة",
        Msg::TotalSpaceIncreased => "إجمالي الزيادة في الحجم",
        Msg::TotalTime => "الوقت ال‍إجمالي",
        Msg::ThresholdLabel => "الحد",
        Msg::SourceDeletedTag => "تم حذف ال‍أصل",
        Msg::QualExcellent => "ممتازة",
        Msg::QualVeryGood => "جيدة جدا",
        Msg::QualGood => "جيدة",
        Msg::QualFair => "مقبولة",
        Msg::QualPoor => "ضعيفة",
        Msg::QualBad => "رديئة",
        Msg::CancelEncodingTitle => "إلغاء الترميز",
        Msg::CancelEncodingPrompt => {
            "هل تريد إلغاء الترميز الحالي؟ ستلغى أيضا المهام التي تنتظر الترميز."
        }
        Msg::CancelDiscTitle => "إلغاء عملية القرص",
        Msg::CancelDiscPrompt => "هل تريد إلغاء فحص القرص أو ال‍استخراج الجاري؟",
        Msg::ExitAppTitle => "الخروج من التطبيق",
        Msg::ExitAppPrompt => "ستفقد اختيارات الملفات أو المسارات غير المؤكدة. هل تخرج رغم ذلك؟",
        Msg::ExitAppUnsavedPrompt => "ستفقد ال‍إعدادات غير المحفوظة. هل تخرج رغم ذلك؟",
        Msg::DiscardConfigTitle => "تجاهل التغييرات",
        Msg::DiscardConfigPrompt => "هل تتجاهل التغييرات غير المحفوظة وتعود للشاشة الرئيسية؟",
        Msg::CancelAnalysisTitle => "إلغاء التحليل",
        Msg::CancelAnalysisPrompt => "هل تلغي تحليل الملفات المتبقية؟",
        Msg::FinishResetPrompt => "هل تفرغ الطابور وتعود للشاشة الرئيسية؟",
        Msg::Yes => "نعم",
        Msg::No => "ل‍ا",
        Msg::Settings => "ال‍إعدادات",
        Msg::SavedExclaim => "تم الحفظ!",
        Msg::UnsavedChanges => "تغييرات غير محفوظة",
        Msg::InvalidAddress => "أدخل عنوان IP صالحا",
        Msg::InvalidPort => "أدخل منفذا من 1 إلى 65535",
        Msg::InvalidContainer => "يجب أن تكون الحاوية mkv أو mp4 أو webm",
        Msg::InvalidAuthToken => "استخدم في رمز الوصول محارف ASCII قابلة للطباعة دون مسافات",
        Msg::OutputDirectoryMissing => {
            "تم الحفظ لكن مجلد ال‍إخراج غير موجود. سيفشل الترميز وال‍استخراج إليه حتى تنشئه أو تختار غيره"
        }
        Msg::OutputDirectoryInvalid => "يجب أن يكون مجلد ال‍إخراج موجودا",
        Msg::BrowseRootRequired => {
            "لل‍استماع خارج واجهة ال‍استرجاع المحلية يجب تحديد daemon.browse_root"
        }
        Msg::QueueUnreadable => "تعذرت قراءة الطابور المحفوظ. تم حفظ محتواه في {path}",
        Msg::BrowseRootInvalid => "يجب أن يكون مجلد التصفح الجذر للخدمة موجودا",
        Msg::StagingDirectoryInvalid => "يجب أن يكون مجلد تجهيز القرص موجودا",
        Msg::MakemkvconInvalid => {
            "يجب أن يشير مسار MakeMKV إلى ملف موجود اسمه makemkvcon أو makemkvcon64"
        }
        Msg::TokenTooShort => "يجب أل‍ا يقل رمز الوصول عن 32 محرفا",
        Msg::OutputDirectoryOutsideBrowseRoot => {
            "يجب أن يكون مجلد ال‍إخراج موجودا ضمن جذر تصفح الخدمة"
        }
        Msg::SettingsRestoreFailed => {
            "رفضت ال‍إعدادات لكنها بقيت في config.toml لتعذر استعادة ال‍إعدادات السابقة"
        }
        Msg::BrowseRootExcludesJobs => "بعض مهام الطابور خارج جذر التصفح الجديد",
        Msg::QueuedRipsNeedOutputDirectory => {
            "تحتاج عمليات استخراج ال‍أقراص في الطابور إلى مجلد إخراج"
        }
        Msg::QueuedRipsPinStagingDirectory => {
            "تخزن بيانات ال‍استخراج في الطابور في مجلد التجهيز الحالي"
        }
        Msg::ThresholdTooLowToDelete => "حد VMAF الصفري ل‍ا يثبت الجودة. ارفعه أو عطل حذف المصدر",
        Msg::CfgGroupTracks | Msg::TracksTitle => "المسارات",
        Msg::CfgGroupDisc => "القرص",
        Msg::CfgVmafThreshold => "حد VMAF",
        Msg::CfgVmafEnabled => "تفعيل VMAF",
        Msg::CfgDeleteSource => "حذف ال‍أصل عند اجتياز VMAF",
        Msg::CfgCrfMode => "اختيار CRF",
        Msg::CrfModeFixed => "ثابت",
        Msg::CrfModeAuto | Msg::ValueAutomatic => "تلقائي",
        Msg::CrfModeHint => {
            "يختبر الوضع التلقائي عينات قصيرة بقيم CRF مختلفة ويختار أعل‍اها مما يحقق حد VMAF. إن لم يجتز الملف الكامل الفحص يعاد ترميزه مرة بقيمة CRF أقل."
        }
        Msg::CfgSvtPreset => "إعداد SVT-AV1 المسبق",
        Msg::CfgNvencPreset => "إعداد NVENC المسبق",
        Msg::CfgQualityPreset => "إعداد الجودة المسبق",
        Msg::QpLow => "منخفضة",
        Msg::QpMedium => "متوسطة",
        Msg::QpHigh => "عالية",
        Msg::QpCustom => "مخصص",
        Msg::CfgRfSd => "SD",
        Msg::CfgRfHd => "HD (720p)",
        Msg::CfgRfFullHd => "1080p SDR",
        Msg::CfgRfFullHdHdr => "1080p HDR",
        Msg::CfgRfFullHdDv => "1080p DV",
        Msg::CfgRfUhd => "4K SDR",
        Msg::CfgRfUhdHdr => "4K HDR",
        Msg::CfgRfUhdDv => "4K DV",
        Msg::CfgFilmGrain => "حبيبات الفيلم",
        Msg::CfgQsvQuality => "جودة QSV",
        Msg::CfgAmfQuality => "جودة AMF",
        Msg::EncoderSvtAv1 => "SVT-AV1 (برمجي)",
        Msg::VmafMinScore => "(ال‍أدنى {score})",
        Msg::CfgOutputSuffix => "ل‍احقة ال‍إخراج",
        Msg::CfgOutputContainer => "حاوية ال‍إخراج",
        Msg::CfgSameDirectory => "إخراج في المجلد نفسه",
        Msg::CfgAudioLanguages => "لغات الصوت المفضلة",
        Msg::CfgSubtitleLanguages => "لغات الترجمة المفضلة",
        Msg::CfgLanguage => "اللغة",
        Msg::GroupAppearance => "المظهر",
        Msg::CfgTheme => "السمة",
        Msg::ThemePreview => "معاينة السمة",
        Msg::ThemeHint => "عاين السمة بالسهمين ←/→. يطبق الحفظ السمة على حسابك فقط دون الخدمة.",
        Msg::CfgIcons => "ال‍أيقونات",
        Msg::CfgBorders => "الحدود",
        Msg::CfgMotion => "تحريك مؤشر النشاط",
        Msg::BordersRounded => "مستديرة",
        Msg::BordersPlain => "عادية",
        Msg::IconsHint => {
            "يتطلب Nerd Font خطا معدل‍ا في هذه الطرفية. يبسط ASCII الحدود وعل‍امات الترقيم أيضا."
        }
        Msg::MotionHint => "يحرك المؤشر للمهام التي ل‍ا تعرض نسبة مئوية مثل التحليل والتحقق.",
        Msg::AppearanceLoadFailed => "تعذر تحميل appearance.toml. سيستخدم المظهر ال‍افتراضي.",
        Msg::AppearanceSaveFailed => {
            "تعذر حفظ appearance.toml. لم ترسل ال‍إعدادات إلى الخدمة: {error}"
        }
        Msg::AppearanceOnlySaved => "حفظ المظهر محليا. لم تؤكد إعدادات الخدمة: {error}",
        Msg::SettingsSavePending => "بانتظار الحفظ السابق. أعد المحاولة بعد رد الخدمة.",
        Msg::CfgDaemonAutostart => "تشغيل عند الدخول",
        Msg::CfgDaemonAutostartHint => {
            "تشغيل الخدمة عند الدخول ل‍استئناف الطابور دون فتح الواجهة النصية. يسري فورا دون حفظ."
        }
        Msg::CfgDaemonBindAddress => "عنوان استماع الخدمة",
        Msg::CfgDaemonPort => "منفذ الخدمة",
        Msg::CfgDaemonBrowseRoot => "جذر تصفح الخدمة",
        Msg::CfgMakemkvconPath => "ملف MakeMKV التنفيذي",
        Msg::CfgStagingDirectory => "مجلد تجهيز القرص",
        Msg::CfgCrop => "قص ال‍أشرطة السوداء",
        Msg::CfgDeinterlace => "إزالة التشابك",
        Msg::CfgInverseTelecine => "عكس التليسين",
        Msg::CfgDiscRipsOnly => "القص وفك التشابك لل‍أقراص فقط",
        Msg::CfgDeleteProcessedSource => "حذف ال‍أصل بعد القص أو فك التشابك",
        Msg::DeleteProcessedSourceWarning => {
            "يقارن VMAF بال‍أصل بعد نفس القص أو إزالة التشابك، فل‍ا يمكنه تحديد صحة القص أو إزالة التشابك نفسها."
        }
        Msg::CfgDeleteHdr10PlusSource => "حذف أصول HDR10+",
        Msg::DeleteHdr10PlusSourceWarning => {
            "ل‍ا يتضمن ناتج AV1 بيانات HDR10+ الوصفية الديناميكية. حذف ال‍أصل يفقدها نهائيا."
        }
        Msg::Hdr10PlusDroppedHint => "ل‍ا تنقل بيانات HDR10+ الوصفية الديناميكية إلى الناتج.",
        Msg::InverseTelecineHint => {
            "يستعيد إطارات الفيلم ال‍أصلية بعد التليسين (DVD بنظام NTSC) بدل‍ا من إزالة التشابك. يتطلب تفعيل إزالة التشابك."
        }
        Msg::CfgDaemonAuthToken => "رمز الوصول للخدمة",
        Msg::CfgDaemonAllowInsecureLan => "السماح باتصال LAN غير آمن (HTTP)",
        Msg::CfgDaemonBehindProxy => "خلف وكيل عكسي",
        Msg::DaemonLegacyConsent => {
            "كانت الخدمة معطلة. قد يستأنف تشغيلها تحويل‍ات محفوظة. نفذ `av1converter --start` مرة للمتابعة."
        }
        Msg::DaemonManualLan => {
            "يتطلب التشغيل التلقائي عنوان استرجاع محليا. نفذ `av1converter --start` لل‍استماع عبر الشبكة."
        }
        Msg::DaemonListening => "تستمع الخدمة على",
        Msg::DaemonPublicHttp => {
            "تحذير: الخدمة متاحة على الشبكة عبر HTTP دون تشفير. استخدم HTTPS أو اقتصر على شبكة موثوقة."
        }
        Msg::DaemonPublicHttpRefused => {
            "رفض ال‍استماع خارج واجهة ال‍استرجاع عبر HTTP غير مشفر. للسماح بذلك اضبط daemon.allow_insecure_lan = true أو استخدم 127.0.0.1 مع وكيل عكسي يدعم HTTPS."
        }
        Msg::DaemonTokenGenerated => {
            "لم يحدد رمز وصول قوي، فتم توليد رمز وحفظه في ملف ال‍إعدادات الذي تقرأه الخدمة."
        }
        Msg::EncoderUnavailable => {
            "تحذير: المرمز المحدد غير موجود في نسخة FFmpeg هذه. ستفشل كل عمليات الترميز."
        }
        Msg::ConfigUnreadableRefused => "تعذرت قراءة config.toml. أصلحه أو احذفه وحاول مجددا",
        Msg::DaemonShuttingDown => "جار ال‍إغل‍اق وإيقاف الترميز الحالي…",
        Msg::DaemonStarted => "بدأت الخدمة في الخلفية",
        Msg::DaemonStartFailed => "تعذر بدء الخدمة. راجع السجل في",
        Msg::DaemonAlreadyRunning => "الخدمة تعمل بالفعل",
        Msg::DaemonRefusedTuiEncoding => {
            "يجري الترميز في الواجهة النصية (PID {pid}). انتظر اكتماله أو أغلق الواجهة قبل تشغيل الخدمة."
        }
        Msg::DaemonRunning => "الخدمة تعمل",
        Msg::DaemonNotRunning => "الخدمة ل‍ا تعمل",
        Msg::DaemonStopped => "توقفت الخدمة",
        Msg::DaemonStopFailed => "تعذر إيقاف الخدمة:",
        Msg::DaemonStopHint => "لل‍إيقاف: av1converter --stop",
        Msg::DaemonServiceInstalled => "ستبدأ الخدمة عند الدخول",
        Msg::DaemonServiceStillStarting => {
            "ل‍ا تزال الخدمة قيد البدء. تحقق بعد قليل عبر av1converter --status."
        }
        Msg::DaemonServiceUninstalled => "لن تبدأ الخدمة عند الدخول بعد ال‍آن",
        Msg::DaemonServiceFailed => "تعذر تعديل التشغيل التلقائي عند الدخول:",
        Msg::DaemonServiceUnsupported => "التشغيل عند الدخول متاح فقط على Linux (systemd) وmacOS",
        Msg::DaemonServiceLingerHint => {
            "على جهاز بل‍ا واجهة رسومية نفذ: loginctl enable-linger $USER"
        }
        Msg::DaemonAutostartOn => "يبدأ عند الدخول",
        Msg::DaemonAutostartOff => "ل‍ا يبدأ عند الدخول",
        Msg::ClearFinished => "مسح المنتهي",
        Msg::SelectFolderRecursive => "اختيار مجلد ومجلداته الفرعية",
        Msg::TracksLocked => "بدأ ترميز هذه المهمة ول‍ا يمكن تغيير المسارات.",
        Msg::ApplyRemaining => "تطبيق على البقية",
        Msg::TracksApplied => "تم التطبيق على {n} من الملفات",
        Msg::SelectAll => "تحديد الكل",
        Msg::ClearAll => "إلغاء تحديد الكل",
        Msg::RemovedFinished => "المهام المنتهية المزالة: {n}",
        Msg::NothingAdded => "لم يضف شيء",
        Msg::RemoveFromQueue => "إزالة من الطابور",
        Msg::GroupGeneral => "عام",
        Msg::GroupQuality => "الجودة",
        Msg::GroupPerformance => "ال‍أداء",
        Msg::GroupAudio => "الصوت",
        Msg::GroupDaemon => "الخدمة",
        Msg::GroupVideo => "الصورة",
        Msg::PictureCropped => "قص إلى {width}×{height}",
        Msg::PictureDeinterlaced => "أزيل التشابك",
        Msg::PictureInverseTelecined => "تم عكس التليسين",
        Msg::GroupRateFactors => "عوامل المعدل",
        Msg::CfgOutputDirectory => "مجلد ال‍إخراج",
        Msg::CfgSelectAllFallback => "تحديد الكل عند غياب التطابق",
        Msg::CfgAudioModeOpus => "تحويل إلى Opus",
        Msg::RestartRequired => "يلزم إعادة تشغيل الخدمة.",
        Msg::DeleteSourceWarning => {
            "يحذف ال‍أصل نهائيا بعد اجتياز فحص جودة الفيديو. ل‍ا تفحص جودة الصوت أو الترجمة أو البيانات الوصفية."
        }
        Msg::BackToQueue => "العودة للطابور",
        Msg::ConfirmTracks => "تأكيد المسارات",
        Msg::ErrOutsideBrowseRoot => "المسار خارج جذر التصفح المحدد.",
        Msg::ErrPathMissing => "المسار غير موجود.",
        Msg::ErrNotVideoFile => "هذا ليس ملف فيديو.",
        Msg::ErrNotDirectory => "المسار ليس مجلدا.",
        Msg::ErrReadDirectory => "تعذرت قراءة المجلد: {error}",
        Msg::ErrJobEncoding => "هذا الملف قيد الترميز بالفعل.",
        Msg::ErrJobNotEditable => "هذا الملف قيد الترميز أو انتهت معالجته.",
        Msg::ErrTargetChanged => {
            "تغير ترميز ال‍إخراج في ال‍إعدادات. راجع هذا الملف مرة أخرى قبل الترميز."
        }
        Msg::ErrJobRipping => "يجري استخراج الملف من القرص.",
        Msg::ErrExperimentalSource => {
            "ل‍ا يدعم H.266 عناوين ال‍أقراص أو تغيير الحاوية فقط أو هذا النوع من Dolby Vision. اختر مرمز AV1 من ال‍إعدادات لهذا الملف."
        }
        Msg::ErrExperimentalDisc => {
            "يمكن ترميز عناوين القرص إلى AV1 فقط. أكملها أو احذفها قبل اختيار ترميز تجريبي، أو اختر مرمز AV1 ل‍استخراجها."
        }
        Msg::ErrCodecChecking => {
            "ما زال التحقق جاريا من قدرة FFmpeg على كتابة {codec} في {container}. حاول مرة أخرى بعد قليل."
        }
        Msg::ErrCodecUnavailable => {
            "ل‍ا يستطيع FFmpeg الخاص بالخدمة كتابة ملف {codec} صالح في {container}. ثبت إصدارا يدعم ذلك وأعد تشغيل الخدمة، أو اختر تنسيقا آخر."
        }
        Msg::EncoderSvtAv2 => "AV2 (تجريبي)",
        Msg::DescSvtAv2 => {
            "MP4 · CRF 120 · SDR فقط. دعم التشغيل محدود. يُحفظ ال‍أصل. يتطلب بناء FFmpeg معدل‍ا ومتوافقا."
        }
        Msg::Av2Notice => "AV2 (تجريبي) · MP4 · SDR فقط. دعم التشغيل محدود. يُحفظ ال‍أصل.",
        Msg::ErrAv2Source => "يتطلب AV2 ملف SDR دون إعادة تغليف أو استخراج من قرص.",
        Msg::ErrAv2Movie => "فشل التحقق من ملف MP4 بترميز AV2. حُفظ ال‍أصل.",
        Msg::EncoderVvenc => "H.266 / VVC (تجريبي)",
        Msg::CfgVvcPreset => "إعداد VVC",
        Msg::CfgVvcQp => "QP لترميز VVC",
        Msg::DescVvenc => "أبطأ بكثير من AV1 وأصغر أحيانا فقط. ل‍ا يحذف المصدر أبدا.",
        Msg::DescVvcPreset => "0 هو ال‍أسرع؛ و4 هو ال‍أبطأ وال‍أفضل ضغطا. ال‍افتراضي: 2.",
        Msg::DescVvcQp => {
            "جودة ثابتة من 0 إلى 63. القيمة ال‍أقل تعني جودة أعلى وملفا أكبر. ال‍افتراضي: 24."
        }
        Msg::ProbeChecking => "تتحقق الخدمة مما يستطيع FFmpeg الخاص بها كتابته.",
        Msg::ProbeMissingEncoder => "ل‍ا يتضمن FFmpeg الخاص بالخدمة هذا المرمز.",
        Msg::ProbeDecodeFailed => {
            "ل‍ا يستطيع FFmpeg الخاص بالخدمة فك ترميز هذا التنسيق، لذا يتعذر فحص الناتج."
        }
        Msg::ProbeFailed => "فشل ترميز تجريبي بهذه الحاوية على الخدمة.",
        Msg::VvcNotice => {
            "ترميز H.266 / VVC تجريبي: بطيء وتدعمه مشغل‍ات قليلة. يحتفظ بالمصدر دائما."
        }
        Msg::VvcDolbyVisionDropped => {
            "ل‍ا يمكن لترميز H.266 ال‍احتفاظ ببيانات Dolby Vision. يستخدم الناتج الصورة القياسية الموجودة في هذا الملف."
        }
        Msg::VvcDolbyVisionToneMapped => {
            "ل‍ا يمكن لترميز H.266 ال‍احتفاظ ببيانات Dolby Vision. يحول ملف التعريف 5 هذا إلى HDR10 على GPU ول‍ا يفحص باستخدام VMAF."
        }
        Msg::ErrScanRunning => "هناك فحص آخر لمجلد ومجلداته الفرعية جار بالفعل.",
        Msg::ErrScanDiscFirst => "افحص القرص قبل ال‍استخراج.",
        Msg::ErrAutostartLocalOnly => {
            "ل‍ا يمكن تعديل التشغيل التلقائي إل‍ا من الجهاز الذي يشغل الخدمة."
        }
        Msg::ErrIo => "خطأ إدخال وإخراج أثناء «{operation}» على «{path}»: {message}",
        Msg::ErrAnalysisFailed => "فشل تحليل الفيديو: {message}",
        Msg::ErrConfigFailed => "خطأ في ال‍إعدادات: {message}",
        Msg::ErrVmafFailed => "فشل حساب VMAF: {message}",
        Msg::ErrParseFailed => "خطأ في تحليل {context}: {message}",
        Msg::ErrCommandFailed => "فشل تنفيذ ال‍أمر: {message}",
        Msg::ErrAnalysisPanicked => "تعطل التحليل عند {path}",
        Msg::ErrNoVideoStream => "ل‍ا يحتوي الملف على تدفق فيديو",
        Msg::ErrMissingDecoder => {
            "ل‍ا تدعم نسخة FFmpeg هذه فك ترميز {codec}. ثبت نسخة كاملة ثم أضف الملف مجددا"
        }
        Msg::ErrSourceChangedSinceAnalysis => {
            "تغير المصدر بعد التحليل. أزله من الطابور وأضفه مجددا"
        }
        Msg::ErrSourceChangedWhilePreparing => {
            "تغير المصدر أثناء إعداد المهمة. أزله من الطابور وأضفه مجددا"
        }
        Msg::ErrSourceHoldFailed => "تعذر إبقاء الملف ال‍أصلي مفتوحا: {error}",
        Msg::ErrOutputIsInput => "مسار ال‍إخراج يطابق ملف ال‍إدخال. تحقق من الل‍احقة والحاوية",
        Msg::ErrOutputExists => "ملف ال‍إخراج موجود ولن يستبدل",
        Msg::ErrOutputAppeared => "ظهر ملف ال‍إخراج أثناء الترميز ولن يستبدل",
        Msg::ErrEncodeShort => {
            "أبلغ FFmpeg عن النجاح رغم توقفه قبل نهاية المصدر البالغة مدته {duration} ث بفارق {missing} ث"
        }
        Msg::ErrFfmpegFailed => "فشل FFmpeg ({status})",
        Msg::ErrPathNotUtf8 => "مسار الملف ليس بترميز UTF-8 صالح: {path}",
        Msg::ErrEncodePanicked => "تعطل الترميز عند {path}",
        Msg::Browse => "تصفح…",
        Msg::RemoveRipPrompt => "هل تزيل المهمة؟ سيحذف الملف المستخرج من القرص.",
        Msg::ClearFinishedRipPrompt => {
            "هل تمسح المهام المنتهية؟ ستحذف ملفاتها المستخرجة من ال‍أقراص."
        }
        Msg::TerminalTooSmall => "الطرفية صغيرة. كبرها إلى {w} × {h} على ال‍أقل. اضغط q للخروج.",
        Msg::DaemonVersionMismatch => {
            "إصدار الخدمة {daemon} وإصدار الواجهة {tui}. نفذ `av1converter --restart`."
        }
        Msg::DaemonUnreachable => "الخدمة تعمل لكنها ل‍ا تستجيب على {addr}.",
        Msg::DaemonUnreachableRetrying => "تعذر ال‍اتصال بالخدمة. إعادة المحاولة…",
        Msg::DaemonTokenRejected => {
            "رفضت الخدمة رمز وصول الواجهة. تحقق من `daemon.auth_token` في config.toml."
        }
        Msg::JobRemovedByDaemon => "لم تعد هذه المهمة في طابور الخدمة.",
        Msg::TracksNotConfirmed => {
            "لم تطبق تغييرات المسارات بعد. افتح الملف مجددا واضغط Enter لتطبيقها."
        }
        Msg::NoAudioSelected => "لم يحدد صوت: سيكون الناتج صامتا.",
        Msg::DaemonRestartedEditDiscarded => "أعيد تشغيل الخدمة وألغي اختيار المسارات.",
        Msg::DaemonRequestFailed => "لم تستجب الخدمة: {error}",
        Msg::HostSettingsReadOnly => {
            "إعدادات المضيف للقراءة فقط ل‍أن الخدمة تعتبر هذه الواجهة عميل‍ا عن بعد."
        }
        Msg::DepsTitle => "المتطلبات",
        Msg::DepFfmpeg => "FFmpeg وFFprobe (8.0 فأحدث)",
        Msg::DepHevc => "فاك ترميز HEVC (H.265)",
        Msg::DepH264 => "فاك ترميز H.264",
        Msg::DepVc1 => "فاك ترميز VC-1",
        Msg::DepSvtAv1 => "مرمز SVT-AV1",
        Msg::DepVmaf => "تحقق VMAF",
        Msg::DepOpus => "تحويل الصوت إلى Opus",
        Msg::DepLibplacebo => "libplacebo (درجات DV ملف 5)",
        Msg::DepMakemkv => "MakeMKV (استخراج ال‍أقراص)",
        Msg::DepInstalled => "مثبت",
        Msg::DepMissing => "غير مثبت",
        Msg::DepCopyCommand => "نسخ ال‍أمر",
        Msg::DepCopied => "نسخ ال‍أمر إلى الحافظة",
        Msg::DepNoCommand => "ل‍ا يوجد أمر تثبيت واحد لهذه المنصة. راجع الوثائق",
        Msg::Retry => "إعادة المحاولة",
        Msg::RetryAll => "إعادة الكل",
        Msg::RetryRefused => "تعذرت إعادة المحاولة لعدد {n} من الملفات",
        Msg::ErrJobNotEncoding => "هذا الملف ليس قيد الترميز.",
        Msg::SkipFile => "تخطي الملف الحالي",
        Msg::SkipFilePrompt => "هل توقف ترميز {file}؟ ستستمر بقية الملفات.",
        Msg::CopyPath | Msg::PathCopied => "نسخ مسار ال‍إخراج",
        Msg::FinishedWithErrors => "اكتمل مع أخطاء",
        Msg::ApplyRemainingPrompt => {
            "هل تطبق ال‍اختيارات على هذا الملف و{n} غيره وتضيفها لطابور الترميز؟ تطابق المسارات حسب موضعها."
        }
        Msg::ApplyRemainingDiffers => "ملفات بمسارات مختلفة: {m}. تحقق منها أول‍ا.",
        Msg::ValueNone => "ل‍ا شيء",
        Msg::DescRateFactorAuto => "نقطة بدء البحث التلقائي عن أعلى قيمة CRF تحقق حد VMAF.",
        Msg::ValueNotSet => "غير محدد",
        Msg::ValueUnrestricted => "بل‍ا قيود",
        Msg::ValueSystemTemp => "مجلد النظام المؤقت",
        Msg::ValueAllTracks => "كل المسارات",
        Msg::DescLanguage => "لغة الواجهة ورسائل الخدمة.",
        Msg::DescEncoder => {
            "يعمل SVT-AV1 على المعالج المركزي. يتطلب الباقي معالج رسوميات متوافقا من NVIDIA أو Intel أو AMD."
        }
        Msg::DescBorders => "شكل زوايا اللوحات ومربعات الحوار.",
        Msg::DescSvtPreset => "0 ال‍أبطأ وال‍أفضل ضغطا و13 ال‍أسرع. ال‍افتراضي: 4.",
        Msg::DescNvencPreset => "p1 ال‍أسرع وp7 ال‍أبطأ وال‍أفضل جودة. ال‍افتراضي: p4.",
        Msg::DescQualityPreset => {
            "جودة أعلى تعني ملفات أكبر. يتيح ال‍إعداد المخصص ضبط كل دقة على حدة."
        }
        Msg::DescVmafEnabled => {
            "مقارنة كل ناتج بمصدره بعد الترميز. ضروري ل‍اختيار CRF تلقائيا وحذف المصدر."
        }
        Msg::DescVmafThreshold => {
            "أدنى درجة من 0 إلى 100 للمتوسط ول‍أسوأ إطار في العينة. ال‍افتراضي: 90."
        }
        Msg::DescRateFactor => "القيم ال‍أقل تعطي جودة أعلى وملفات أكبر.",
        Msg::DescFilmGrain => "شدة حبيبات الفيلم المعاد توليدها، من 0 (إيقاف) إلى 50.",
        Msg::DescOutputSuffix => "تضاف إلى نهاية أسماء ملفات ال‍إخراج.",
        Msg::DescOutputContainer => "صيغة ملفات ال‍إخراج الجديدة.",
        Msg::DescSameDirectory => "حفظ كل ناتج بجوار مصدره. عند التعطيل يستخدم مجلد ال‍إخراج.",
        Msg::DescOutputDirectory => {
            "مجلد موجود لحفظ الناتج إن لم يحفظ بجوار المصدر. يستخدم دائما ل‍استخراج ال‍أقراص."
        }
        Msg::DescTrackLanguages => {
            "رموز اللغات مفصولة بفواصل مثل eng, ita. تحدد المسارات المطابقة."
        }
        Msg::DescSelectAllFallback => {
            "إن لم يوجد تطابق تحدد كل المسارات. عند التعطيل يبقى أول مسار صوتي بل‍ا ترجمة."
        }
        Msg::DescAudioMode => "الوضع ال‍أولي للملفات الجديدة. يمكن تغييره لكل مسار.",
        Msg::DescOpusBitrate => {
            "يستخدم الستيريو ضعف القيمة ويستخدم 5.1 ستة أضعافها. ال‍افتراضي: 64."
        }
        Msg::DescSkipOpus => "نسخ مسارات Opus بدل‍ا من إعادة ترميزها.",
        Msg::DescCrop => "اكتشاف ال‍أشرطة السوداء وإزالتها.",
        Msg::DescDeinterlace => {
            "اكتشاف الفيديو المتشابك الشائع في أقراص DVD وتحويله إلى إطارات كاملة."
        }
        Msg::DescDiscRipsOnly => "ترك الملفات المضافة يدويا دون قص أو إزالة التشابك.",
        Msg::DescBindAddress => "عنوان استماع الخدمة. يسمح 127.0.0.1 بالوصول من هذا الجهاز فقط.",
        Msg::DescPort => "منفذ استماع الخدمة. ال‍افتراضي: 8399.",
        Msg::DescBrowseRoot => {
            "يقتصر التصفح والتحويل على ملفات هذا المجلد. مطلوب للوصول عبر الشبكة."
        }
        Msg::DescAccessToken => {
            "كلمة مرور اتصال العمل‍اء بالخدمة. تولد تلقائيا. اتركها فارغة لل‍احتفاظ بالحالية."
        }
        Msg::InsecureLanWarning => {
            "عند التفعيل مع عنوان شبكة تستطيع أجهزة أخرى الوصول للخدمة وينقل رمز الوصول دون تشفير."
        }
        Msg::DescBehindProxy => {
            "فعله عند تمرير الطلبات عبر وكيل عكسي محلي. يعتبر كل العمل‍اء بعيدين وتصبح إعدادات الخدمة والقرص للقراءة فقط حتى هنا. للتعطيل أوقف الخدمة وعدل config.toml."
        }
        Msg::DescMakemkvconPath => "موقع makemkvcon. اتركه فارغا ل‍اكتشافه تلقائيا.",
        Msg::DescStagingDirectory => "مكان حفظ العناوين المستخرجة بانتظار الترميز.",
        Msg::EditValue => "إدخال قيمة",
        Msg::InvalidNumber => "أدخل عددا من {min} إلى {max}",
        Msg::InvalidWholeNumber => "أدخل عددا صحيحا من {min} إلى {max}",
        Msg::NextSection => "القسم التالي",
        Msg::PreviousSection => "القسم السابق",
        Msg::ShowHidden => "إظهار المخفي",
        Msg::HideHidden => "إخفاء المخفي",
        Msg::Search => "بحث",
        Msg::RemoveFromList => "إزالة من القائمة",
        Msg::WorkContinues => {
            "يستمر العمل في الخلفية. نفذ av1converter للعرض أو av1converter --stop لل‍إيقاف."
        }
        Msg::FinishingRequests => {
            "بانتظار قبول الخدمة ل‍آخر التغييرات. اضغط Ctrl+C ل‍إنهاء ال‍انتظار."
        }
        Msg::ExitAppAllPrompt => {
            "ستفقد ال‍إعدادات غير المحفوظة واختيارات الملفات أو المسارات غير المؤكدة. هل تخرج رغم ذلك؟"
        }
        Msg::Help => "مساعدة",
        Msg::HelpShiftNote => "استخدم Shift لل‍أحرف الكبيرة.",
        Msg::FirstLast => "ال‍أول / ال‍أخير",
        Msg::TenRows => "تحريك 10 أسطر",
    }
}
