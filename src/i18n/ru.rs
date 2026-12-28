use super::Msg;

#[allow(clippy::too_many_lines)]
pub(super) fn t(msg: Msg) -> &'static str {
    match msg {
        Msg::Navigate => "Навигация",
        Msg::MoveUp => "Вверх",
        Msg::Select => "Выбрать",
        Msg::Proceed => "Далее",
        Msg::Back => "Назад",
        Msg::Toggle => "Переключить",
        Msg::Quit => "Выйти",
        Msg::Continue => "Продолжить",
        Msg::Cancel => "Отмена",
        Msg::Confirm => "Подтвердить",
        Msg::NewConversion => "Новая конвертация",
        Msg::Adjust => "Изменить",
        Msg::EditText => "Править текст",
        Msg::Save => "Сохранить",
        Msg::SwitchPanel => "Смена панели",
        Msg::SwitchMode => "Смена режима",
        Msg::AllAudio => "Всё аудио",
        Msg::AllSubs => "Все субтитры",
        Msg::CopyTracks => "Копировать",
        Msg::ToOpus => "В Opus",
        Msg::AllOpus => "Всё в Opus",
        Msg::AddToQueue => "В очередь",
        Msg::AlreadyOpus => "уже в Opus",
        Msg::SubtitleNotIncluded => "не включено: контейнер не поддерживает",
        Msg::OpusUnavailable => "нет libopus",
        Msg::AudioMode | Msg::AudioTracks => "Аудиодорожки",
        Msg::OpusBitratePerChannel => "Opus, кбит/с на канал",
        Msg::SkipAlreadyOpus => "Пропускать дорожки Opus",
        Msg::OpenFolderAction | Msg::HomeOpenFolder => "Открыть папку",
        Msg::SelectThisFolder => "Выбрать эту папку",
        Msg::SelectCurrentFolder => "Выбрать текущую папку",
        Msg::SwitchFile => "Сменить файл",
        Msg::Cancelling => "Отмена…",
        Msg::MenuTitle => "Меню",
        Msg::AppTitle => "Конвертер видео в AV1",
        Msg::Connected => "Подключено",
        Msg::Disconnected => "Нет связи",
        Msg::QueueEmpty => "Очередь пуста",
        Msg::SelectedFile => "Выбранный файл",
        Msg::Session => "Сеанс",
        Msg::DiscActivity => "Идёт работа с диском",
        Msg::VerificationFailed => "Проверка не пройдена",
        Msg::HomeOpenFile => "Открыть видеофайл",
        Msg::HomeOpenFolderRecursive => "Открыть папку с подпапками",
        Msg::HomeRipDisc => "Извлечь DVD / Blu-ray",
        Msg::DiscSelectDrive => "Выбор привода",
        Msg::DiscSelectTitles => "Выбор записей",
        Msg::DiscNothingSelected => "Перед извлечением отметьте запись пробелом.",
        Msg::DiscOpenFolder => "Открыть папку диска…",
        Msg::DiscSelectFolder => "Выбор папки диска",
        Msg::DiscScanThisFolder => "Сканировать этот диск",
        Msg::DiscScanThisImage => "Сканировать образ",
        Msg::DiscScanning => "Сканирование диска…",
        Msg::DiscDiscovering => "Поиск оптических приводов…",
        Msg::DiscNoTitles => "На диске нет записей",
        Msg::DiscRipAction => "Извлечь",
        Msg::DiscChapterCount => "Глав: {n}",
        Msg::StatusRipping => "Извлечение",
        Msg::DiscNotInstalled => {
            "MakeMKV не найден. Установите его с makemkv.com или задайте makemkvcon_path в разделе [disc] файла config.toml."
        }
        Msg::DiscNoDrive => "Оптический привод не найден",
        Msg::DiscDriveEmpty => "Привод пуст. Вставьте диск и повторите попытку.",
        Msg::DiscPermissionDenied => {
            "Нет прав для доступа к приводу. В Linux добавьте пользователя в группу cdrom."
        }
        Msg::DiscKeyExpired => {
            "Срок действия ключа Blu-ray в MakeMKV истёк. Обновите его в MakeMKV. Это не ошибка конвертера. DVD работают как прежде."
        }
        Msg::DiscUnreadable => {
            "Не удалось прочитать диск. Возможно, он повреждён, не поддерживается или извлечён."
        }
        Msg::DiscInsufficientSpace => "В рабочей папке не хватает места для этой записи",
        Msg::DiscChanged => "Диск в приводе сменился. Просканируйте его заново.",
        Msg::DiscNoDestination => {
            "Перед извлечением задайте папку вывода в настройках. В рабочую папку записывать результат нельзя."
        }
        Msg::DiscNotADiscFolder => {
            "Это не копия диска. Выберите папку с VIDEO_TS или BDMV либо образ ISO."
        }
        Msg::DiscFailedPrefix => "Сообщение MakeMKV",
        Msg::Configuration => "Настройка",
        Msg::EncoderLabel => "Кодировщик",
        Msg::VmafDisabled => "Проверка качества VMAF отключена",
        Msg::VmafEnabledOpen => "Проверка качества VMAF включена (порог: ",
        Msg::DepsNotAvailable => "Не хватает зависимостей",
        Msg::CurrentDirectory => "Текущая папка",
        Msg::SelectVideoFile => "Выбор видеофайла",
        Msg::SelectFolder => "Выбор папки",
        Msg::SelectedCount => "Выбрано: {n}",
        Msg::NoVideoFiles => "В папке нет видеофайлов",
        Msg::ScanningFiles => "Поиск файлов…",
        Msg::ConfirmSelection => "Проверка выбора",
        Msg::Files => "Файлы",
        Msg::FilesSelectedCount => "Выбрано файлов: {n}",
        Msg::FileLabel => "Файл",
        Msg::ResolutionLabel => "Разрешение",
        Msg::TypeLabel => "Тип",
        Msg::ModeLabel => "Режим",
        Msg::OutputFileLabel => "Выходной файл",
        Msg::RemuxOnly => "Только смена контейнера (копия видео)",
        Msg::EncodeVideo => "Кодировать видео (AV1)",
        Msg::VideoInfo => "О видео",
        Msg::ScrollDetails => "Листать сведения",
        Msg::DiscOperationRunning => "Уже идёт работа с диском",
        Msg::DetectingEncoder => "Поиск кодировщика AV1…",
        Msg::SubtitleTracks => "Субтитры",
        Msg::SpaceToToggle => "Пробел — выбор",
        Msg::ForcedTag => "Принудительные",
        Msg::Unknown => "Неизвестно",
        Msg::DvDialogTitle => "Исходник Dolby Vision",
        Msg::DvDialogPrompt => "В файле есть Dolby Vision. Как его конвертировать?",
        Msg::DvOptionKeep => "AV1 с Dolby Vision (профиль 10)",
        Msg::DvOptionKeepDesc => "Сохранить динамические метаданные в AV1",
        Msg::DvOptionHdr10 => "AV1 с настоящим HDR10",
        Msg::DvOptionHdr10Desc => "Убрать слой DV, сохранить статические данные HDR10",
        Msg::DvP5Warning => {
            "В профиле 5 нет базового слоя HDR10. Для DV нужен совместимый плеер. Для HDR10 тона преобразует GPU (Vulkan)."
        }
        Msg::DvRecommended => "рекомендуется",
        Msg::DvRequiresSvt => "Для передачи Dolby Vision нужен SVT-AV1",
        Msg::DvModeHelp => "Режим DV",
        Msg::DvKeptTag => "сохранено",
        Msg::DvConvertedTag => "в HDR10",
        Msg::UseRecommended => "По рекомендации",
        Msg::AnalyzingFilesTitle => "Анализ файлов…",
        Msg::Encoding => "Кодирование",
        Msg::ConversionQueue => "Очередь конвертации",
        Msg::Waiting => "Ожидание…",
        Msg::Complete => "Готово!",
        Msg::StatusAnalyzing => "Анализ…",
        Msg::StatusConfiguring => "Выбор дорожек",
        Msg::StatusReady => "Готово к запуску",
        Msg::StatusVerifying => "Проверка качества…",
        Msg::StatusSearching => "Подбор CRF…",
        Msg::StatusDone => "Готово",
        Msg::Elapsed => "Прошло",
        Msg::Eta => "Осталось",
        Msg::Cancelled => "Отменено",
        Msg::Error => "Ошибка",
        Msg::ConversionComplete => "Конвертация завершена!",
        Msg::Success => "Успешно",
        Msg::QualityWarning => "Предупреждение о качестве",
        Msg::SourceLabel => "Исходник",
        Msg::OutputLabel | Msg::GroupOutput => "Вывод",
        Msg::ReductionLabel => "Сокращение",
        Msg::SizeIncrease => "Рост размера",
        Msg::SourceFileDeleted => "Исходный файл удалён",
        Msg::SourceKept => "Исходник сохранён",
        Msg::KeepDvConverted => "Dolby Vision преобразован в HDR10",
        Msg::KeepAudioTranscoded => "звук перекодирован, а VMAF его не проверяет",
        Msg::KeepSubtitleChanged => "выбранные субтитры преобразованы или исключены",
        Msg::KeepDvProfile7 => "слой улучшения Dolby Vision профиля 7 не перенесён",
        Msg::KeepChromaOrBitDepth => {
            "при кодировании в 4:2:0 10 бит возможна потеря цветового разрешения или глубины цвета"
        }
        Msg::KeepStreamsUnchecked => "не удалось проверить исходные потоки",
        Msg::KeepExtraStreams => "в результате нет части исходных потоков видео или данных",
        Msg::KeepAttachments => "обложка или вложения не перенесены",
        Msg::KeepCancelled => "запрошена отмена",
        Msg::KeepOutputChanged => "выходной файл изменился до удаления исходника",
        Msg::KeepFlushFailed => "не удалось завершить запись результата на диск",
        Msg::KeepSymlink => "исходник является символьной ссылкой",
        Msg::KeepSourceChanged => "исходник изменился во время работы",
        Msg::KeepDeleteFailed => "не удалось удалить исходник",
        Msg::KeepLedgerUnwritable => "не удалось записать сведения об удалении",
        Msg::KeepPictureProcessed => "применена обрезка или устранение чересстрочности",
        Msg::KeepHdr10PlusDropped => "динамические метаданные HDR10+ не перенесены",
        Msg::TimeLabel => "Время",
        Msg::ResultTitle => "Результат",
        Msg::Summary => "Сводка",
        Msg::Results => "Результаты",
        Msg::Converted => "Преобразовано",
        Msg::Skipped => "Пропущено",
        Msg::Errors => "Ошибки",
        Msg::TotalSpaceSaved => "Всего сэкономлено",
        Msg::TotalSpaceIncreased => "Общий рост размера",
        Msg::TotalTime => "Общее время",
        Msg::ThresholdLabel => "порог",
        Msg::SourceDeletedTag => "исходник удалён",
        Msg::SourceKeptTag => "исходник сохранён",
        Msg::QualExcellent => "Отлично",
        Msg::QualVeryGood => "Очень хорошо",
        Msg::QualGood => "Хорошо",
        Msg::QualFair => "Приемлемо",
        Msg::QualPoor => "Плохо",
        Msg::QualBad => "Очень плохо",
        Msg::CancelEncodingTitle => "Отмена кодирования",
        Msg::CancelEncodingPrompt => {
            "Отменить текущее кодирование? Задания, ожидающие кодирования, тоже будут отменены."
        }
        Msg::CancelDiscTitle => "Отмена работы с диском",
        Msg::CancelDiscPrompt => "Отменить сканирование или извлечение данных с диска?",
        Msg::ExitAppTitle => "Выход из приложения",
        Msg::ExitAppPrompt => "Неподтверждённый выбор файлов и дорожек будет потерян. Выйти?",
        Msg::ExitAppUnsavedPrompt => "Несохранённые настройки будут потеряны. Выйти?",
        Msg::DiscardConfigTitle => "Сброс изменений",
        Msg::DiscardConfigPrompt => "Отменить несохранённые изменения и вернуться в главное меню?",
        Msg::CancelAnalysisTitle => "Отмена анализа",
        Msg::CancelAnalysisPrompt => "Отменить анализ оставшихся файлов?",
        Msg::FinishResetPrompt => "Очистить очередь и вернуться в главное меню?",
        Msg::Yes => "Да",
        Msg::No | Msg::ValueNone => "Нет",
        Msg::Settings => "Настройки",
        Msg::SavedExclaim => "Сохранено!",
        Msg::UnsavedChanges => "Несохранённые изменения",
        Msg::InvalidAddress => "Введите допустимый IP-адрес",
        Msg::InvalidPort => "Введите порт от 1 до 65535",
        Msg::InvalidContainer => "Контейнер: mkv, mp4 или webm",
        Msg::InvalidAuthToken => {
            "Токен доступа должен состоять из печатных символов ASCII без пробелов"
        }
        Msg::OutputDirectoryMissing => {
            "Сохранено, но папки вывода нет. Пока вы её не создадите или не смените, кодирование и извлечение с диска в неё будут завершаться ошибкой"
        }
        Msg::OutputDirectoryInvalid => "Папка вывода должна существовать",
        Msg::BrowseRootRequired => {
            "Для привязки вне петлевого интерфейса задайте daemon.browse_root"
        }
        Msg::QueueUnreadable => "Не удалось прочитать очередь. Её содержимое сохранено в {path}",
        Msg::BrowseRootInvalid => "Корневая папка доступа службы должна существовать",
        Msg::StagingDirectoryInvalid => "Рабочая папка для дисков должна существовать",
        Msg::MakemkvconInvalid => {
            "Путь к MakeMKV должен вести к существующему файлу makemkvcon или makemkvcon64"
        }
        Msg::TokenTooShort => "В токене доступа должно быть не менее 32 символов",
        Msg::OutputDirectoryOutsideBrowseRoot => {
            "Папка вывода должна существовать внутри корневой папки доступа службы"
        }
        Msg::SettingsRestoreFailed => {
            "Настройки отклонены, но остались в config.toml: не удалось восстановить прежние значения"
        }
        Msg::BrowseRootExcludesJobs => "Часть заданий очереди окажется вне нового корня доступа",
        Msg::QueuedRipsNeedOutputDirectory => {
            "Для извлечения с дисков в очереди нужна папка вывода"
        }
        Msg::QueuedRipsPinStagingDirectory => {
            "Данные с дисков в очереди хранятся в текущей рабочей папке"
        }
        Msg::ThresholdTooLowToDelete => {
            "Нулевой порог VMAF не подтверждает качество. Повысьте его или отключите удаление исходника"
        }
        Msg::CfgGroupTracks | Msg::TracksTitle => "Дорожки",
        Msg::CfgGroupDisc => "Диск",
        Msg::CfgVmafThreshold => "Порог VMAF",
        Msg::CfgVmafEnabled => "Проверять VMAF",
        Msg::CfgDeleteSource => "Удалять исходник при успехе VMAF",
        Msg::CfgCrfMode => "Подбор CRF",
        Msg::CrfModeFixed => "Фиксированный",
        Msg::CrfModeAuto | Msg::ValueAutomatic => "Авто",
        Msg::CrfModeHint => {
            "Автоподбор кодирует отрывки с разными CRF и берёт наибольший CRF, прошедший порог VMAF. Если весь файл не пройдёт проверку, кодирование повторится один раз с меньшим CRF."
        }
        Msg::CfgSvtPreset => "Пресет SVT-AV1",
        Msg::CfgNvencPreset => "Пресет NVENC",
        Msg::CfgQualityPreset => "Профиль качества",
        Msg::QpLow => "Низкое",
        Msg::QpMedium => "Среднее",
        Msg::QpHigh => "Высокое",
        Msg::QpCustom => "Свой",
        Msg::CfgRfSd => "SD",
        Msg::CfgRfHd => "HD (720p)",
        Msg::CfgRfFullHd => "1080p SDR",
        Msg::CfgRfFullHdHdr => "1080p HDR",
        Msg::CfgRfFullHdDv => "1080p DV",
        Msg::CfgRfUhd => "4K SDR",
        Msg::CfgRfUhdHdr => "4K HDR",
        Msg::CfgRfUhdDv => "4K DV",
        Msg::CfgFilmGrain => "Зернистость плёнки",
        Msg::CfgQsvQuality => "Качество QSV",
        Msg::CfgAmfQuality => "Качество AMF",
        Msg::EncoderSvtAv1 => "SVT-AV1 (программный)",
        Msg::VmafMinScore => "(мин. {score})",
        Msg::CfgOutputSuffix => "Суффикс имени файла",
        Msg::CfgOutputContainer => "Контейнер вывода",
        Msg::CfgSameDirectory => "В исходную папку",
        Msg::CfgAudioLanguages => "Языки аудио по приоритету",
        Msg::CfgSubtitleLanguages => "Языки субтитров по приоритету",
        Msg::CfgLanguage => "Язык",
        Msg::GroupAppearance => "Оформление",
        Msg::CfgTheme => "Тема",
        Msg::ThemePreview => "Предпросмотр темы",
        Msg::ThemeHint => {
            "←/→ для просмотра темы. Сохранение применит её к вашей учётной записи, а не к службе."
        }
        Msg::CfgIcons => "Значки",
        Msg::CfgBorders => "Рамки",
        Msg::CfgMotion => "Анимация активности",
        Msg::BordersRounded => "Скруглённые",
        Msg::BordersPlain => "Прямые",
        Msg::IconsHint => {
            "Для Nerd Font нужен шрифт с дополнительными значками в терминале. ASCII упрощает также рамки и пунктуацию."
        }
        Msg::MotionHint => "Анимация для операций без процентов, например анализа и проверки.",
        Msg::AppearanceLoadFailed => {
            "Не удалось загрузить appearance.toml. Используется стандартное оформление."
        }
        Msg::AppearanceSaveFailed => {
            "Не удалось сохранить appearance.toml. Настройки не отправлены службе: {error}"
        }
        Msg::AppearanceOnlySaved => {
            "Оформление сохранено локально. Настройки службы не подтверждены: {error}"
        }
        Msg::SettingsSavePending => {
            "Идёт предыдущее сохранение. Попробуйте снова после ответа службы."
        }
        Msg::CfgDaemonAutostart => "Автозапуск при входе",
        Msg::CfgDaemonAutostartHint => {
            "Запускать службу при входе, чтобы продолжить очередь без открытия TUI. Действует сразу, без сохранения."
        }
        Msg::CfgDaemonBindAddress => "Адрес службы",
        Msg::CfgDaemonPort => "Порт службы",
        Msg::CfgDaemonBrowseRoot => "Корень доступа службы",
        Msg::CfgMakemkvconPath => "Файл запуска MakeMKV",
        Msg::CfgStagingDirectory => "Рабочая папка для дисков",
        Msg::CfgCrop => "Обрезать чёрные полосы",
        Msg::CfgDeinterlace => "Убрать чересстрочность",
        Msg::CfgInverseTelecine => "Обратный телесин",
        Msg::CfgDiscRipsOnly => "Обрезка и фильтры лишь с диска",
        Msg::CfgDeleteProcessedSource => "Удалять исходник после фильтров",
        Msg::DeleteProcessedSourceWarning => {
            "VMAF сравнивает с исходником после такой же обрезки или устранения чересстрочности и не проверяет правильность самой обработки."
        }
        Msg::CfgDeleteHdr10PlusSource => "Удалять исходники HDR10+",
        Msg::DeleteHdr10PlusSourceWarning => {
            "В AV1 нет динамических метаданных HDR10+. При удалении исходника они будут потеряны навсегда."
        }
        Msg::Hdr10PlusDroppedHint => {
            "Динамические метаданные HDR10+ не переносятся в выходной файл."
        }
        Msg::InverseTelecineHint => {
            "Восстанавливает исходные кадры плёнки (NTSC DVD) вместо деинтерлейсинга. Включите «Убрать чересстрочность»."
        }
        Msg::CfgDaemonAuthToken => "Токен доступа к службе",
        Msg::CfgDaemonAllowInsecureLan => "Разрешить HTTP в LAN без защиты",
        Msg::CfgDaemonBehindProxy => "За обратным прокси",
        Msg::DaemonLegacyConsent => {
            "Служба была отключена. При запуске могут возобновиться сохранённые задания. Для продолжения один раз выполните `av1converter --start`."
        }
        Msg::DaemonManualLan => {
            "Для автозапуска нужен адрес петлевого интерфейса. Для работы по сети выполните `av1converter --start`."
        }
        Msg::DaemonListening => "Служба слушает адрес",
        Msg::DaemonPublicHttp => {
            "Внимание: служба доступна по сети через незашифрованный HTTP. Используйте HTTPS или только доверенную сеть."
        }
        Msg::DaemonPublicHttpRefused => {
            "Привязка вне петлевого интерфейса по открытому HTTP запрещена. Для разрешения задайте daemon.allow_insecure_lan = true или используйте 127.0.0.1 и обратный прокси с HTTPS."
        }
        Msg::DaemonTokenGenerated => {
            "Надёжный токен доступа не был задан. Он создан и сохранён в настройках, откуда его читает служба."
        }
        Msg::EncoderUnavailable => {
            "Внимание: в этой сборке FFmpeg нет выбранного кодировщика. Все попытки кодирования завершатся ошибкой."
        }
        Msg::ConfigUnreadableRefused => {
            "Не удалось прочитать config.toml. Исправьте или удалите файл и повторите попытку"
        }
        Msg::DaemonShuttingDown => "Завершение работы, остановка кодирования…",
        Msg::DaemonStarted => "Служба запущена в фоне",
        Msg::DaemonStartFailed => "Не удалось запустить службу. См. журнал:",
        Msg::DaemonAlreadyRunning => "Служба уже запущена",
        Msg::DaemonRefusedTuiEncoding => {
            "В TUI (PID {pid}) идёт кодирование. Дождитесь окончания или закройте TUI перед запуском службы."
        }
        Msg::DaemonRunning => "Служба работает",
        Msg::DaemonNotRunning => "Служба не запущена",
        Msg::DaemonStopped => "Служба остановлена",
        Msg::DaemonStopFailed => "Не удалось остановить службу:",
        Msg::DaemonStopHint => "Для остановки: av1converter --stop",
        Msg::DaemonServiceInstalled => "Служба будет запускаться при входе",
        Msg::DaemonServiceStillStarting => {
            "Служба ещё запускается. Чуть позже проверьте её командой av1converter --status."
        }
        Msg::DaemonServiceUninstalled => "Служба больше не будет запускаться при входе",
        Msg::DaemonServiceFailed => "Не удалось изменить автозапуск при входе:",
        Msg::DaemonServiceUnsupported => {
            "Запуск при входе доступен только в Linux (systemd) и macOS"
        }
        Msg::DaemonServiceLingerHint => {
            "На машине без графической среды выполните: loginctl enable-linger $USER"
        }
        Msg::DaemonAutostartOn => "Запуск при входе",
        Msg::DaemonAutostartOff => "Без запуска при входе",
        Msg::ClearFinished => "Убрать готовые",
        Msg::SelectFolderRecursive => "Выбрать папку с подпапками",
        Msg::TracksLocked => "Кодирование уже идёт. Дорожки изменить нельзя.",
        Msg::ApplyRemaining => "К остальным файлам",
        Msg::TracksApplied => "Применено к файлам: {n}",
        Msg::SelectAll => "Выбрать все",
        Msg::ClearAll => "Снять все",
        Msg::RemovedFinished => "Убрано завершённых заданий: {n}",
        Msg::NothingAdded => "Ничего не добавлено",
        Msg::RemoveFromQueue => "Убрать из очереди",
        Msg::GroupGeneral => "Общие",
        Msg::GroupQuality => "Качество",
        Msg::GroupPerformance => "Производительность",
        Msg::GroupAudio => "Аудио",
        Msg::GroupDaemon => "Служба",
        Msg::GroupVideo => "Изображение",
        Msg::PictureCropped => "обрезано до {width}×{height}",
        Msg::PictureDeinterlaced => "чересстрочность устранена",
        Msg::PictureInverseTelecined => "обратный телесин применён",
        Msg::GroupRateFactors => "Коэффициенты CRF",
        Msg::CfgOutputDirectory => "Папка вывода",
        Msg::CfgSelectAllFallback => "Без совпадений выбрать все",
        Msg::CfgAudioModeOpus => "Преобразовать в Opus",
        Msg::RestartRequired => "Требуется перезапуск службы.",
        Msg::DeleteSourceWarning => {
            "После успешной проверки качества видео исходник удаляется навсегда. Качество аудио, субтитров и метаданных не проверяется."
        }
        Msg::BackToQueue => "К очереди",
        Msg::ConfirmTracks => "Подтвердить дорожки",
        Msg::ErrOutsideBrowseRoot => "Путь за пределами заданного корня доступа.",
        Msg::ErrPathMissing => "Путь не существует.",
        Msg::ErrNotVideoFile => "Это не видеофайл.",
        Msg::ErrNotDirectory => "Это не папка.",
        Msg::ErrReadDirectory => "Не удалось прочитать папку: {error}",
        Msg::ErrJobEncoding => "Файл уже кодируется.",
        Msg::ErrJobNotEditable => "Файл кодируется или уже обработан.",
        Msg::ErrTargetChanged => {
            "Выходной кодек в настройках изменился. Проверьте этот файл ещё раз перед кодированием."
        }
        Msg::ErrJobRipping => "Файл извлекается с диска.",
        Msg::ErrExperimentalSource => {
            "H.266 не поддерживает фильмы с диска, ремукс и этот тип Dolby Vision. Для этого файла выберите в настройках кодировщик AV1."
        }
        Msg::ErrExperimentalDisc => {
            "Фильмы с диска можно кодировать только в AV1. Завершите или удалите их, прежде чем выбирать экспериментальный кодек, либо выберите кодировщик AV1 для извлечения."
        }
        Msg::ErrCodecChecking => {
            "Ещё проверяется, может ли FFmpeg записать {codec} в {container}. Повторите попытку чуть позже."
        }
        Msg::ErrCodecUnavailable => {
            "FFmpeg демона не может записать рабочий файл {codec} в {container}. Установите подходящую сборку и перезапустите демон либо выберите другой формат."
        }
        Msg::EncoderSvtAv2 => "AV2 (экспериментально)",
        Msg::DescSvtAv2 => {
            "MP4 · CRF 120 · Только SDR. Поддержка ограничена. Оригинал сохраняется. Требуется совместимая сборка FFmpeg с патчами."
        }
        Msg::Av2Notice => {
            "AV2 (экспериментально) · MP4 · Только SDR. Поддержка ограничена. Оригинал сохраняется."
        }
        Msg::ErrAv2Source => "Для AV2 нужен SDR-файл без ремукса и извлечения с диска.",
        Msg::ErrAv2Movie => "Проверка MP4 AV2 не удалась. Оригинал сохранён.",
        Msg::EncoderVvenc => "H.266 / VVC (экспериментально)",
        Msg::CfgVvcPreset => "Пресет VVC",
        Msg::CfgVvcQp => "QP для VVC",
        Msg::DescVvenc => {
            "Намного медленнее AV1 и лишь иногда даёт меньший файл. Никогда не удаляет исходный файл."
        }
        Msg::DescVvcPreset => {
            "0 — самый быстрый; 4 — самый медленный и сжимает лучше всего. По умолчанию: 2."
        }
        Msg::DescVvcQp => {
            "Постоянное качество от 0 до 63. Чем меньше значение, тем выше качество и больше файл. По умолчанию: 24."
        }
        Msg::ProbeChecking => "Демон проверяет, что может записывать его FFmpeg.",
        Msg::ProbeMissingEncoder => "В FFmpeg демона нет этого кодировщика.",
        Msg::ProbeDecodeFailed => {
            "FFmpeg демона не может декодировать этот формат, поэтому результат нельзя было бы проверить."
        }
        Msg::ProbeFailed => "Пробное кодирование в этот контейнер на демоне не удалось.",
        Msg::VvcNotice => {
            "Экспериментальное кодирование H.266 / VVC: медленное, поддерживается немногими плеерами. Исходный файл всегда сохраняется."
        }
        Msg::VvcDolbyVisionDropped => {
            "H.266 не может сохранить Dolby Vision. Будет использовано стандартное изображение из этого файла."
        }
        Msg::VvcDolbyVisionToneMapped => {
            "H.266 не может сохранить Dolby Vision. Этот файл профиля 5 преобразуется в HDR10 на GPU и не проверяется с помощью VMAF."
        }
        Msg::ErrScanRunning => "Уже идёт рекурсивное сканирование папки.",
        Msg::ErrScanDiscFirst => "Перед извлечением просканируйте диск.",
        Msg::ErrAutostartLocalOnly => {
            "Изменить автозапуск можно только на машине, где работает служба."
        }
        Msg::ErrIo => "Ошибка ввода-вывода при «{operation}» для «{path}»: {message}",
        Msg::ErrAnalysisFailed => "Ошибка анализа видео: {message}",
        Msg::ErrConfigFailed => "Ошибка настройки: {message}",
        Msg::ErrVmafFailed => "Ошибка расчёта VMAF: {message}",
        Msg::ErrParseFailed => "Ошибка разбора в {context}: {message}",
        Msg::ErrCommandFailed => "Ошибка выполнения команды: {message}",
        Msg::ErrAnalysisPanicked => "Сбой анализа файла {path}",
        Msg::ErrNoVideoStream => "В файле нет видеопотока",
        Msg::ErrMissingDecoder => {
            "Эта сборка FFmpeg не декодирует {codec}. Установите полную сборку и добавьте файл заново"
        }
        Msg::ErrSourceChangedSinceAnalysis => {
            "Исходник изменился после анализа. Уберите его из очереди и добавьте заново"
        }
        Msg::ErrSourceChangedWhilePreparing => {
            "Исходник изменился при подготовке задания. Уберите его из очереди и добавьте заново"
        }
        Msg::ErrSourceHoldFailed => "Не удалось удержать исходный файл открытым: {error}",
        Msg::ErrOutputIsInput => "Пути ввода и вывода совпадают. Проверьте суффикс и контейнер",
        Msg::ErrOutputExists => "Выходной файл уже существует и не будет перезаписан",
        Msg::ErrOutputAppeared => {
            "Выходной файл появился во время кодирования и не будет перезаписан"
        }
        Msg::ErrEncodeShort => {
            "FFmpeg сообщил об успехе, хотя не дошёл {missing} с до конца исходника длиной {duration} с"
        }
        Msg::ErrFfmpegFailed => "Ошибка FFmpeg ({status})",
        Msg::ErrPathNotUtf8 => "Путь к файлу не в UTF-8: {path}",
        Msg::ErrEncodePanicked => "Сбой кодирования файла {path}",
        Msg::Browse => "Обзор…",
        Msg::RemoveRipPrompt => "Убрать задание? Извлечённый с диска файл будет удалён.",
        Msg::ClearFinishedRipPrompt => {
            "Убрать завершённые задания? Их файлы, извлечённые с дисков, будут удалены."
        }
        Msg::TerminalTooSmall => "Маленькое окно. Увеличьте до {w} × {h} или больше. Выход: q.",
        Msg::DaemonVersionMismatch => {
            "Версия службы: {daemon}, TUI: {tui}. Выполните `av1converter --restart`."
        }
        Msg::DaemonUnreachable => "Служба работает, но не отвечает по адресу {addr}.",
        Msg::DaemonUnreachableRetrying => "Нет связи со службой. Повтор…",
        Msg::DaemonTokenRejected => {
            "Служба отклонила токен TUI. Проверьте `daemon.auth_token` в config.toml."
        }
        Msg::JobRemovedByDaemon => "Этого задания больше нет в очереди службы.",
        Msg::TracksNotConfirmed => {
            "Изменения дорожек не применены. Откройте файл снова и нажмите Enter."
        }
        Msg::NoAudioSelected => "Аудио не выбрано: видео будет без звука.",
        Msg::DaemonRestartedEditDiscarded => "Служба перезапущена. Выбор дорожек сброшен.",
        Msg::DaemonRequestFailed => "Служба не ответила: {error}",
        Msg::HostSettingsReadOnly => {
            "Настройки хоста только для чтения: служба считает этот TUI удалённым клиентом."
        }
        Msg::DepsTitle => "Зависимости",
        Msg::DepFfmpeg => "FFmpeg и FFprobe (8.0+)",
        Msg::DepHevc => "Декодер HEVC (H.265)",
        Msg::DepH264 => "Декодер H.264",
        Msg::DepVc1 => "Декодер VC-1",
        Msg::DepSvtAv1 => "Кодировщик SVT-AV1",
        Msg::DepVmaf => "Проверка VMAF",
        Msg::DepOpus => "Перекодирование в Opus",
        Msg::DepLibplacebo => "libplacebo (тона DV профиля 5)",
        Msg::DepMakemkv => "MakeMKV (извлечение с диска)",
        Msg::DepInstalled => "Установлено",
        Msg::DepMissing => "Отсутствует",
        Msg::DepCopyCommand => "Копировать команду",
        Msg::DepCopied => "Команда скопирована в буфер обмена",
        Msg::DepNoCommand => "На этой платформе нет установки одной командой. См. документацию",
        Msg::Retry => "Повторить",
        Msg::RetryAll => "Повторить все",
        Msg::RetryRefused => "Не удалось повторить для файлов: {n}",
        Msg::ErrJobNotEncoding => "Этот файл сейчас не кодируется.",
        Msg::SkipFile => "Пропустить файл",
        Msg::SkipFilePrompt => "Остановить кодирование {file}? Остальные файлы останутся в работе.",
        Msg::CopyPath => "Копировать путь вывода",
        Msg::PathCopied => "Путь вывода скопирован",
        Msg::FinishedWithErrors => "Завершено с ошибками",
        Msg::ApplyRemainingPrompt => {
            "Применить выбор к этому файлу и ещё {n} и поставить их в очередь? Дорожки сопоставляются по позиции."
        }
        Msg::ApplyRemainingDiffers => "Файлов с другими дорожками: {m}. Сначала проверьте их.",
        Msg::DescRateFactorAuto => {
            "Начальное значение для автоподбора наибольшего CRF, проходящего порог VMAF."
        }
        Msg::ValueNotSet => "Не задано",
        Msg::ValueUnrestricted => "Без ограничений",
        Msg::ValueSystemTemp => "Временная папка системы",
        Msg::ValueAllTracks => "Все дорожки",
        Msg::DescLanguage => "Язык интерфейса и сообщений службы.",
        Msg::DescEncoder => {
            "SVT-AV1 работает на CPU. Остальным нужна совместимая видеокарта NVIDIA, Intel или AMD."
        }
        Msg::DescBorders => "Форма углов панелей и диалогов.",
        Msg::DescSvtPreset => {
            "0 — медленнее всего, лучшее сжатие. 13 — быстрее всего. По умолчанию: 4."
        }
        Msg::DescNvencPreset => {
            "p1 — самый быстрый, p7 — самый медленный с лучшим качеством. По умолчанию: p4."
        }
        Msg::DescQualityPreset => {
            "Чем выше качество, тем больше файл. В своём профиле задайте значения для каждого разрешения."
        }
        Msg::DescVmafEnabled => {
            "Сравнивать результат с исходником после кодирования. Нужно для автоподбора CRF и удаления исходника."
        }
        Msg::DescVmafThreshold => {
            "Минимум для среднего балла и худшего кадра выборки, от 0 до 100. По умолчанию: 90."
        }
        Msg::DescRateFactor => "Меньше значение — выше качество и больше файл.",
        Msg::DescFilmGrain => "Сила имитации зерна плёнки от 0 (выкл.) до 50.",
        Msg::DescOutputSuffix => "Добавляется в конец имени выходного файла.",
        Msg::DescOutputContainer => "Формат новых выходных файлов.",
        Msg::DescSameDirectory => {
            "Сохранять результат рядом с исходником. Если выключено, используется папка вывода."
        }
        Msg::DescOutputDirectory => {
            "Существующая папка для вывода не рядом с исходником. Для дисков используется всегда."
        }
        Msg::DescTrackLanguages => {
            "Коды языков через запятую, например eng, ita. Будут выбраны соответствующие дорожки."
        }
        Msg::DescSelectAllFallback => {
            "Если совпадений нет, выбрать все дорожки. Если выключено, оставить первую аудиодорожку без субтитров."
        }
        Msg::DescAudioMode => "Режим для новых файлов. Можно менять для каждой дорожки.",
        Msg::DescOpusBitrate => {
            "Для стерео значение удваивается, для 5.1 умножается на шесть. По умолчанию: 64."
        }
        Msg::DescSkipOpus => "Копировать дорожки Opus без повторного кодирования.",
        Msg::DescCrop => "Находить и обрезать чёрные полосы.",
        Msg::DescDeinterlace => {
            "Находить чересстрочное видео, частое на DVD, и преобразовывать его в полные кадры."
        }
        Msg::DescDiscRipsOnly => {
            "Не обрезать и не устранять чересстрочность в файлах, добавленных вручную."
        }
        Msg::DescBindAddress => {
            "Адрес, который слушает служба. 127.0.0.1 разрешает доступ только с этого компьютера."
        }
        Msg::DescPort => "Порт, который слушает служба. По умолчанию: 8399.",
        Msg::DescBrowseRoot => {
            "Просмотр и конвертация доступны только в этой папке. Обязательна для доступа по сети."
        }
        Msg::DescAccessToken => {
            "Пароль подключения к службе. Создаётся автоматически. Оставьте поле пустым, чтобы сохранить текущий."
        }
        Msg::InsecureLanWarning => {
            "При включении с сетевым адресом служба доступна другим устройствам, а токен передаётся без шифрования."
        }
        Msg::DescBehindProxy => {
            "Включите для местного обратного прокси. Все клиенты считаются удалёнными. Разделы «Служба» и «Диск» даже здесь доступны лишь для чтения. Для отмены остановите службу и измените config.toml."
        }
        Msg::DescMakemkvconPath => "Путь к makemkvcon. Оставьте пустым для автоматического поиска.",
        Msg::DescStagingDirectory => "Где хранятся извлечённые записи до кодирования.",
        Msg::EditValue => "Ввод значения",
        Msg::InvalidNumber => "Введите число от {min} до {max}",
        Msg::InvalidWholeNumber => "Введите целое число от {min} до {max}",
        Msg::NextSection => "Следующий раздел",
        Msg::PreviousSection => "Предыдущий раздел",
        Msg::ShowHidden => "Показать скрытые",
        Msg::HideHidden => "Не показывать скрытые",
        Msg::Search => "Поиск",
        Msg::RemoveFromList => "Убрать из списка",
        Msg::WorkContinues => {
            "Работа продолжится в фоне. Для просмотра запустите av1converter, для остановки — av1converter --stop."
        }
        Msg::FinishingRequests => {
            "Ожидание приёма последних изменений службой. Нажмите Ctrl+C, чтобы не ждать."
        }
        Msg::ExitAppAllPrompt => {
            "Несохранённые настройки и неподтверждённый выбор файлов или дорожек будут потеряны. Выйти?"
        }
        Msg::Help => "Справка",
        Msg::HelpShiftNote => "Для заглавных букв удерживайте Shift.",
        Msg::FirstLast => "Начало / конец",
        Msg::TenRows => "На 10 строк",
    }
}
