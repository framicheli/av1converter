use super::Msg;

#[allow(clippy::too_many_lines)]
pub(super) fn t(msg: Msg) -> &'static str {
    match msg {
        Msg::Navigate => "Navegar",
        Msg::MoveUp => "Subir",
        Msg::Select => "Selecionar",
        Msg::Proceed => "Avançar",
        Msg::Back => "Voltar",
        Msg::Toggle => "Alternar",
        Msg::Quit => "Sair",
        Msg::Continue => "Continuar",
        Msg::Cancel => "Cancelar",
        Msg::Confirm => "Confirmar",
        Msg::NewConversion => "Nova conversão",
        Msg::Adjust => "Ajustar",
        Msg::EditText => "Editar texto",
        Msg::Save => "Salvar",
        Msg::SwitchPanel => "Trocar painel",
        Msg::SwitchMode => "Trocar modo",
        Msg::AllAudio => "Todo o áudio",
        Msg::AllSubs => "Todas as legendas",
        Msg::CopyTracks => "Copiar",
        Msg::ToOpus => "Para Opus",
        Msg::AllOpus => "Tudo para Opus",
        Msg::AddToQueue => "Adicionar à fila",
        Msg::AlreadyOpus => "já em Opus",
        Msg::SubtitleNotIncluded => "fora da saída: incompatível com o contêiner",
        Msg::OpusUnavailable => "sem libopus",
        Msg::AudioMode | Msg::AudioTracks => "Faixas de áudio",
        Msg::OpusBitratePerChannel => "Opus em kbps por canal",
        Msg::SkipAlreadyOpus => "Pular faixas já em Opus",
        Msg::OpenFolderAction | Msg::HomeOpenFolder => "Abrir pasta",
        Msg::SelectThisFolder => "Selecionar esta pasta",
        Msg::SelectCurrentFolder => "Selecionar pasta atual",
        Msg::SwitchFile => "Trocar arquivo",
        Msg::Cancelling => "Cancelando…",
        Msg::MenuTitle => "Menu",
        Msg::AppTitle => "Conversor de vídeo AV1",
        Msg::Connected => "Conectado",
        Msg::Disconnected => "Desconectado",
        Msg::QueueEmpty => "Fila vazia",
        Msg::SelectedFile => "Arquivo selecionado",
        Msg::Session => "Sessão",
        Msg::DiscActivity => "Operação de disco em curso",
        Msg::VerificationFailed => "Falha na verificação",
        Msg::HomeOpenFile => "Abrir arquivo de vídeo",
        Msg::HomeOpenFolderRecursive => "Abrir pasta e subpastas",
        Msg::HomeRipDisc => "Extrair DVD / Blu-ray",
        Msg::DiscSelectDrive => "Selecionar unidade",
        Msg::DiscSelectTitles => "Selecionar títulos",
        Msg::DiscNothingSelected => "Marque um título com Espaço antes de extrair.",
        Msg::DiscOpenFolder => "Abrir pasta de disco…",
        Msg::DiscSelectFolder => "Selecionar pasta do disco",
        Msg::DiscScanThisFolder => "Examinar este disco",
        Msg::DiscScanThisImage => "Examinar imagem do disco",
        Msg::DiscScanning => "Examinando disco…",
        Msg::DiscDiscovering => "Procurando unidades ópticas…",
        Msg::DiscNoTitles => "Nenhum título encontrado no disco",
        Msg::DiscRipAction => "Extrair",
        Msg::DiscChapterCount => "{n} capítulos",
        Msg::StatusRipping => "Extraindo",
        Msg::DiscNotInstalled => {
            "MakeMKV não encontrado. Instale em makemkv.com ou defina makemkvcon_path em [disc] no config.toml."
        }
        Msg::DiscNoDrive => "Nenhuma unidade óptica encontrada",
        Msg::DiscDriveEmpty => "A unidade está vazia. Insira um disco e tente de novo.",
        Msg::DiscPermissionDenied => {
            "Sem permissão para abrir a unidade. No Linux, adicione seu usuário ao grupo cdrom."
        }
        Msg::DiscKeyExpired => {
            "A chave Blu-ray do MakeMKV expirou. Renove-a no MakeMKV. Não é uma falha do conversor e não afeta DVDs."
        }
        Msg::DiscUnreadable => {
            "Não foi possível ler o disco. Ele pode estar danificado, ser incompatível ou ter sido ejetado."
        }
        Msg::DiscInsufficientSpace => "Espaço insuficiente na pasta temporária para este título",
        Msg::DiscChanged => "O disco na unidade mudou. Examine-o novamente.",
        Msg::DiscNoDestination => {
            "Defina a pasta de saída nos ajustes antes de extrair. O resultado não pode ficar na pasta temporária."
        }
        Msg::DiscNotADiscFolder => {
            "Não é uma cópia de disco. Escolha uma pasta com VIDEO_TS ou BDMV ou uma imagem ISO."
        }
        Msg::DiscFailedPrefix => "Mensagem do MakeMKV",
        Msg::Configuration => "Configuração",
        Msg::EncoderLabel => "Codificador",
        Msg::VmafDisabled => "Verificação de qualidade VMAF desativada",
        Msg::VmafEnabledOpen => "Verificação VMAF ativada (limite: ",
        Msg::DepsNotAvailable => "Faltam dependências obrigatórias",
        Msg::CurrentDirectory => "Pasta atual",
        Msg::SelectVideoFile => "Selecionar vídeo",
        Msg::SelectFolder => "Selecionar pasta",
        Msg::SelectedCount => "Seleção: {n}",
        Msg::NoVideoFiles => "Nenhum vídeo nesta pasta",
        Msg::ScanningFiles => "Buscando arquivos…",
        Msg::ConfirmSelection => "Confirmar seleção",
        Msg::Files => "Arquivos",
        Msg::FilesSelectedCount => "Arquivos selecionados: {n}",
        Msg::FileLabel => "Arquivo",
        Msg::ResolutionLabel => "Resolução",
        Msg::TypeLabel => "Tipo",
        Msg::ModeLabel => "Modo",
        Msg::OutputFileLabel => "Arquivo de saída",
        Msg::RemuxOnly => "Só remultiplexar (copiar vídeo)",
        Msg::EncodeVideo => "Codificar vídeo (AV1)",
        Msg::VideoInfo => "Dados do vídeo",
        Msg::ScrollDetails => "Rolar detalhes",
        Msg::DiscOperationRunning => "Já há uma operação de disco em curso",
        Msg::DetectingEncoder => "Detectando codificador AV1…",
        Msg::SubtitleTracks => "Faixas de legendas",
        Msg::SpaceToToggle => "Espaço alterna",
        Msg::ForcedTag => "Forçada",
        Msg::Unknown => "Desconhecido",
        Msg::DvDialogTitle => "Fonte Dolby Vision",
        Msg::DvDialogPrompt => "O arquivo contém Dolby Vision. Como converter?",
        Msg::DvOptionKeep => "AV1 com Dolby Vision (perfil 10)",
        Msg::DvOptionKeepDesc => "Mantém os metadados dinâmicos no AV1",
        Msg::DvOptionHdr10 => "AV1 com HDR10 real",
        Msg::DvOptionHdr10Desc => "Remove a camada DV e mantém os metadados estáticos HDR10",
        Msg::DvP5Warning => {
            "O perfil 5 não tem base HDR10. Manter DV exige player compatível. HDR10 usa mapeamento de tons na GPU (Vulkan)."
        }
        Msg::DvRecommended => "recomendado",
        Msg::DvRequiresSvt => "Manter Dolby Vision requer SVT-AV1",
        Msg::DvModeHelp => "Modo DV",
        Msg::DvKeptTag => "mantido",
        Msg::DvConvertedTag => "para HDR10",
        Msg::UseRecommended => "Usar recomendado",
        Msg::AnalyzingFilesTitle => "Analisando arquivos…",
        Msg::Encoding => "Codificando",
        Msg::ConversionQueue => "Fila de conversão",
        Msg::Waiting => "Aguardando…",
        Msg::Complete => "Concluído!",
        Msg::StatusAnalyzing => "Analisando…",
        Msg::StatusConfiguring => "Aguardando faixas",
        Msg::StatusReady => "Pronto",
        Msg::StatusVerifying => "Verificando qualidade…",
        Msg::StatusSearching => "Buscando CRF…",
        Msg::StatusDone => "Concluído",
        Msg::Elapsed => "Decorrido",
        Msg::Eta => "Restante",
        Msg::Cancelled => "Cancelado",
        Msg::Error => "Erro",
        Msg::ConversionComplete => "Conversão concluída!",
        Msg::Success => "Sucesso",
        Msg::QualityWarning => "Aviso de qualidade",
        Msg::SourceLabel => "Origem",
        Msg::OutputLabel | Msg::GroupOutput => "Saída",
        Msg::ReductionLabel => "Redução",
        Msg::SizeIncrease => "Aumento de tamanho",
        Msg::SourceFileDeleted => "Arquivo original excluído",
        Msg::SourceKept => "Original mantido",
        Msg::KeepDvConverted => "Dolby Vision convertido para HDR10",
        Msg::KeepAudioTranscoded => "o áudio foi recodificado e o VMAF não o verifica",
        Msg::KeepSubtitleChanged => "uma legenda selecionada foi convertida ou omitida",
        Msg::KeepDvProfile7 => "a camada de melhoria do Dolby Vision perfil 7 não foi mantida",
        Msg::KeepChromaOrBitDepth => {
            "a codificação 4:2:0 de 10 bits pode reduzir a resolução de cor ou a profundidade de bits"
        }
        Msg::KeepStreamsUnchecked => "não foi possível verificar os fluxos originais",
        Msg::KeepExtraStreams => "faltam fluxos de vídeo ou dados do original na saída",
        Msg::KeepAttachments => "a capa ou os anexos não foram mantidos",
        Msg::KeepCancelled => "foi solicitado o cancelamento",
        Msg::KeepOutputChanged => "a saída mudou antes da exclusão",
        Msg::KeepFlushFailed => "não foi possível concluir a gravação da saída em disco",
        Msg::KeepSymlink => "o original é um link simbólico",
        Msg::KeepSourceChanged => "o original mudou durante a tarefa",
        Msg::KeepDeleteFailed => "falha ao excluir o original",
        Msg::KeepLedgerUnwritable => "não foi possível registrar a exclusão",
        Msg::KeepPictureProcessed => "houve corte ou desentrelaçamento da imagem",
        Msg::KeepHdr10PlusDropped => "os metadados dinâmicos HDR10+ não foram mantidos",
        Msg::TimeLabel => "Tempo",
        Msg::ResultTitle => "Resultado",
        Msg::Summary => "Resumo",
        Msg::Results => "Resultados",
        Msg::Converted => "Convertidos",
        Msg::Skipped => "Ignorados",
        Msg::Errors => "Erros",
        Msg::TotalSpaceSaved => "Espaço total liberado",
        Msg::TotalSpaceIncreased => "Aumento total",
        Msg::TotalTime => "Tempo total",
        Msg::ThresholdLabel => "limite",
        Msg::SourceDeletedTag => "original excluído",
        Msg::SourceKeptTag => "original mantido",
        Msg::QualExcellent => "Excelente",
        Msg::QualVeryGood => "Muito boa",
        Msg::QualGood => "Boa",
        Msg::QualFair => "Regular",
        Msg::QualPoor => "Ruim",
        Msg::QualBad => "Péssima",
        Msg::CancelEncodingTitle => "Cancelar codificação",
        Msg::CancelEncodingPrompt => {
            "Cancelar a codificação atual? As tarefas que aguardam codificação também serão canceladas."
        }
        Msg::CancelDiscTitle => "Cancelar operação de disco",
        Msg::CancelDiscPrompt => "Cancelar o exame ou a extração do disco em curso?",
        Msg::ExitAppTitle => "Sair do aplicativo",
        Msg::ExitAppPrompt => {
            "A seleção não confirmada de arquivos ou faixas será perdida. Sair mesmo assim?"
        }
        Msg::ExitAppUnsavedPrompt => "Os ajustes não salvos serão perdidos. Sair mesmo assim?",
        Msg::DiscardConfigTitle => "Descartar alterações",
        Msg::DiscardConfigPrompt => "Descartar as alterações não salvas e voltar ao início?",
        Msg::CancelAnalysisTitle => "Cancelar análise",
        Msg::CancelAnalysisPrompt => "Cancelar a análise dos arquivos restantes?",
        Msg::FinishResetPrompt => "Limpar a fila e voltar ao início?",
        Msg::Yes => "Sim",
        Msg::No => "Não",
        Msg::Settings => "Ajustes",
        Msg::SavedExclaim => "Salvo!",
        Msg::UnsavedChanges => "Alterações não salvas",
        Msg::InvalidAddress => "Digite um endereço IP válido",
        Msg::InvalidPort => "Digite uma porta de 1 a 65535",
        Msg::InvalidContainer => "O contêiner deve ser mkv, mp4 ou webm",
        Msg::InvalidAuthToken => {
            "Use apenas caracteres ASCII imprimíveis, sem espaços, no token de acesso"
        }
        Msg::OutputDirectoryMissing => {
            "Ajustes salvos, mas a pasta de saída não existe. Codificações e extrações para ela falharão até você criá-la ou escolher outra"
        }
        Msg::OutputDirectoryInvalid => "A pasta de saída deve existir",
        Msg::BrowseRootRequired => "Para escutar fora do loopback, defina daemon.browse_root",
        Msg::QueueUnreadable => {
            "Não foi possível ler a fila salva. O conteúdo foi preservado em {path}"
        }
        Msg::BrowseRootInvalid => "A raiz de navegação do serviço deve existir",
        Msg::StagingDirectoryInvalid => "A pasta temporária do disco deve existir",
        Msg::MakemkvconInvalid => {
            "O caminho do MakeMKV deve apontar para um arquivo existente chamado makemkvcon ou makemkvcon64"
        }
        Msg::TokenTooShort => "O token de acesso deve ter pelo menos 32 caracteres",
        Msg::OutputDirectoryOutsideBrowseRoot => {
            "A pasta de saída deve existir dentro da raiz de navegação do serviço"
        }
        Msg::SettingsRestoreFailed => {
            "Os ajustes foram recusados, mas continuam no config.toml: não foi possível restaurar os anteriores"
        }
        Msg::BrowseRootExcludesJobs => "Há tarefas na fila fora da nova raiz de navegação",
        Msg::QueuedRipsNeedOutputDirectory => {
            "As extrações de disco na fila exigem uma pasta de saída"
        }
        Msg::QueuedRipsPinStagingDirectory => {
            "As extrações na fila estão na pasta temporária atual"
        }
        Msg::ThresholdTooLowToDelete => {
            "O limite VMAF zero não comprova qualidade. Aumente-o ou desative a exclusão do original"
        }
        Msg::CfgGroupTracks | Msg::TracksTitle => "Faixas",
        Msg::CfgGroupDisc => "Disco",
        Msg::CfgVmafThreshold => "Limite VMAF",
        Msg::CfgVmafEnabled => "Ativar VMAF",
        Msg::CfgDeleteSource => "Excluir original se passar no VMAF",
        Msg::CfgCrfMode => "Seleção de CRF",
        Msg::CrfModeFixed => "Fixo",
        Msg::CrfModeAuto | Msg::ValueAutomatic => "Automático",
        Msg::CrfModeHint => {
            "O modo automático testa amostras curtas e usa o maior CRF que atinge o limite VMAF. Se o vídeo completo não passar, tenta mais uma vez com CRF menor."
        }
        Msg::CfgSvtPreset => "Predefinição SVT-AV1",
        Msg::CfgNvencPreset => "Predefinição NVENC",
        Msg::CfgQualityPreset => "Perfil de qualidade",
        Msg::QpLow => "Baixa",
        Msg::QpMedium => "Média",
        Msg::QpHigh => "Alta",
        Msg::QpCustom => "Personalizado",
        Msg::CfgRfSd => "SD",
        Msg::CfgRfHd => "HD (720p)",
        Msg::CfgRfFullHd => "1080p SDR",
        Msg::CfgRfFullHdHdr => "1080p HDR",
        Msg::CfgRfFullHdDv => "1080p DV",
        Msg::CfgRfUhd => "4K SDR",
        Msg::CfgRfUhdHdr => "4K HDR",
        Msg::CfgRfUhdDv => "4K DV",
        Msg::CfgFilmGrain => "Grão de filme",
        Msg::CfgQsvQuality => "Qualidade QSV",
        Msg::CfgAmfQuality => "Qualidade AMF",
        Msg::EncoderSvtAv1 => "SVT-AV1 (software)",
        Msg::VmafMinScore => "(mín. {score})",
        Msg::CfgOutputSuffix => "Sufixo de saída",
        Msg::CfgOutputContainer => "Contêiner de saída",
        Msg::CfgSameDirectory => "Salvar na mesma pasta",
        Msg::CfgAudioLanguages => "Idiomas de áudio preferidos",
        Msg::CfgSubtitleLanguages => "Idiomas de legenda preferidos",
        Msg::CfgLanguage => "Idioma",
        Msg::GroupAppearance => "Aparência",
        Msg::CfgTheme => "Tema",
        Msg::ThemePreview => "Prévia do tema",
        Msg::ThemeHint => {
            "Use ←/→ para visualizar o tema. Salvar aplica o tema à sua conta, não ao serviço."
        }
        Msg::CfgIcons => "Ícones",
        Msg::CfgBorders => "Bordas",
        Msg::CfgMotion => "Animar atividade",
        Msg::BordersRounded => "Arredondadas",
        Msg::BordersPlain => "Simples",
        Msg::IconsHint => {
            "Nerd Font exige uma fonte adaptada neste terminal. ASCII também simplifica bordas e pontuação."
        }
        Msg::MotionHint => "Anima tarefas sem porcentagem, como análise e verificação.",
        Msg::AppearanceLoadFailed => {
            "Não foi possível carregar appearance.toml. Usando a aparência padrão."
        }
        Msg::AppearanceSaveFailed => {
            "Falha ao salvar appearance.toml. Nenhum ajuste enviado ao serviço: {error}"
        }
        Msg::AppearanceOnlySaved => {
            "Aparência salva localmente. Ajustes do serviço não confirmados: {error}"
        }
        Msg::SettingsSavePending => {
            "Aguardando o salvamento anterior. Tente de novo após a resposta do serviço."
        }
        Msg::CfgDaemonAutostart => "Iniciar ao entrar",
        Msg::CfgDaemonAutostartHint => {
            "Inicia o serviço ao entrar para retomar a fila sem abrir a TUI. Entra em vigor imediatamente, sem salvar."
        }
        Msg::CfgDaemonBindAddress => "Endereço de escuta do serviço",
        Msg::CfgDaemonPort => "Porta do serviço",
        Msg::CfgDaemonBrowseRoot => "Raiz de navegação do serviço",
        Msg::CfgMakemkvconPath => "Executável do MakeMKV",
        Msg::CfgStagingDirectory => "Pasta temporária do disco",
        Msg::CfgCrop => "Cortar barras pretas",
        Msg::CfgDeinterlace => "Desentrelaçar",
        Msg::CfgInverseTelecine => "Telecine inverso",
        Msg::CfgDiscRipsOnly => "Corte e filtros só em discos",
        Msg::CfgDeleteProcessedSource => "Excluir original após filtros",
        Msg::DeleteProcessedSourceWarning => {
            "O VMAF compara com o original após o mesmo corte ou desentrelaçamento. Não avalia se o corte ou o desentrelaçamento foi correto."
        }
        Msg::CfgDeleteHdr10PlusSource => "Excluir originais HDR10+",
        Msg::DeleteHdr10PlusSourceWarning => {
            "O AV1 não mantém os metadados dinâmicos HDR10+. Excluir o original elimina esses dados para sempre."
        }
        Msg::Hdr10PlusDroppedHint => "A saída não mantém os metadados dinâmicos HDR10+.",
        Msg::InverseTelecineHint => {
            "Restaura os quadros originais de filmes com telecine (DVD NTSC) em vez de desentrelaçar. Requer Desentrelaçar."
        }
        Msg::CfgDaemonAuthToken => "Token de acesso ao serviço",
        Msg::CfgDaemonAllowInsecureLan => "Permitir HTTP sem proteção na LAN",
        Msg::CfgDaemonBehindProxy => "Atrás de proxy reverso",
        Msg::DaemonLegacyConsent => {
            "O serviço estava desativado. Iniciá-lo pode retomar conversões salvas. Execute `av1converter --start` uma vez para continuar."
        }
        Msg::DaemonManualLan => {
            "O início automático requer endereço de loopback. Execute `av1converter --start` para escutar na rede."
        }
        Msg::DaemonListening => "Serviço escutando em",
        Msg::DaemonPublicHttp => {
            "Aviso: o serviço está exposto na rede por HTTP sem criptografia. Use HTTPS ou apenas uma rede confiável."
        }
        Msg::DaemonPublicHttpRefused => {
            "Recusada a escuta fora do loopback por HTTP sem criptografia. Para permitir, defina daemon.allow_insecure_lan = true ou use 127.0.0.1 com um proxy reverso HTTPS."
        }
        Msg::DaemonTokenGenerated => {
            "Não havia token de acesso forte. Um foi gerado e salvo na configuração, de onde o serviço o lê."
        }
        Msg::EncoderUnavailable => {
            "Aviso: esta versão do FFmpeg não tem o codificador escolhido. Toda codificação falhará."
        }
        Msg::ConfigUnreadableRefused => {
            "Falha ao ler config.toml. Corrija ou remova o arquivo e tente de novo"
        }
        Msg::DaemonShuttingDown => "Encerrando e interrompendo a codificação atual…",
        Msg::DaemonStarted => "Serviço iniciado em segundo plano",
        Msg::DaemonStartFailed => "Falha ao iniciar o serviço. Veja o registro em",
        Msg::DaemonAlreadyRunning => "O serviço já está em execução",
        Msg::DaemonRefusedTuiEncoding => {
            "A TUI (PID {pid}) está codificando. Aguarde o fim ou feche a TUI antes de iniciar o serviço."
        }
        Msg::DaemonRunning => "Serviço em execução",
        Msg::DaemonNotRunning => "O serviço não está em execução",
        Msg::DaemonStopped => "Serviço interrompido",
        Msg::DaemonStopFailed => "Falha ao parar o serviço:",
        Msg::DaemonStopHint => "Para parar: av1converter --stop",
        Msg::DaemonServiceInstalled => "O serviço iniciará ao entrar",
        Msg::DaemonServiceStillStarting => {
            "O serviço ainda está iniciando. Daqui a pouco, verifique com av1converter --status."
        }
        Msg::DaemonServiceUninstalled => "O serviço não iniciará mais ao entrar",
        Msg::DaemonServiceFailed => "Falha ao alterar o início automático ao entrar:",
        Msg::DaemonServiceUnsupported => {
            "O início ao entrar só é compatível com Linux (systemd) e macOS"
        }
        Msg::DaemonServiceLingerHint => {
            "Em uma máquina sem interface gráfica, execute: loginctl enable-linger $USER"
        }
        Msg::DaemonAutostartOn => "Inicia ao entrar",
        Msg::DaemonAutostartOff => "Não inicia ao entrar",
        Msg::ClearFinished => "Limpar concluídos",
        Msg::SelectFolderRecursive => "Selecionar pasta e subpastas",
        Msg::TracksLocked => "A codificação já começou. Não é possível mudar as faixas.",
        Msg::ApplyRemaining => "Aplicar aos demais",
        Msg::TracksApplied => "Aplicado a {n} arquivos",
        Msg::SelectAll => "Selecionar tudo",
        Msg::ClearAll => "Limpar tudo",
        Msg::RemovedFinished => "Tarefas concluídas removidas: {n}",
        Msg::NothingAdded => "Nada adicionado",
        Msg::RemoveFromQueue => "Remover da fila",
        Msg::GroupGeneral => "Geral",
        Msg::GroupQuality => "Qualidade",
        Msg::GroupPerformance => "Desempenho",
        Msg::GroupAudio => "Áudio",
        Msg::GroupDaemon => "Serviço",
        Msg::GroupVideo => "Imagem",
        Msg::PictureCropped => "corte para {width}×{height}",
        Msg::PictureDeinterlaced => "desentrelaçado",
        Msg::PictureInverseTelecined => "telecine invertido",
        Msg::GroupRateFactors => "Fatores de taxa",
        Msg::CfgOutputDirectory => "Pasta de saída",
        Msg::CfgSelectAllFallback => "Sem correspondência, marcar todas",
        Msg::CfgAudioModeOpus => "Converter para Opus",
        Msg::RestartRequired => "Requer reiniciar o serviço.",
        Msg::DeleteSourceWarning => {
            "Exclusão permanente do original se o vídeo passar no teste. A qualidade de áudio, legendas e metadados não é verificada."
        }
        Msg::BackToQueue => "Voltar à fila",
        Msg::ConfirmTracks => "Confirmar faixas",
        Msg::ErrOutsideBrowseRoot => "O caminho está fora da raiz de navegação definida.",
        Msg::ErrPathMissing => "O caminho não existe.",
        Msg::ErrNotVideoFile => "O arquivo não é um vídeo.",
        Msg::ErrNotDirectory => "O caminho não é uma pasta.",
        Msg::ErrReadDirectory => "Falha ao ler a pasta: {error}",
        Msg::ErrJobEncoding => "Este arquivo já está sendo codificado.",
        Msg::ErrJobNotEditable => "Este arquivo está em codificação ou já foi processado.",
        Msg::ErrTargetChanged => {
            "O codec de saída mudou nas configurações. Revise este arquivo novamente antes de codificar."
        }
        Msg::ErrJobRipping => "Este arquivo está sendo extraído do disco.",
        Msg::ErrExperimentalSource => {
            "O H.266 não aceita títulos de disco, remux nem este tipo de Dolby Vision. Escolha um codificador AV1 nas configurações para este arquivo."
        }
        Msg::ErrExperimentalDisc => {
            "Os títulos de disco só podem ser codificados em AV1. Conclua ou remova-os antes de escolher um codec experimental, ou escolha um codificador AV1 para extraí-los."
        }
        Msg::ErrCodecChecking => {
            "Ainda verificando se o FFmpeg consegue gravar {codec} em {container}. Tente novamente em instantes."
        }
        Msg::ErrCodecUnavailable => {
            "O FFmpeg do daemon não consegue gravar um arquivo {codec} válido em {container}. Instale uma versão compatível e reinicie o daemon, ou escolha outro formato."
        }
        Msg::EncoderSvtAv2 => "AV2 (experimental)",
        Msg::DescSvtAv2 => {
            "MP4 · CRF 120 · Apenas SDR. Reprodução limitada. Original mantido. Requer uma compilação compatível do FFmpeg com patches."
        }
        Msg::Av2Notice => {
            "AV2 (experimental) · MP4 · Apenas SDR. Reprodução limitada. Original mantido."
        }
        Msg::ErrAv2Source => "AV2 exige um arquivo SDR sem remux nem extração de disco.",
        Msg::ErrAv2Movie => "Falha na validação do MP4 AV2. Original mantido.",
        Msg::EncoderVvenc => "H.266 / VVC (experimental)",
        Msg::CfgVvcPreset => "Predefinição VVC",
        Msg::CfgVvcQp => "QP do VVC",
        Msg::DescVvenc => "Muito mais lento que AV1 e só às vezes menor. Nunca exclui o original.",
        Msg::DescVvcPreset => "0 é o mais rápido; 4 é o mais lento e comprime melhor. Padrão: 2.",
        Msg::DescVvcQp => {
            "Qualidade fixa de 0 a 63. Um valor menor dá mais qualidade e um arquivo maior. Padrão: 24."
        }
        Msg::ProbeChecking => "O daemon está verificando o que o FFmpeg dele consegue gravar.",
        Msg::ProbeMissingEncoder => "O FFmpeg do daemon não inclui este codificador.",
        Msg::ProbeDecodeFailed => {
            "O FFmpeg do daemon não consegue decodificar este formato, então o resultado não poderia ser verificado."
        }
        Msg::ProbeFailed => "Uma codificação de teste neste contêiner falhou no daemon.",
        Msg::VvcNotice => {
            "Codificação experimental H.266 / VVC: lenta e compatível com poucos players. O original é sempre mantido."
        }
        Msg::VvcDolbyVisionDropped => {
            "O H.266 não mantém Dolby Vision. A saída usa a imagem padrão contida neste arquivo."
        }
        Msg::VvcDolbyVisionToneMapped => {
            "O H.266 não mantém Dolby Vision. Este arquivo de perfil 5 é convertido para HDR10 na GPU e não é verificado com VMAF."
        }
        Msg::ErrScanRunning => "Já há outra busca recursiva em curso.",
        Msg::ErrScanDiscFirst => "Examine o disco antes de extrair.",
        Msg::ErrAutostartLocalOnly => {
            "Só é possível alterar o início automático na máquina que executa o serviço."
        }
        Msg::ErrIo => "Erro de E/S em '{operation}' em '{path}': {message}",
        Msg::ErrAnalysisFailed => "Falha na análise do vídeo: {message}",
        Msg::ErrConfigFailed => "Erro de configuração: {message}",
        Msg::ErrVmafFailed => "Falha ao calcular VMAF: {message}",
        Msg::ErrParseFailed => "Erro de interpretação em {context}: {message}",
        Msg::ErrCommandFailed => "Falha ao executar comando: {message}",
        Msg::ErrAnalysisPanicked => "A análise travou em {path}",
        Msg::ErrNoVideoStream => "O arquivo não contém fluxo de vídeo",
        Msg::ErrMissingDecoder => {
            "Este FFmpeg não decodifica {codec}. Instale uma versão completa e adicione o arquivo novamente"
        }
        Msg::ErrSourceChangedSinceAnalysis => {
            "O original mudou após a análise. Remova-o da fila e adicione-o novamente"
        }
        Msg::ErrSourceChangedWhilePreparing => {
            "O original mudou durante o preparo da tarefa. Remova-o da fila e adicione-o novamente"
        }
        Msg::ErrSourceHoldFailed => "Falha ao manter o original aberto: {error}",
        Msg::ErrOutputIsInput => {
            "O caminho de saída é igual ao de entrada. Verifique o sufixo e o contêiner"
        }
        Msg::ErrOutputExists => "O arquivo de saída já existe e não será sobrescrito",
        Msg::ErrOutputAppeared => {
            "O arquivo de saída surgiu durante a codificação e não será sobrescrito"
        }
        Msg::ErrEncodeShort => {
            "O FFmpeg indicou sucesso, mas parou {missing} s antes dos {duration} s do original"
        }
        Msg::ErrFfmpegFailed => "Falha do FFmpeg ({status})",
        Msg::ErrPathNotUtf8 => "Caminho de arquivo inválido em UTF-8: {path}",
        Msg::ErrEncodePanicked => "A codificação travou em {path}",
        Msg::Browse => "Procurar…",
        Msg::RemoveRipPrompt => "Remover esta tarefa? O arquivo extraído do disco será excluído.",
        Msg::ClearFinishedRipPrompt => {
            "Limpar tarefas concluídas? Os arquivos extraídos de discos dessas tarefas serão excluídos."
        }
        Msg::TerminalTooSmall => {
            "Terminal pequeno. Amplie para pelo menos {w} × {h}. Pressione q para sair."
        }
        Msg::DaemonVersionMismatch => {
            "Versão do serviço: {daemon}. Versão da TUI: {tui}. Execute `av1converter --restart`."
        }
        Msg::DaemonUnreachable => "O serviço está em execução, mas não responde em {addr}.",
        Msg::DaemonUnreachableRetrying => "Serviço inacessível. Tentando de novo…",
        Msg::DaemonTokenRejected => {
            "O serviço recusou o token da TUI. Confira `daemon.auth_token` no config.toml."
        }
        Msg::JobRemovedByDaemon => "Esta tarefa não está mais na fila do serviço.",
        Msg::TracksNotConfirmed => {
            "As alterações nas faixas não foram aplicadas. Reabra o arquivo e pressione Enter para aplicá-las."
        }
        Msg::NoAudioSelected => "Sem áudio selecionado: o vídeo ficará mudo.",
        Msg::DaemonRestartedEditDiscarded => {
            "O serviço reiniciou e a seleção de faixas foi descartada."
        }
        Msg::DaemonRequestFailed => "O serviço não respondeu: {error}",
        Msg::HostSettingsReadOnly => {
            "Ajustes do host só para leitura: o serviço vê esta TUI como cliente remoto."
        }
        Msg::DepsTitle => "Dependências",
        Msg::DepFfmpeg => "FFmpeg e FFprobe (8.0+)",
        Msg::DepHevc => "Decodificador HEVC (H.265)",
        Msg::DepH264 => "Decodificador H.264",
        Msg::DepVc1 => "Decodificador VC-1",
        Msg::DepSvtAv1 => "Codificador SVT-AV1",
        Msg::DepVmaf => "Verificação VMAF",
        Msg::DepOpus => "Conversão de áudio para Opus",
        Msg::DepLibplacebo => "libplacebo (tons do DV perfil 5)",
        Msg::DepMakemkv => "MakeMKV (extração de disco)",
        Msg::DepInstalled => "Instalado",
        Msg::DepMissing => "Ausente",
        Msg::DepCopyCommand => "Copiar comando",
        Msg::DepCopied => "Comando copiado para a área de transferência",
        Msg::DepNoCommand => {
            "Sem instalação por comando único nesta plataforma. Consulte a documentação"
        }
        Msg::Retry => "Tentar de novo",
        Msg::RetryAll => "Repetir tudo",
        Msg::RetryRefused => "Falha ao tentar de novo em {n} arquivo(s)",
        Msg::ErrJobNotEncoding => "Este arquivo não está em codificação.",
        Msg::SkipFile => "Pular arquivo atual",
        Msg::SkipFilePrompt => "Parar de codificar {file}? Os demais continuam.",
        Msg::CopyPath => "Copiar caminho de saída",
        Msg::PathCopied => "Caminho de saída copiado",
        Msg::FinishedWithErrors => "Concluído com erros",
        Msg::ApplyRemainingPrompt => {
            "Aplicar a este arquivo e a mais {n} e colocar na fila de codificação? As faixas são associadas pela posição."
        }
        Msg::ApplyRemainingDiffers => "Arquivos com faixas diferentes: {m}. Confira antes.",
        Msg::ValueNone => "Nenhum",
        Msg::DescRateFactorAuto => {
            "Ponto de partida da busca automática pelo maior CRF que atinge o limite VMAF."
        }
        Msg::ValueNotSet => "Não definido",
        Msg::ValueUnrestricted => "Sem restrição",
        Msg::ValueSystemTemp => "Pasta temporária do sistema",
        Msg::ValueAllTracks => "Todas as faixas",
        Msg::DescLanguage => "Idioma da interface e das mensagens do serviço.",
        Msg::DescEncoder => {
            "SVT-AV1 usa a CPU. Os demais exigem uma GPU compatível da NVIDIA, Intel ou AMD."
        }
        Msg::DescBorders => "Estilo dos cantos de painéis e diálogos.",
        Msg::DescSvtPreset => "0 é o mais lento e comprime melhor. 13 é o mais rápido. Padrão: 4.",
        Msg::DescNvencPreset => {
            "p1 é o mais rápido. p7 é o mais lento e oferece a melhor qualidade. Padrão: p4."
        }
        Msg::DescQualityPreset => {
            "Maior qualidade gera arquivos maiores. No perfil personalizado, ajuste cada resolução."
        }
        Msg::DescVmafEnabled => {
            "Compara cada saída com o original após codificar. Necessário para CRF automático e exclusão do original."
        }
        Msg::DescVmafThreshold => {
            "Nota mínima de 0 a 100 para a média e o pior quadro da amostra. Padrão: 90."
        }
        Msg::DescRateFactor => "Valores menores dão mais qualidade e arquivos maiores.",
        Msg::DescFilmGrain => "Intensidade do grão recriado, de 0 (desligado) a 50.",
        Msg::DescOutputSuffix => "Adicionado ao final dos nomes de saída.",
        Msg::DescOutputContainer => "Formato dos novos arquivos de saída.",
        Msg::DescSameDirectory => {
            "Salva cada saída junto ao original. Se desativado, usa a pasta de saída."
        }
        Msg::DescOutputDirectory => {
            "Pasta existente para saídas não salvas junto ao original. Extrações de disco sempre usam esta pasta."
        }
        Msg::DescTrackLanguages => {
            "Códigos de idioma separados por vírgulas, como eng, ita. Seleciona as faixas correspondentes."
        }
        Msg::DescSelectAllFallback => {
            "Sem correspondência, seleciona tudo. Se desativado, mantém só a primeira faixa de áudio e nenhuma legenda."
        }
        Msg::DescAudioMode => "Modo inicial dos novos arquivos. Pode ser alterado por faixa.",
        Msg::DescOpusBitrate => {
            "Estéreo usa o dobro deste valor e 5.1 usa seis vezes o valor. Padrão: 64."
        }
        Msg::DescSkipOpus => "Copia as faixas Opus sem recodificar.",
        Msg::DescCrop => "Detecta e remove barras pretas.",
        Msg::DescDeinterlace => {
            "Detecta vídeo entrelaçado, comum em DVDs, e converte em quadros completos."
        }
        Msg::DescDiscRipsOnly => "Não corta nem desentrelaça os arquivos adicionados por você.",
        Msg::DescBindAddress => {
            "Endereço de escuta do serviço. 127.0.0.1 permite acesso só deste computador."
        }
        Msg::DescPort => "Porta de escuta do serviço. Padrão: 8399.",
        Msg::DescBrowseRoot => {
            "Só é possível listar e converter arquivos desta pasta. Obrigatória para acesso pela rede."
        }
        Msg::DescAccessToken => {
            "Senha para os clientes se conectarem ao serviço. Gerada automaticamente. Deixe em branco para manter a atual."
        }
        Msg::InsecureLanWarning => {
            "Se ativado em endereço de rede, outros dispositivos podem acessar o serviço e o token circula sem criptografia."
        }
        Msg::DescBehindProxy => {
            "Ative se um proxy reverso local encaminha ao serviço. Todos os clientes serão remotos. Mesmo aqui, Serviço e Disco ficam só para leitura. Para desativar, pare o serviço e edite config.toml."
        }
        Msg::DescMakemkvconPath => "Local do makemkvcon. Deixe em branco para busca automática.",
        Msg::DescStagingDirectory => "Onde os títulos extraídos aguardam a codificação.",
        Msg::EditValue => "Digitar valor",
        Msg::InvalidNumber => "Digite um número de {min} a {max}",
        Msg::InvalidWholeNumber => "Digite um inteiro de {min} a {max}",
        Msg::NextSection => "Próxima seção",
        Msg::PreviousSection => "Seção anterior",
        Msg::ShowHidden => "Mostrar ocultos",
        Msg::HideHidden => "Esconder ocultos",
        Msg::Search => "Buscar",
        Msg::RemoveFromList => "Remover da lista",
        Msg::WorkContinues => {
            "O trabalho continua em segundo plano. Execute av1converter para ver ou av1converter --stop para parar."
        }
        Msg::FinishingRequests => {
            "Aguardando o serviço aceitar as últimas alterações. Pressione Ctrl+C para parar de esperar."
        }
        Msg::ExitAppAllPrompt => {
            "Os ajustes não salvos e a seleção não confirmada de arquivos ou faixas serão perdidos. Sair mesmo assim?"
        }
        Msg::Help => "Ajuda",
        Msg::HelpShiftNote => "Use Shift para letras maiúsculas.",
        Msg::FirstLast => "Início / fim",
        Msg::TenRows => "Mover 10 linhas",
    }
}
