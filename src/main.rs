mod analyzer;
mod app;
mod config;
mod daemon;
mod disc;
mod encoder;
mod error;
mod i18n;
mod queue;
mod tracks;
mod ui;
mod utils;
mod verifier;

use app::{App, ConfirmAction, Screen, TrackFocus, settings::save_config};
use crossterm::{
    cursor::Show,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io::{self, IsTerminal, Write};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use crate::i18n::{Msg, t};

const USAGE: &str = "\
Usage: av1converter [OPTION]

  (no option)          start the interactive TUI
  --start              start the daemon in the background without opening the TUI
  --start-foreground   start the daemon in the foreground, logging to stdout
  --restart            stop the daemon gracefully, then start it again
  --stop               stop the background daemon
  --status             show whether the daemon is running
  --install-service    start the daemon at login (Linux/macOS)
  --uninstall-service  stop starting the daemon at login
  --scan-discs         list optical drives and the titles on the loaded disc
  --purge              delete configuration and daemon state after confirmation
  --help               show this help
  --version            show the version

Legacy aliases: --daemon is --start; --daemon-foreground is --start-foreground
";

#[derive(Debug, PartialEq)]
enum Cli {
    Tui,
    Start,
    StartForeground,
    Restart,
    Stop,
    Status,
    InstallService,
    UninstallService,
    ScanDiscs,
    Purge,
    Help,
    Version,
}

const FLAGS: &[&str] = &[
    "--start",
    "--start-foreground",
    "--restart",
    "--daemon",
    "--daemon-foreground",
    "--stop",
    "--status",
    "--install-service",
    "--uninstall-service",
    "--scan-discs",
    "--purge",
    "--help",
    "-h",
    "--version",
    "-V",
];

fn parse_flag(arg: &str) -> Option<Cli> {
    Some(match arg {
        "--start" | "--daemon" => Cli::Start,
        "--start-foreground" | "--daemon-foreground" => Cli::StartForeground,
        "--restart" => Cli::Restart,
        "--stop" => Cli::Stop,
        "--status" => Cli::Status,
        "--install-service" => Cli::InstallService,
        "--uninstall-service" => Cli::UninstallService,
        "--scan-discs" => Cli::ScanDiscs,
        "--purge" => Cli::Purge,
        "--help" | "-h" => Cli::Help,
        "--version" | "-V" => Cli::Version,
        _ => return None,
    })
}

fn parse_cli(args: impl IntoIterator<Item = impl AsRef<str>>) -> Result<Cli, String> {
    let mut args = args.into_iter();
    let Some(first) = args.next() else {
        return Ok(Cli::Tui);
    };
    let first = first.as_ref();
    let Some(cli) = parse_flag(first) else {
        return Err(unknown_arg_message(first));
    };
    if let Some(extra) = args.next() {
        return Err(format!(
            "Unexpected extra argument: {}\n{USAGE}",
            extra.as_ref()
        ));
    }
    Ok(cli)
}

fn unknown_arg_message(arg: &str) -> String {
    match suggest_flag(arg) {
        Some(flag) => format!("Unknown argument: {arg}\nDid you mean `{flag}`?\n{USAGE}"),
        None => format!("Unknown argument: {arg}\n{USAGE}"),
    }
}

fn suggest_flag(arg: &str) -> Option<&'static str> {
    if arg.len() < 2 {
        return None;
    }
    let mut best: Option<(&'static str, usize)> = None;
    for flag in FLAGS {
        let d = edit_distance(arg, flag);
        if (1..=2).contains(&d) && best.is_none_or(|(_, bd)| d < bd) {
            best = Some((flag, d));
        }
    }
    best.map(|(flag, _)| flag)
}

fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, &ca) in a.iter().enumerate() {
        let mut curr = vec![i + 1];
        for (j, &cb) in b.iter().enumerate() {
            curr.push(if ca == cb {
                prev[j]
            } else {
                1 + prev[j].min(prev[j + 1]).min(curr[j])
            });
        }
        prev = curr;
    }
    prev[b.len()]
}

/// Opening the TUI is not consent to expose a listener or resume disabled work.
fn check_implicit_start(
    config: &config::AppConfig,
    legacy_enabled: Option<bool>,
    queue: &std::path::Path,
) -> Result<(), String> {
    if config.daemon.binds_publicly() {
        return Err(t(config.language, Msg::DaemonManualLan).to_owned());
    }
    if legacy_enabled == Some(false)
        && [queue, &queue.with_extension("json.bak")]
            .iter()
            .any(|path| !matches!(path.try_exists(), Ok(false)))
    {
        return Err(t(config.language, Msg::DaemonLegacyConsent).to_owned());
    }
    Ok(())
}

/// The launcher and the owner both check permission before any writes.
fn daemon_config(implicit: bool) -> Result<(config::AppConfig, bool), String> {
    let (config, legacy) = config::AppConfig::load_for_daemon()?;
    let lang = config.language;
    if implicit {
        check_implicit_start(&config, legacy, &daemon::lifecycle::queue_file())?;
    }
    if let Some(pid) = daemon::lifecycle::tui_encoding_pid() {
        return Err(t(lang, Msg::DaemonRefusedTuiEncoding).replace("{pid}", &pid.to_string()));
    }
    if config.daemon.refuses_public_bind() {
        return Err(t(lang, Msg::DaemonPublicHttpRefused).to_owned());
    }
    config.resolved_browse_root()?;
    Ok((config, legacy.is_some()))
}

/// The launcher only reads config. The owner checks it again under the PID lock.
fn run_daemon_entry(foreground: bool) -> io::Result<()> {
    if foreground {
        let _pid_guard = daemon::lifecycle::write_pid_file()?;
        let implicit = std::env::var(daemon::lifecycle::IMPLICIT_START).as_deref() == Ok("1");
        let (mut config, migrate) = daemon_config(implicit).map_err(io::Error::other)?;
        let _log_guard = utils::init_daemon_logging();
        if !config::AppConfig::config_path().try_exists()? {
            config.encoder = config::encoder_detect::detect_encoder();
        }
        return daemon::run_daemon(config, migrate).map_err(io::Error::other);
    }
    let (config, _) = daemon_config(false).map_err(io::Error::other)?;
    let lang = config.language;
    if let Some(pid) = daemon::lifecycle::running_pid() {
        daemon::lifecycle::wait_for_owner()?;
        eprintln!("{} (PID {pid})", t(lang, Msg::DaemonAlreadyRunning));
        std::process::exit(1);
    }
    if config.daemon.binds_publicly() {
        eprintln!("{}", t(lang, Msg::DaemonPublicHttp));
    }
    match daemon::lifecycle::spawn_background(false) {
        Ok((pid, addr)) => {
            println!("{} (PID {pid})", t(lang, Msg::DaemonStarted));
            println!("{} http://{addr}", t(lang, Msg::DaemonListening));
            println!("{}", t(lang, Msg::DaemonStopHint));
            Ok(())
        }
        Err(e) => {
            eprintln!(
                "{} {} ({e})",
                t(lang, Msg::DaemonStartFailed),
                daemon::lifecycle::log_file().display()
            );
            std::process::exit(1);
        }
    }
}

/// `--stop`: signal the background daemon and wait for it to exit.
fn stop_daemon_entry() {
    let lang = config::AppConfig::load_existing().language;
    let Some(pid) = daemon::lifecycle::running_pid() else {
        println!("{}", t(lang, Msg::DaemonNotRunning));
        return;
    };
    stop_or_exit(pid, lang);
}

fn stop_or_exit(pid: u32, lang: i18n::Language) {
    match daemon::lifecycle::stop(pid) {
        Ok(()) => println!("{} (PID {pid})", t(lang, Msg::DaemonStopped)),
        Err(e) => {
            eprintln!("{} {e}", t(lang, Msg::DaemonStopFailed));
            std::process::exit(1);
        }
    }
}

/// `--restart`: stop a running daemon cleanly and start a fresh background
/// process. Like `--start`, this starts an inactive daemon too.
fn restart_daemon_entry() -> io::Result<()> {
    let (config, _) = daemon_config(false).map_err(io::Error::other)?;
    let lang = config.language;

    if let Some(pid) = daemon::lifecycle::running_pid() {
        stop_or_exit(pid, lang);
    }

    run_daemon_entry(false)
}

/// `--status`: report whether the background daemon is running.
fn daemon_status_entry() {
    let config = config::AppConfig::load_existing();
    let lang = config.language;
    match daemon::lifecycle::running_pid() {
        Some(pid) => {
            if let Some(bound) = daemon::lifecycle::running_listen() {
                println!("{} (PID {pid})", t(lang, Msg::DaemonRunning));
                println!("{} http://{bound}", t(lang, Msg::DaemonListening));
            } else {
                println!("{} (PID {pid})", t(lang, Msg::DaemonServiceStillStarting));
            }
        }
        None => println!("{}", t(lang, Msg::DaemonNotRunning)),
    }
    if daemon::service::supported() {
        println!(
            "{}",
            t(
                lang,
                if daemon::service::installed() {
                    Msg::DaemonAutostartOn
                } else {
                    Msg::DaemonAutostartOff
                }
            )
        );
    }
}

/// `--install-service`: write a user unit/plist and start the daemon now.
fn install_service_entry() {
    if !daemon::service::supported() {
        let lang = config::AppConfig::load_existing().language;
        eprintln!("{}", t(lang, Msg::DaemonServiceUnsupported));
        std::process::exit(1);
    }
    let (config, _) = match daemon_config(false) {
        Ok(loaded) => loaded,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let lang = config.language;
    match daemon::service::install() {
        Ok(outcome) => {
            println!("{}", t(lang, Msg::DaemonServiceInstalled));
            println!(
                "{} {}",
                t(lang, Msg::DaemonListening),
                daemon::listen_url(&config)
            );
            if outcome.still_starting {
                println!("{}", t(lang, Msg::DaemonServiceStillStarting));
            }
            if outcome.linger_hint {
                println!("{}", t(lang, Msg::DaemonServiceLingerHint));
            }
        }
        Err(e) => {
            eprintln!("{} {e}", t(lang, Msg::DaemonServiceFailed));
            std::process::exit(1);
        }
    }
}

/// `--uninstall-service`: remove the user unit/plist and stop the daemon.
fn uninstall_service_entry() {
    let lang = config::AppConfig::load_existing().language;
    if !daemon::service::supported() {
        eprintln!("{}", t(lang, Msg::DaemonServiceUnsupported));
        std::process::exit(1);
    }
    match daemon::service::uninstall() {
        Ok(()) => println!("{}", t(lang, Msg::DaemonServiceUninstalled)),
        Err(e) => {
            eprintln!("{} {e}", t(lang, Msg::DaemonServiceFailed));
            std::process::exit(1);
        }
    }
}

/// `--scan-discs`: print every drive and the titles of each loaded disc, as
/// parsed from `MakeMKV`'s output. English, like `--help`.
fn scan_discs_entry() {
    let config = config::AppConfig::load_existing();
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let bin = match disc::find_makemkvcon(&config) {
        Ok(bin) => bin,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    println!("makemkvcon: {}", bin.display());

    let drives = match disc::list_drives(&bin, &cancel) {
        Ok(drives) => drives,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    for drive in &drives {
        println!(
            "\ndrive {}: {} [{}]",
            drive.id,
            drive.name,
            drive.disc_label.as_deref().unwrap_or("empty")
        );
        if drive.disc_label.is_none() {
            continue;
        }
        match disc::scan_titles(&bin, &disc::DiscSource::Drive(drive.clone()), &cancel) {
            Ok(scan) => {
                if let Some(kind) = scan.disc_type {
                    println!("  {kind}");
                }
                for title in scan.titles {
                    let chapters = if title.chapters > 0 {
                        format!("  {} chapters", title.chapters)
                    } else {
                        String::new()
                    };
                    println!(
                        "  title {:>2}  {}  {}{chapters}  {}",
                        title.id,
                        utils::format_duration(title.duration),
                        utils::format_file_size(title.size_bytes),
                        title.name
                    );
                    for track in &title.tracks {
                        println!("            {track}");
                    }
                }
            }
            Err(e) => eprintln!("  {e}"),
        }
    }
}

/// Directories `--purge` removes: config and daemon data, deduped. With no
/// `HOME`/`XDG_*` both fall back to `.` and resolve to the same path.
fn purge_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(dir) = config::AppConfig::config_path().parent() {
        dirs.push(dir.to_path_buf());
    }
    let data = daemon::lifecycle::data_dir();
    if !dirs.contains(&data) {
        dirs.push(data);
    }
    dirs
}

fn is_purge_yes(line: &str) -> bool {
    let line = line.trim();
    line.eq_ignore_ascii_case("y") || line.eq_ignore_ascii_case("yes")
}

/// `--purge`: delete configuration and daemon state after confirmation.
/// English, like `--help`. Does not load the config; loading creates a
/// missing file.
fn purge_entry() {
    if let Some(pid) = daemon::lifecycle::running_pid() {
        eprintln!(
            "The daemon is still running (PID {pid}). Stop it first with: av1converter --stop"
        );
        std::process::exit(1);
    }

    let had_service = daemon::service::installed();
    let existing: Vec<PathBuf> = purge_dirs()
        .into_iter()
        .filter(|dir| dir.exists())
        .collect();
    if existing.is_empty() {
        if had_service {
            uninstall_service_or_exit();
            println!("Removed the login service.");
        } else {
            println!("Nothing to delete.");
        }
        return;
    }

    println!("This will permanently delete:");
    for dir in &existing {
        println!("  {}", dir.display());
    }
    if had_service {
        println!("  the login service");
    }
    print!("Are you sure? [y/N] ");
    let _ = io::stdout().flush();

    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(_) if is_purge_yes(&line) => {}
        Ok(_) => {
            println!("Cancelled.");
            return;
        }
        Err(e) => {
            eprintln!("Could not read confirmation: {e}");
            std::process::exit(1);
        }
    }

    if had_service {
        uninstall_service_or_exit();
    }
    for dir in &existing {
        if let Err(e) = std::fs::remove_dir_all(dir) {
            eprintln!("Could not delete {}: {e}", dir.display());
            std::process::exit(1);
        }
        println!("Deleted {}", dir.display());
    }
}

fn uninstall_service_or_exit() {
    if let Err(e) = daemon::service::uninstall() {
        eprintln!("Could not remove the login service: {e}");
        std::process::exit(1);
    }
}

/// Authenticate and check the package version before entering raw mode.
fn first_snapshot(
    listen: SocketAddr,
    probe: impl FnOnce(
        SocketAddr,
    ) -> Result<daemon::client::RemoteSnapshot, daemon::client::ClientError>,
    lang: i18n::Language,
) -> Result<(SocketAddr, Box<daemon::client::RemoteSnapshot>), String> {
    use daemon::client::ClientError;
    let addr = daemon::client::attach_addr(listen);
    let mismatch = |version: &str| {
        Err(t(lang, Msg::DaemonVersionMismatch)
            .replace("{daemon}", version)
            .replace("{tui}", env!("CARGO_PKG_VERSION")))
    };
    match probe(addr) {
        Ok(snapshot) if snapshot.version == env!("CARGO_PKG_VERSION") => {
            Ok((addr, Box::new(snapshot)))
        }
        Ok(snapshot) => mismatch(&snapshot.version),
        Err(ClientError::Http { status: 404, .. } | ClientError::BadResponse(_)) => mismatch("?"),
        Err(ClientError::Http { status: 401, .. }) => {
            Err(t(lang, Msg::DaemonTokenRejected).to_owned())
        }
        Err(_) => Err(t(lang, Msg::DaemonUnreachable).replace("{addr}", &addr.to_string())),
    }
}

/// Only a new TUI launch can start a missing daemon.
fn connect_or_start() -> Result<
    (
        config::AppConfig,
        SocketAddr,
        Box<daemon::client::RemoteSnapshot>,
    ),
    String,
> {
    use daemon::lifecycle;
    let (pid, listen) = if let Some(pid) = lifecycle::running_pid() {
        (pid, lifecycle::wait_for_owner().map_err(|e| e.to_string())?)
    } else {
        let (config, _) = daemon_config(true)?;
        if !config::AppConfig::config_path().exists() {
            println!("{}", t(config.language, Msg::DetectingEncoder));
        }
        lifecycle::spawn_background(true).map_err(|e| {
            format!(
                "{} {} ({e})",
                t(config.language, Msg::DaemonStartFailed),
                lifecycle::log_file().display()
            )
        })?
    };
    let (config, _) = config::AppConfig::load_for_daemon()?;
    let (addr, first) = first_snapshot(
        listen,
        |addr| {
            daemon::client::DaemonClient::new(addr, config.daemon.auth_token.clone())
                .get("/api/snapshot")
                .and_then(daemon::client::parse_snapshot)
        },
        config.language,
    )?;
    tracing::info!("Attached to daemon PID {pid}, instance {}", first.instance);
    Ok((config, addr, first))
}

fn main() -> io::Result<()> {
    match parse_cli(
        std::env::args_os()
            .skip(1)
            .map(|arg| arg.to_string_lossy().into_owned()),
    ) {
        Ok(Cli::Tui) => {}
        Ok(Cli::Start) => return run_daemon_entry(false),
        Ok(Cli::StartForeground) => return run_daemon_entry(true),
        Ok(Cli::Restart) => return restart_daemon_entry(),
        Ok(Cli::Stop) => {
            stop_daemon_entry();
            return Ok(());
        }
        Ok(Cli::Status) => {
            daemon_status_entry();
            return Ok(());
        }
        Ok(Cli::InstallService) => {
            install_service_entry();
            return Ok(());
        }
        Ok(Cli::UninstallService) => {
            uninstall_service_entry();
            return Ok(());
        }
        Ok(Cli::ScanDiscs) => {
            scan_discs_entry();
            return Ok(());
        }
        Ok(Cli::Purge) => {
            purge_entry();
            return Ok(());
        }
        Ok(Cli::Help) => {
            print!("{USAGE}");
            return Ok(());
        }
        Ok(Cli::Version) => {
            println!("av1converter {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Err(msg) => {
            eprint!("{msg}");
            std::process::exit(2);
        }
    }

    let _log_guard = utils::init_logging();

    // Restore the terminal on a panic of the main thread. Worker-thread panics
    // go to the log and leave the running event loop's terminal untouched.
    let main_thread = std::thread::current().id();
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if std::thread::current().id() == main_thread {
            let _ = restore_terminal();
            original_hook(info);
        } else {
            tracing::error!("{info}");
        }
    }));

    let (config, addr, first) = connect_or_start().unwrap_or_else(|message| {
        eprintln!("{message}");
        std::process::exit(1);
    });

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    if let Err(e) = execute!(stdout, EnterAlternateScreen) {
        let _ = restore_terminal();
        return Err(e);
    }
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = match Terminal::new(backend) {
        Ok(terminal) => terminal,
        Err(e) => {
            let _ = restore_terminal();
            return Err(e);
        }
    };

    let mut app = create_app(config, addr, &first);
    if io::stdout().is_terminal() {
        spawn_terminal_watch();
    }
    let res = run_app(&mut terminal, &mut app);
    utils::remove_scratch_dir_if_empty();

    let restore = restore_terminal();
    let lang = app.config.language;
    if let Err(error) = app.finish_requests(|| println!("{}", t(lang, Msg::FinishingRequests))) {
        eprintln!("{error}");
    }
    res?;
    restore?;
    if let Some(note) = exit_note(&app) {
        println!("{note}");
    }
    Ok(())
}

/// What to print once the terminal is back: closing the TUI stops no work.
fn exit_note(app: &App) -> Option<&'static str> {
    (app.work_active() && !app.daemon_blocked()).then(|| t(app.config.language, Msg::WorkContinues))
}

/// Interval between checks that the TUI's terminal is still open.
const TERMINAL_CHECK_INTERVAL: Duration = Duration::from_millis(250);

/// Exit status of a TUI whose terminal closed, matching a process ended by
/// SIGHUP.
const TERMINAL_LOST_EXIT_STATUS: i32 = 129;

/// Starts a thread that ends the process once stdout stops being a terminal.
fn spawn_terminal_watch() {
    std::thread::spawn(move || {
        wait_for_terminal_loss(|| io::stdout().is_terminal(), TERMINAL_CHECK_INTERVAL);
        tracing::info!("Terminal closed, exiting");
        std::process::exit(TERMINAL_LOST_EXIT_STATUS);
    });
}

/// Returns once `is_terminal` reports false, checking every `interval`.
fn wait_for_terminal_loss(is_terminal: impl Fn() -> bool, interval: Duration) {
    while is_terminal() {
        std::thread::sleep(interval);
    }
}

fn create_app(
    config: config::AppConfig,
    addr: SocketAddr,
    first: &daemon::client::RemoteSnapshot,
) -> App {
    let token = config.daemon.auth_token.clone();
    let (events_tx, events) = std::sync::mpsc::channel();
    let requests = daemon::client::spawn(daemon::client::attached_client(addr, token), events_tx);
    App::attached(config, app::RemoteSession::new(requests, events), first)
}

/// Best-effort terminal restoration used by setup errors, runtime errors and
/// the panic hook. Leaves raw mode, the alternate screen and cursor hiding,
/// attempting every operation even when the first fails.
fn restore_terminal() -> io::Result<()> {
    let raw = disable_raw_mode();
    let screen = execute!(io::stdout(), LeaveAlternateScreen, Show);
    raw.and(screen)
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, app: &mut App) -> io::Result<()> {
    let started = std::time::Instant::now();
    loop {
        app.process_client_events();
        app.tick_message();
        app.animate(started.elapsed());

        terminal.draw(|f| ui::render(f, app))?;

        if event::poll(Duration::from_millis(100))?
            && let Event::Key(key) = event::read()?
            && matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat)
        {
            let compact = ui::terminal_too_small(app.current_screen, terminal.size()?.into());
            let control_c =
                key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c');
            if !compact
                || app.confirm_dialog.is_some()
                || key.code == KeyCode::Char('q')
                || control_c
            {
                let quit_request = control_c
                    || (compact && key.code == KeyCode::Char('q') && app.confirm_dialog.is_none());
                if quit_request {
                    app.request_exit();
                } else if !(app.is_typing() && is_shortcut_char(key)) {
                    handle_key(app, key.code);
                }
            }
        }

        if app.should_quit {
            return Ok(());
        }
    }
}

/// A character typed with either Control or Alt held. `AltGr`, which some
/// terminals report as Control+Alt, still counts as a plain character.
fn is_shortcut_char(key: event::KeyEvent) -> bool {
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    matches!(key.code, KeyCode::Char(_)) && control != alt
}

fn handle_key(app: &mut App, key: KeyCode) {
    if app.should_quit {
        return;
    }
    if app.help_open && app.confirm_dialog.is_none() {
        if matches!(
            key,
            KeyCode::Char('?' | 'q') | KeyCode::Esc | KeyCode::Enter
        ) {
            app.help_open = false;
        }
        return;
    }
    if app.daemon_blocked() && !allowed_while_unreachable(app, key) {
        return;
    }
    if app.confirm_dialog.is_some() {
        handle_confirm_dialog_key(app, key);
        return;
    }

    if app.dv_dialog.is_some() && app.current_screen == Screen::TrackConfig {
        handle_dv_dialog_key(app, key);
        return;
    }

    // Global quit shortcut, available on every screen. Suppressed while typing,
    // when 'q' is an ordinary character.
    if key == KeyCode::Char('q') && !app.is_typing() {
        app.request_exit();
        return;
    }
    if key == KeyCode::Char('?') && !app.is_typing() {
        app.help_open = true;
        return;
    }

    match &app.current_screen {
        Screen::Home => handle_home_key(app, key),
        Screen::FileExplorer => handle_explorer_key(app, key),
        Screen::FileConfirm => handle_file_confirm_key(app, key),
        Screen::DiscDrives | Screen::DiscTitles => handle_disc_key(app, key),
        Screen::TrackConfig => handle_track_config_key(app, key),
        Screen::Queue => handle_queue_key(app, key),
        Screen::Finish => handle_finish_key(app, key),
        Screen::Configuration => handle_config_key(app, key),
        Screen::Dependencies => handle_deps_key(app, key),
    }
}

/// Rows that the page keys move in lists without a detail pane.
const PAGE_ROWS: usize = 10;

/// Where `key` jumps to in a list of `len` rows, if it is a jump key. The page
/// keys count only when `paged`; elsewhere they scroll the details.
fn list_jump(key: KeyCode, cursor: usize, len: usize, paged: bool) -> Option<usize> {
    let last = len.saturating_sub(1);
    match key {
        KeyCode::Home => Some(0),
        KeyCode::End => Some(last),
        KeyCode::PageUp if paged => Some(cursor.saturating_sub(PAGE_ROWS)),
        KeyCode::PageDown if paged => Some((cursor + PAGE_ROWS).min(last)),
        _ => None,
    }
}

fn handle_deps_key(app: &mut App, key: KeyCode) {
    let count = app.deps_report.len();
    if let Some(row) = list_jump(key, app.deps_selected, count, false) {
        app.deps_selected = row;
        return;
    }
    match key {
        KeyCode::Up | KeyCode::Char('k') if app.deps_selected > 0 => app.deps_selected -= 1,
        KeyCode::Down | KeyCode::Char('j') if app.deps_selected + 1 < count => {
            app.deps_selected += 1;
        }
        KeyCode::Esc => app.current_screen = Screen::Configuration,
        KeyCode::Char('y') => copy_dep_command(app),
        _ => {}
    }
}

/// Copy the selected dependency's install command.
fn copy_dep_command(app: &mut App) {
    let dep = app.deps_report.get(app.deps_selected);
    if let Some(command) = dep.and_then(|dep| dep.command) {
        copy_text(app, command, Msg::DepCopied);
    }
}

/// Copy `text` and say so with `copied`. When no clipboard utility is
/// available, the text itself becomes the message so it stays visible.
fn copy_text(app: &mut App, text: &str, copied: Msg) {
    if crate::utils::copy_to_clipboard(text) {
        app.set_timed_success(t(app.config.language, copied), 4);
    } else {
        app.set_message(text);
    }
}

/// Whether `key` may act while the attached daemon is blocked:
/// navigation, quitting, and answers to confirmations that send nothing to
/// the daemon.
fn allowed_while_unreachable(app: &App, key: KeyCode) -> bool {
    let local_confirm = matches!(
        app.confirm_dialog,
        Some((
            ConfirmAction::ExitApp | ConfirmAction::DiscardConfigChanges,
            _
        ))
    );
    local_confirm
        || (key == KeyCode::Char('?') && !app.is_typing())
        // Searching only moves the cursor.
        || (app.current_screen == Screen::FileExplorer
            && app.confirm_dialog.is_none()
            && (key == KeyCode::Char('/') || app.explorer_search.is_some()))
        || matches!(
            key,
            KeyCode::Up
                | KeyCode::Down
                | KeyCode::Left
                | KeyCode::Right
                | KeyCode::Tab
                | KeyCode::BackTab
                | KeyCode::Home
                | KeyCode::End
                | KeyCode::PageUp
                | KeyCode::PageDown
                | KeyCode::Esc
                | KeyCode::Char('q')
        )
}

fn handle_confirm_dialog_key(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Char('y' | 'Y') => {
            if let Some((action, _)) = app.confirm_dialog.take() {
                execute_confirm_action(app, action);
            }
        }
        KeyCode::Char('n' | 'N') | KeyCode::Esc => {
            app.confirm_dialog = None;
        }
        KeyCode::Left | KeyCode::Char('h') => {
            if let Some((_, sel)) = &mut app.confirm_dialog {
                *sel = true;
            }
        }
        KeyCode::Right | KeyCode::Char('l') => {
            if let Some((_, sel)) = &mut app.confirm_dialog {
                *sel = false;
            }
        }
        KeyCode::Enter => {
            if let Some((action, true)) = app.confirm_dialog.take() {
                execute_confirm_action(app, action);
            }
        }
        _ => {}
    }
}

fn handle_dv_dialog_key(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Up
        | KeyCode::Down
        | KeyCode::Left
        | KeyCode::Right
        | KeyCode::Tab
        | KeyCode::Char('h' | 'j' | 'k' | 'l') => {
            if let Some(sel) = &mut app.dv_dialog {
                *sel = 1 - *sel;
            }
        }
        KeyCode::Char('1') => {
            app.dv_dialog = Some(0);
            app.confirm_dv_dialog();
        }
        KeyCode::Char('2') => {
            app.dv_dialog = Some(1);
            app.confirm_dv_dialog();
        }
        KeyCode::Enter | KeyCode::Char(' ') => app.confirm_dv_dialog(),
        KeyCode::Esc => app.dismiss_dv_dialog(),
        KeyCode::Char('q') => app.request_exit(),
        _ => {}
    }
}

fn execute_confirm_action(app: &mut App, action: ConfirmAction) {
    // Confirming does nothing once the question no longer applies.
    if app.cancel_is_stale(action) {
        return;
    }
    match action {
        ConfirmAction::CancelEncoding => app.cancel_encoding(),
        ConfirmAction::CancelDisc => app.cancel_disc_operation(),
        ConfirmAction::ExitApp => app.should_quit = true,
        ConfirmAction::DiscardConfigChanges => {
            app.discard_settings();
            app.navigate_to_home();
        }
        ConfirmAction::CancelAnalysis => app.cancel_analysis(),
        ConfirmAction::NewConversion => app.new_conversion(),
        ConfirmAction::RemoveRip(index) => app.remove_job(index),
        ConfirmAction::ClearFinishedRips => app.clear_finished(),
        ConfirmAction::SkipFile(id) => app.skip_job(id),
        ConfirmAction::ApplyToRemaining(_) => app.apply_track_config_to_remaining(),
    }
}

fn handle_home_key(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Up | KeyCode::Char('k') if app.home_index > 0 => app.home_index -= 1,
        KeyCode::Down | KeyCode::Char('j') if app.home_index + 1 < ui::home::MENU_ITEMS => {
            app.home_index += 1;
        }
        KeyCode::Esc if app.can_return_to_queue() => app.navigate_to_queue(),
        KeyCode::Enter => match app.home_index {
            0 => app.navigate_to_explorer(false, false), // Open video file
            1 => app.navigate_to_explorer(true, false),  // Open folder
            2 => app.navigate_to_explorer(true, true),   // Open folder recursive
            3 => app.start_disc_flow(),                  // Rip DVD / Blu-ray
            4 => app.navigate_to_configuration(),        // Configuration
            5 => app.request_exit(),
            _ => {}
        },
        _ => {}
    }
}

/// Drive and title selection. Esc during a scan cancels it and steps back.
fn handle_disc_key(app: &mut App, key: KeyCode) {
    if app.disc_state == app::DiscState::Cancelling {
        return;
    }
    // While drives are still being discovered the list is empty, only Esc
    // acts, and Enter does not reach the folder row.
    if app.disc_state == app::DiscState::Discovering {
        if key == KeyCode::Esc {
            app.leave_disc_screen();
        }
        return;
    }

    let (cursor, len) = app.disc_position();
    if let Some(row) = list_jump(key, cursor, len, false) {
        app.disc_move_to(row);
        return;
    }
    match key {
        KeyCode::Up | KeyCode::Char('k') => app.disc_move_up(),
        KeyCode::Down | KeyCode::Char('j') => app.disc_move_down(),
        KeyCode::PageUp => app.detail_scroll = app.detail_scroll.saturating_sub(1),
        KeyCode::PageDown => app.detail_scroll = app.detail_scroll.saturating_add(1),
        KeyCode::Esc => app.leave_disc_screen(),
        KeyCode::Char(' ') if app.current_screen == Screen::DiscTitles => app.toggle_disc_title(),
        KeyCode::Char('a') if app.current_screen == Screen::DiscTitles => {
            app.toggle_all_disc_titles();
        }
        KeyCode::Enter => match app.current_screen {
            Screen::DiscDrives => app.scan_disc(app.disc_drive_cursor),
            _ => app.start_disc_rip(),
        },
        _ => {}
    }
}

fn handle_explorer_key(app: &mut App, key: KeyCode) {
    if app.folder_scan_active() {
        if key == KeyCode::Esc {
            app.cancel_folder_scan();
        }
        return;
    }
    app.clear_message();
    if app.explorer_search.is_some() {
        match key {
            KeyCode::Esc => app.end_explorer_search(false),
            KeyCode::Enter => app.end_explorer_search(true),
            KeyCode::Up => app.step_explorer_search(false),
            KeyCode::Down => app.step_explorer_search(true),
            KeyCode::Backspace => app.edit_explorer_search(|text| {
                text.pop();
            }),
            KeyCode::Char(c) => app.edit_explorer_search(|text| text.push(c)),
            _ => {}
        }
        return;
    }
    if let Some(row) = list_jump(key, app.explorer_index, app.dir_entries.len(), true) {
        app.explorer_move_to(row);
        return;
    }

    match key {
        KeyCode::Esc => {
            if app.selection_mode == app::SelectionMode::DiscFolder {
                app.current_screen = Screen::DiscDrives;
            } else if app.selection_mode == app::SelectionMode::SettingFolder {
                app.current_screen = Screen::Configuration;
            } else {
                app.navigate_to_home();
            }
        }
        KeyCode::Char('/') => app.start_explorer_search(),
        KeyCode::Char('.') => app.toggle_hidden(),
        KeyCode::Up | KeyCode::Char('k') => app.explorer_move_up(),
        KeyCode::Down | KeyCode::Char('j') => app.explorer_move_down(),
        KeyCode::Enter => match app.selection_mode {
            app::SelectionMode::File => app.select_explorer_entry(),
            app::SelectionMode::DiscFolder
                if app
                    .dir_entries
                    .get(app.explorer_index)
                    .is_some_and(|entry| disc::is_iso(&entry.path)) =>
            {
                app.select_explorer_entry();
            }
            app::SelectionMode::Folder
            | app::SelectionMode::FolderRecursive
            | app::SelectionMode::DiscFolder
            | app::SelectionMode::SettingFolder => app.enter_directory(),
        },
        KeyCode::Char(' ') => match app.selection_mode {
            app::SelectionMode::File => app.toggle_file_selection(),
            app::SelectionMode::Folder
            | app::SelectionMode::FolderRecursive
            | app::SelectionMode::DiscFolder
            | app::SelectionMode::SettingFolder => app.select_explorer_entry(),
        },
        _ => {}
    }
}

fn handle_file_confirm_key(app: &mut App, key: KeyCode) {
    let count = app.queue.jobs.len().saturating_sub(app.batch_start);
    if let Some(row) = list_jump(key, app.file_confirm_scroll, count, true) {
        app.file_confirm_scroll = row;
        return;
    }
    match key {
        KeyCode::Esc => app.cancel_file_confirm(),
        KeyCode::Enter => app.confirm_queued_files(),
        KeyCode::Char('x') | KeyCode::Delete => app.remove_reviewed_file(),
        KeyCode::Up | KeyCode::Char('k') if app.file_confirm_scroll > 0 => {
            app.file_confirm_scroll -= 1;
        }
        KeyCode::Down | KeyCode::Char('j') if app.file_confirm_scroll + 1 < count => {
            app.file_confirm_scroll += 1;
        }
        _ => {}
    }
}

#[allow(clippy::too_many_lines)]
fn handle_track_config_key(app: &mut App, key: KeyCode) {
    let Some(job) = app.current_config_job() else {
        if key == KeyCode::Esc {
            app.navigate_to_queue();
        }
        return;
    };

    let audio_count = job.audio_tracks.len();
    let subtitle_count = job.subtitle_tracks.len();

    if !app.is_track_configurable(app.queue.config_job_index) {
        match key {
            KeyCode::Esc => app.navigate_to_queue(),
            KeyCode::Left | KeyCode::Char('h') => app.step_track_config_job(false),
            KeyCode::Right | KeyCode::Char('l') => app.step_track_config_job(true),
            _ => {}
        }
        return;
    }

    match key {
        KeyCode::Char('A') => {
            if let Some(id) = app.open_job_id()
                && !app.other_waiting_jobs().is_empty()
            {
                app.confirm_dialog = Some((ConfirmAction::ApplyToRemaining(id), false));
            }
        }
        KeyCode::Esc => app.navigate_to_queue(),
        KeyCode::Left | KeyCode::Char('h') => app.step_track_config_job(false),
        KeyCode::Right | KeyCode::Char('l') => app.step_track_config_job(true),
        KeyCode::Tab => {
            app.track_focus = match app.track_focus {
                TrackFocus::Confirm if audio_count > 0 => TrackFocus::Audio,
                TrackFocus::Audio | TrackFocus::Confirm if subtitle_count > 0 => {
                    TrackFocus::Subtitle
                }
                TrackFocus::Audio | TrackFocus::Subtitle | TrackFocus::Confirm => {
                    TrackFocus::Confirm
                }
            };
        }
        KeyCode::BackTab => {
            app.track_focus = match app.track_focus {
                TrackFocus::Confirm if subtitle_count > 0 => TrackFocus::Subtitle,
                TrackFocus::Subtitle | TrackFocus::Confirm if audio_count > 0 => TrackFocus::Audio,
                TrackFocus::Audio | TrackFocus::Subtitle | TrackFocus::Confirm => {
                    TrackFocus::Confirm
                }
            };
        }
        KeyCode::Up | KeyCode::Char('k') => match app.track_focus {
            TrackFocus::Audio if app.audio_cursor > 0 => app.audio_cursor -= 1,
            TrackFocus::Subtitle if app.subtitle_cursor > 0 => app.subtitle_cursor -= 1,
            _ => {}
        },
        KeyCode::Down | KeyCode::Char('j') => match app.track_focus {
            TrackFocus::Audio if app.audio_cursor < audio_count.saturating_sub(1) => {
                app.audio_cursor += 1;
            }
            TrackFocus::Subtitle if app.subtitle_cursor < subtitle_count.saturating_sub(1) => {
                app.subtitle_cursor += 1;
            }
            _ => {}
        },
        KeyCode::Char(' ') => match app.track_focus {
            TrackFocus::Audio => {
                let cursor = app.audio_cursor;
                if let Some(job) = app.current_config_job_mut()
                    && let Some(track) = job.audio_tracks.get(cursor)
                {
                    let idx = track.index;
                    job.track_selection.toggle_audio(idx);
                }
            }
            TrackFocus::Subtitle => {
                let cursor = app.subtitle_cursor;
                if let Some(job) = app.current_config_job_mut()
                    && let Some(track) = job.subtitle_tracks.get(cursor)
                {
                    let idx = track.index;
                    job.track_selection.toggle_subtitle(idx);
                }
            }
            TrackFocus::Confirm => app.confirm_track_config(),
        },
        KeyCode::Char('a') => {
            if let Some(job) = app.current_config_job_mut() {
                let all_indices: Vec<usize> = job.audio_tracks.iter().map(|t| t.index).collect();
                if job.track_selection.audio_indices.len() == all_indices.len() {
                    job.track_selection.audio_indices.clear();
                    job.track_selection.audio_to_opus.clear();
                } else {
                    job.track_selection.audio_indices = all_indices;
                }
            }
        }
        KeyCode::Char('s') => {
            if let Some(job) = app.current_config_job_mut() {
                let all_indices: Vec<usize> = job.subtitle_tracks.iter().map(|t| t.index).collect();
                if job.track_selection.subtitle_indices.len() == all_indices.len() {
                    job.track_selection.subtitle_indices.clear();
                } else {
                    job.track_selection.subtitle_indices = all_indices;
                }
            }
        }
        KeyCode::Char('o') if app.track_focus == TrackFocus::Audio => {
            let cursor = app.audio_cursor;
            if let Some(job) = app.current_config_job_mut()
                && let Some(track) = job.audio_tracks.get(cursor)
            {
                let idx = track.index;
                job.track_selection.toggle_audio_opus(idx);
            }
        }
        KeyCode::Char('O') => {
            if let Some(job) = app.current_config_job_mut() {
                // All-or-nothing across the selected tracks: a second press
                // undoes the first.
                let selected = job.track_selection.audio_indices.clone();
                let all_opus = !selected.is_empty()
                    && selected.iter().all(|&i| job.track_selection.is_opus(i));
                for idx in selected {
                    job.track_selection.set_audio_opus(idx, !all_opus);
                }
            }
        }
        KeyCode::Char('r' | 'R') if !app.configures_experimental() => {
            let output_config = app.saved_config.output.clone();
            let live = app.session.live_codec;
            if let Some(job) = app.current_config_job_mut() {
                job.remux_only = !job.remux_only;
                job.generate_output_path(&output_config, live);
            }
            crate::queue::make_output_paths_unique(&mut app.queue.jobs);
            // Switching a DV job from remux to encode needs a DV decision
            app.maybe_open_dv_dialog();
        }
        KeyCode::Char('d' | 'D') if !app.configures_experimental() => app.reopen_dv_dialog(),
        KeyCode::Enter => app.confirm_track_config(),
        _ => {}
    }
}

fn handle_queue_key(app: &mut App, key: KeyCode) {
    if let Some(row) = list_jump(key, app.queue_cursor, app.queue.jobs.len(), false) {
        app.queue_cursor = row;
        app.detail_scroll = 0;
        return;
    }
    match key {
        KeyCode::Char('D') if app.can_cancel_disc() => {
            app.confirm_dialog = Some((ConfirmAction::CancelDisc, false));
        }
        KeyCode::Char('A') if app.analysis_active() => {
            app.confirm_dialog = Some((ConfirmAction::CancelAnalysis, false));
        }
        KeyCode::Char('E') if app.encoding_active => {
            app.confirm_dialog = Some((ConfirmAction::CancelEncoding, false));
        }
        KeyCode::Char('S') => {
            if let Some(id) = app.encoding_id() {
                app.confirm_dialog = Some((ConfirmAction::SkipFile(id), false));
            }
        }
        KeyCode::Char('r') if app.can_retry(app.queue_cursor) => app.retry_jobs(false),
        KeyCode::Char('R') if app.can_retry_all() => app.retry_jobs(true),
        KeyCode::Esc | KeyCode::Char('a') => app.navigate_to_home(),
        KeyCode::Up | KeyCode::Char('k') => app.queue_move_cursor(false),
        KeyCode::Down | KeyCode::Char('j') => app.queue_move_cursor(true),
        KeyCode::Char('K') => app.queue_move_selected_up(),
        KeyCode::Char('C') if app.can_clear_finished() => app.request_clear_finished(),
        KeyCode::Char('x') | KeyCode::Delete if app.can_remove_job(app.queue_cursor) => {
            if app.queue.jobs[app.queue_cursor].temporary {
                app.confirm_dialog = Some((ConfirmAction::RemoveRip(app.queue_cursor), false));
            } else {
                app.remove_job(app.queue_cursor);
            }
        }
        KeyCode::PageUp => app.detail_scroll = app.detail_scroll.saturating_sub(1),
        KeyCode::PageDown => app.detail_scroll = app.detail_scroll.saturating_add(1),
        // A title that finished ripping while an encode ran is waiting for its
        // tracks; Enter opens it.
        KeyCode::Enter if app.has_jobs_awaiting_config() => app.configure_next_job(),
        KeyCode::Char('t') if app.is_track_configurable(app.queue_cursor) => {
            app.navigate_to_track_config(app.queue_cursor);
        }
        KeyCode::Enter => app.navigate_to_finish(),
        _ => {}
    }
}

fn handle_finish_key(app: &mut App, key: KeyCode) {
    if let Some(row) = list_jump(key, app.finish_cursor, app.queue.jobs.len(), false) {
        app.finish_cursor = row;
        app.detail_scroll = 0;
        return;
    }
    match key {
        KeyCode::Esc => app.navigate_to_queue(),
        KeyCode::Char('r') if app.can_retry(app.finish_cursor) => app.retry_jobs(false),
        KeyCode::Char('R') if app.can_retry_all() => app.retry_jobs(true),
        KeyCode::Char('y') => {
            let job = app.queue.jobs.get(app.finish_cursor);
            let path = job.and_then(|job| job.finished_output());
            if let Some(path) = path.map(|path| path.to_string_lossy().into_owned()) {
                copy_text(app, &path, Msg::PathCopied);
            }
        }
        KeyCode::Up | KeyCode::Char('k') => app.finish_move_cursor(false),
        KeyCode::Down | KeyCode::Char('j') => app.finish_move_cursor(true),
        KeyCode::PageUp => app.detail_scroll = app.detail_scroll.saturating_sub(1),
        KeyCode::PageDown => app.detail_scroll = app.detail_scroll.saturating_add(1),
        KeyCode::Enter => {
            app.confirm_dialog = Some((ConfirmAction::NewConversion, false));
        }
        _ => {}
    }
}

fn handle_config_key(app: &mut App, key: KeyCode) {
    if app.config_edit_buffer.is_some() {
        match key {
            KeyCode::Enter => commit_config_edit(app),
            KeyCode::Esc => {
                app.config_edit_buffer = None;
                app.config_edit_cursor = 0;
            }
            KeyCode::Left => app.config_edit_cursor = app.config_edit_cursor.saturating_sub(1),
            KeyCode::Right => {
                let len = app
                    .config_edit_buffer
                    .as_deref()
                    .map_or(0, |value| value.chars().count());
                app.config_edit_cursor = (app.config_edit_cursor + 1).min(len);
            }
            KeyCode::Home => app.config_edit_cursor = 0,
            KeyCode::End => {
                app.config_edit_cursor = app
                    .config_edit_buffer
                    .as_deref()
                    .map_or(0, |value| value.chars().count());
            }
            KeyCode::Backspace => edit_config_backspace(app),
            KeyCode::Delete => edit_config_delete(app),
            KeyCode::Char(c) => edit_config_insert(app, c),
            _ => {}
        }
        return;
    }

    let config_item_count = ui::config_screen::visible_config_items(&app.config).len();
    if let Some(row) = list_jump(key, app.config_selected, config_item_count, false) {
        app.config_selected = row;
        return;
    }

    match key {
        KeyCode::Left | KeyCode::Right | KeyCode::Char('h' | 'l' | 'b') | KeyCode::Enter
            if app.daemon_blocked() || host_row_locked(app) => {}
        KeyCode::Esc => {
            if app.config_is_dirty() {
                app.confirm_dialog = Some((ConfirmAction::DiscardConfigChanges, false));
            } else {
                app.navigate_to_home();
            }
        }
        KeyCode::Up | KeyCode::Char('k') if app.config_selected > 0 => {
            app.config_selected -= 1;
        }
        KeyCode::Down | KeyCode::Char('j') if app.config_selected < config_item_count - 1 => {
            app.config_selected += 1;
        }
        KeyCode::Left | KeyCode::Char('h') => {
            adjust_config_value(app, app.config_selected, false);
        }
        KeyCode::Right | KeyCode::Char('l') => {
            adjust_config_value(app, app.config_selected, true);
        }
        KeyCode::Enter => {
            use crate::ui::config_screen::{ConfigItemKind, selected_config_item};
            if selected_config_item(app).is_some_and(|item| {
                matches!(item.kind, ConfigItemKind::Text | ConfigItemKind::Numeric)
            }) {
                start_config_edit(app);
            }
        }
        KeyCode::Tab | KeyCode::BackTab => {
            let forward = key == KeyCode::Tab;
            app.config_selected =
                ui::config_screen::adjacent_section(&app.config, app.config_selected, forward);
        }
        KeyCode::Char('d') => app.navigate_to_dependencies(),
        KeyCode::Char('s') => save_config(app),
        KeyCode::Char('b') => browse_config_folder(app),
        _ => {}
    }
}

/// Whether the selected Configuration row is a host setting the attached
/// daemon keeps read-only for this app.
fn host_row_locked(app: &App) -> bool {
    app.host_settings_read_only()
        && ui::config_screen::selected_config_item(app)
            .is_some_and(|item| ui::config_screen::is_host_field(item.field))
}

/// Open the folder explorer for the selected path setting.
fn browse_config_folder(app: &mut App) {
    use crate::ui::config_screen::{ConfigField, selected_config_item};
    let Some(item) = selected_config_item(app) else {
        return;
    };
    let start = match item.field {
        ConfigField::OutputDirectory => app.config.output.output_directory.clone(),
        ConfigField::DaemonBrowseRoot => Some(app.config.daemon.browse_root.clone()),
        ConfigField::DiscStagingDirectory => app.config.disc.staging_directory.clone(),
        _ => return,
    };
    app.browse_for_setting(start.as_deref());
}

/// Begin editing the currently selected text-editable config field.
fn start_config_edit(app: &mut App) {
    use crate::ui::config_screen::{ConfigField, selected_config_item};
    let Some(item) = selected_config_item(app) else {
        return;
    };
    let buffer = match item.field {
        ConfigField::OutputSuffix => app.config.output.suffix.clone(),
        ConfigField::OutputDirectory => app
            .config
            .output
            .output_directory
            .clone()
            .unwrap_or_default(),
        ConfigField::AudioLanguages => app.config.tracks.preferred_audio_languages.join(", "),
        ConfigField::SubtitleLanguages => app.config.tracks.preferred_subtitle_languages.join(", "),
        ConfigField::DaemonBindAddress => app.config.daemon.bind_address.clone(),
        ConfigField::DaemonPort => app.config.daemon.port.to_string(),
        ConfigField::DaemonBrowseRoot => app.config.daemon.browse_root.clone(),
        ConfigField::DaemonAuthToken => app.config.daemon.auth_token.clone(),
        ConfigField::DiscMakemkvconPath => {
            app.config.disc.makemkvcon_path.clone().unwrap_or_default()
        }
        ConfigField::DiscStagingDirectory => app
            .config
            .disc
            .staging_directory
            .clone()
            .unwrap_or_default(),
        field if ui::config_screen::number_range(field).is_some() => {
            ui::config_screen::get_config_value(&app.config, field, &app.appearance)
        }
        _ => return,
    };
    app.config_edit_cursor = buffer.chars().count();
    app.config_edit_buffer = Some(buffer);
}

/// Write the edit buffer back to the appropriate config field.
fn commit_config_edit(app: &mut App) {
    use crate::ui::config_screen::{ConfigField, selected_config_item};
    let Some(buf) = app.config_edit_buffer.clone() else {
        return;
    };
    let Some(item) = selected_config_item(app) else {
        return;
    };
    let value = buf.trim().to_string();
    match item.field {
        ConfigField::OutputSuffix => app.config.output.suffix = value,
        ConfigField::OutputDirectory => {
            app.config.output.output_directory = (!value.is_empty()).then_some(value);
        }
        ConfigField::AudioLanguages => {
            app.config.tracks.preferred_audio_languages = parse_lang_list(&value);
        }
        ConfigField::SubtitleLanguages => {
            app.config.tracks.preferred_subtitle_languages = parse_lang_list(&value);
        }
        ConfigField::DaemonBindAddress => {
            if value.parse::<std::net::IpAddr>().is_err() {
                app.set_timed_error(t(app.config.language, Msg::InvalidAddress), 5);
                return;
            }
            app.config.daemon.bind_address = value;
        }
        ConfigField::DaemonPort => {
            let Ok(port) = value.parse::<std::num::NonZeroU16>() else {
                app.set_timed_error(t(app.config.language, Msg::InvalidPort), 5);
                return;
            };
            app.config.daemon.port = port.get();
        }
        // An empty browse root turns confinement off; an empty token is
        // regenerated when the daemon starts.
        ConfigField::DaemonBrowseRoot => app.config.daemon.browse_root = value,
        ConfigField::DaemonAuthToken => app.config.daemon.auth_token = value,
        // Empty uses PATH and the platform installation location.
        ConfigField::DiscMakemkvconPath => {
            app.config.disc.makemkvcon_path = (!value.is_empty()).then_some(value);
        }
        // Empty means the system temp directory.
        ConfigField::DiscStagingDirectory => {
            app.config.disc.staging_directory = (!value.is_empty()).then_some(value);
        }
        field => {
            if let Some((min, max)) = ui::config_screen::number_range(field)
                && !set_typed_number(&mut app.config, field, &value, min..=max)
            {
                let message = if field == ConfigField::VmafThreshold {
                    Msg::InvalidNumber
                } else {
                    Msg::InvalidWholeNumber
                };
                let message = t(app.config.language, message)
                    .replace("{min}", &min.to_string())
                    .replace("{max}", &max.to_string());
                app.set_timed_error(&message, 5);
                return;
            }
        }
    }
    app.config_edit_buffer = None;
    app.config_edit_cursor = 0;
}

/// Store the number typed for `field` if it is within `range`. Only the VMAF
/// threshold takes decimals, after a point or a comma.
fn set_typed_number(
    config: &mut config::AppConfig,
    field: ui::config_screen::ConfigField,
    text: &str,
    range: std::ops::RangeInclusive<u16>,
) -> bool {
    use crate::ui::config_screen::ConfigField;
    if field == ConfigField::VmafThreshold {
        let range = f64::from(*range.start())..=f64::from(*range.end());
        let typed = text.replace(',', ".").parse::<f64>().ok();
        // `-0` equals zero, so the range alone would accept it.
        let Some(value) = typed.filter(|v| range.contains(v) && v.is_sign_positive()) else {
            return false;
        };
        config.quality.vmaf_threshold = value;
        return true;
    }
    let typed = text.parse().ok();
    let Some(value) = typed.filter(|value| range.contains(value)) else {
        return false;
    };
    if field == ConfigField::OpusBitratePerChannel {
        config.audio.opus_bitrate_per_channel = value;
    } else if let (Some(setting), Ok(value)) = (small_number_mut(config, field), value.try_into()) {
        *setting = value;
    }
    true
}

fn config_byte_index(value: &str, cursor: usize) -> usize {
    value
        .char_indices()
        .nth(cursor)
        .map_or(value.len(), |(index, _)| index)
}

fn edit_config_insert(app: &mut App, character: char) {
    let Some(buffer) = &mut app.config_edit_buffer else {
        return;
    };
    let index = config_byte_index(buffer, app.config_edit_cursor);
    buffer.insert(index, character);
    app.config_edit_cursor += 1;
}

fn edit_config_backspace(app: &mut App) {
    if app.config_edit_cursor == 0 {
        return;
    }
    let Some(buffer) = &mut app.config_edit_buffer else {
        return;
    };
    let start = config_byte_index(buffer, app.config_edit_cursor - 1);
    let end = config_byte_index(buffer, app.config_edit_cursor);
    buffer.replace_range(start..end, "");
    app.config_edit_cursor -= 1;
}

fn edit_config_delete(app: &mut App) {
    let Some(buffer) = &mut app.config_edit_buffer else {
        return;
    };
    let start = config_byte_index(buffer, app.config_edit_cursor);
    let end = config_byte_index(buffer, app.config_edit_cursor + 1);
    if start < end {
        buffer.replace_range(start..end, "");
    }
}

/// Parse a comma-separated language tag list like `"eng, ita"` into `["eng", "ita"]`.
fn parse_lang_list(s: &str) -> Vec<String> {
    s.split(',')
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect()
}

/// Login autostart is independent of opening the TUI.
fn apply_autostart(app: &App, enable: bool) {
    if !app.daemon_blocked() && !app.host_settings_read_only() {
        app.send_to_daemon(daemon::client::ClientRequest::ServiceSet(
            serde_json::json!({"enabled": enable}),
        ));
    }
}

#[allow(clippy::too_many_lines)]
fn adjust_config_value(app: &mut App, index: usize, increase: bool) {
    use crate::ui::config_screen::{ConfigField, visible_config_items};

    let Some(field) = visible_config_items(&app.config)
        .get(index)
        .map(|item| item.field)
    else {
        return;
    };

    let (min, max) = ui::config_screen::number_range(field).unwrap_or_default();
    match field {
        ConfigField::Theme => {
            app.preview_appearance(|draft| draft.theme = draft.theme.cycle(increase));
        }
        ConfigField::Icons => {
            app.preview_appearance(|draft| draft.icons = draft.icons.cycle(increase));
        }
        ConfigField::Borders => {
            app.preview_appearance(|draft| draft.borders = draft.borders.toggle());
        }
        ConfigField::Motion => app.preview_appearance(|draft| draft.motion = !draft.motion),
        ConfigField::Language => {
            app.config.language = app.config.language.cycle(increase);
        }
        ConfigField::Encoder => {
            let encoders = config::Encoder::ALL;
            let current = encoders
                .iter()
                .position(|e| *e == app.config.encoder)
                .unwrap_or(0);
            app.config.encoder = utils::cycle(&encoders, current, increase);
            app.clamp_settings_cursor();
        }
        ConfigField::VmafThreshold => {
            let delta = if increase { 1.0 } else { -1.0 };
            app.config.quality.vmaf_threshold =
                (app.config.quality.vmaf_threshold + delta).clamp(min.into(), max.into());
        }
        ConfigField::VmafEnabled => {
            app.config.quality.vmaf_enabled = !app.config.quality.vmaf_enabled;
        }
        ConfigField::DeleteSource => {
            app.config.quality.delete_source_on_success =
                !app.config.quality.delete_source_on_success;
        }
        ConfigField::CrfMode => {
            app.config.quality.crf_mode = app.config.quality.crf_mode.cycle(increase);
        }
        ConfigField::SvtPreset
        | ConfigField::VvcQp
        | ConfigField::VvcPreset
        | ConfigField::Preset(..) => {
            if let Some(value) = small_number_mut(&mut app.config, field) {
                if !increase {
                    *value = value.saturating_sub(1);
                } else if u16::from(*value) < max {
                    *value += 1;
                }
            }
        }
        ConfigField::NvencPreset => {
            let presets = crate::config::PerformanceConfig::NVENC_PRESETS;
            let current = presets
                .iter()
                .position(|p| *p == app.config.performance.nvenc_preset)
                .unwrap_or(3); // default to p4 index
            app.config.performance.nvenc_preset =
                utils::cycle(&presets, current, increase).to_string();
        }
        ConfigField::QualityPreset => cycle_quality_preset(app, increase),
        ConfigField::OutputContainer => {
            let containers = config::OutputConfig::CONTAINERS;
            let current = containers
                .iter()
                .position(|c| *c == app.config.output.container)
                .unwrap_or(0);
            app.config.output.container = utils::cycle(&containers, current, increase).to_string();
        }
        ConfigField::SameDirectory => {
            app.config.output.same_directory = !app.config.output.same_directory;
        }
        ConfigField::DaemonAllowInsecureLan => {
            app.config.daemon.allow_insecure_lan = !app.config.daemon.allow_insecure_lan;
        }
        ConfigField::DaemonBehindProxy => {
            app.config.daemon.behind_proxy = !app.config.daemon.behind_proxy;
        }
        ConfigField::DaemonAutostart => {
            apply_autostart(app, !daemon::service::installed());
        }
        ConfigField::AudioDefaultMode => {
            app.config.audio.default_mode = app.config.audio.default_mode.cycle(increase);
        }
        ConfigField::OpusBitratePerChannel => {
            let current = app.config.audio.opus_bitrate_per_channel;
            let next = if increase {
                current.saturating_add(8)
            } else {
                current.saturating_sub(8)
            };
            app.config.audio.opus_bitrate_per_channel = next.clamp(min, max);
        }
        ConfigField::SkipAlreadyOpus => {
            app.config.audio.skip_already_opus = !app.config.audio.skip_already_opus;
        }
        ConfigField::VideoCrop => {
            app.config.video.crop = !app.config.video.crop;
        }
        ConfigField::VideoDeinterlace => {
            app.config.video.deinterlace = !app.config.video.deinterlace;
        }
        ConfigField::VideoInverseTelecine => {
            app.config.video.inverse_telecine = !app.config.video.inverse_telecine;
        }
        ConfigField::VideoDiscRipsOnly => {
            app.config.video.disc_rips_only = !app.config.video.disc_rips_only;
        }
        ConfigField::VideoDeleteProcessedSource => {
            app.config.video.delete_processed_source = !app.config.video.delete_processed_source;
        }
        ConfigField::VideoDeleteHdr10PlusSource => {
            app.config.video.delete_hdr10plus_source = !app.config.video.delete_hdr10plus_source;
        }
        ConfigField::SelectAllFallback => {
            app.config.tracks.select_all_fallback = !app.config.tracks.select_all_fallback;
        }
        // Text fields are edited via Enter, not ← →
        ConfigField::OutputSuffix
        | ConfigField::OutputDirectory
        | ConfigField::AudioLanguages
        | ConfigField::SubtitleLanguages
        | ConfigField::DaemonBindAddress
        | ConfigField::DaemonPort
        | ConfigField::DaemonBrowseRoot
        | ConfigField::DaemonAuthToken
        | ConfigField::DiscMakemkvconPath
        | ConfigField::DiscStagingDirectory => {}
    }
}

/// Cycle the overall quality preset and apply its per-tier values.
///
/// `Low`/`Medium`/`High` overwrite the per-tier presets; `Custom` brings back
/// the values it had when it was last left. Toggling visibility of the RF rows
/// can shrink the list, and the selection index is clamped afterward.
fn cycle_quality_preset(app: &mut App, increase: bool) {
    if app.config.quality_preset == config::QualityPreset::Custom {
        app.custom_presets = Some(app.config.presets.clone());
    }
    let next = app.config.quality_preset.cycle(increase);
    app.config.quality_preset = next;
    if let Some(presets) = next.presets().or_else(|| app.custom_presets.take()) {
        app.config.presets = presets;
    }
    app.clamp_settings_cursor();
}

/// Select the mutable preset for a resolution tier.
fn preset_for_tier_mut(
    presets: &mut config::EncodingPresetsConfig,
    tier: ui::config_screen::PresetTier,
) -> &mut config::EncodingPreset {
    use crate::ui::config_screen::PresetTier;
    match tier {
        PresetTier::Sd => &mut presets.sd,
        PresetTier::Hd => &mut presets.hd,
        PresetTier::FullHd => &mut presets.full_hd,
        PresetTier::FullHdHdr => &mut presets.full_hd_hdr,
        PresetTier::FullHdDv => &mut presets.full_hd_dv,
        PresetTier::Uhd => &mut presets.uhd,
        PresetTier::UhdHdr => &mut presets.uhd_hdr,
        PresetTier::UhdDv => &mut presets.uhd_dv,
    }
}

/// The one-byte number behind `field`: an encoder's own setting or a per-tier
/// value.
fn small_number_mut(
    config: &mut config::AppConfig,
    field: ui::config_screen::ConfigField,
) -> Option<&mut u8> {
    use crate::ui::config_screen::{ConfigField, PresetMetric};
    let (tier, metric) = match field {
        ConfigField::SvtPreset => return Some(&mut config.performance.svt_preset),
        ConfigField::VvcQp => return Some(&mut config.vvc.qp),
        ConfigField::VvcPreset => return Some(&mut config.vvc.preset),
        ConfigField::Preset(tier, metric) => (tier, metric),
        _ => return None,
    };
    let preset = preset_for_tier_mut(&mut config.presets, tier);
    Some(match metric {
        PresetMetric::Crf => &mut preset.crf,
        PresetMetric::FilmGrain => &mut preset.film_grain,
        PresetMetric::NvencCq => &mut preset.nvenc_cq,
        PresetMetric::QsvQuality => &mut preset.qsv_quality,
        PresetMetric::AmfQuality => &mut preset.amf_quality,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use daemon::client::ClientError;

    #[test]
    fn unreachable_blocks_actions_and_recovers() {
        let (mut app, sent, events) = app::tests::attached_app();
        app.navigate_to_queue();
        for job in &mut app.queue.jobs {
            job.status = crate::queue::JobStatus::Ready;
        }
        events
            .send(daemon::client::ClientEvent::Unreachable("refused".into()))
            .unwrap();
        app.process_client_events();

        handle_key(&mut app, KeyCode::Delete);
        handle_key(&mut app, KeyCode::Char('C'));
        handle_key(&mut app, KeyCode::Char('a'));
        handle_key(&mut app, KeyCode::Down);

        assert!(sent.try_recv().is_err());
        assert_eq!(app.current_screen, Screen::Queue);
        assert!(app.confirm_dialog.is_none());
        assert_eq!(app.queue.jobs.len(), 2);
        assert_eq!(app.queue_cursor, 1);
        assert_eq!(
            app.message.as_deref(),
            Some(t(app.config.language, Msg::DaemonUnreachableRetrying))
        );

        events.send(daemon::client::ClientEvent::Reachable).unwrap();
        app.process_client_events();

        let remote = &app.session;
        assert!(remote.reachable);
    }

    #[test]
    fn cycling_the_quality_preset_brings_custom_values_back() {
        for forward in [true, false] {
            let mut app = app::tests::empty_app();
            app.config.quality_preset = config::QualityPreset::Custom;
            app.config.presets.uhd.crf = 41;
            let custom = app.config.presets.clone();
            for _ in 0..3 {
                cycle_quality_preset(&mut app, forward);
                assert_ne!(app.config.presets, custom);
            }
            cycle_quality_preset(&mut app, forward);
            assert_eq!(app.config.quality_preset, config::QualityPreset::Custom);
            assert_eq!(app.config.presets, custom);
        }
    }

    #[test]
    fn custom_values_set_aside_before_a_save_survive_a_later_discard() {
        use daemon::client::{ClientEvent, RequestKind};
        let (mut app, _sent, events) = app::tests::attached_app();
        app.config.quality_preset = config::QualityPreset::Custom;
        app.config.presets.uhd.crf = 41;
        let custom = app.config.presets.clone();
        cycle_quality_preset(&mut app, false);
        save_config(&mut app);
        events
            .send(ClientEvent::Reply {
                request: RequestKind::SettingsSet,
                result: Ok(serde_json::to_value(&app.config).unwrap()),
            })
            .unwrap();
        app.process_client_events();
        assert_eq!(app.saved_config.quality_preset, config::QualityPreset::High);

        // Values changed since that save go; the ones it set aside stay.
        cycle_quality_preset(&mut app, true);
        app.config.presets.uhd.crf = 30;
        cycle_quality_preset(&mut app, true);
        app.discard_settings();
        cycle_quality_preset(&mut app, true);

        assert_eq!(app.config.quality_preset, config::QualityPreset::Custom);
        assert_eq!(app.config.presets, custom);
    }

    #[test]
    fn discarded_custom_values_do_not_come_back() {
        let mut app = app::tests::empty_app();
        app.config.quality_preset = config::QualityPreset::High;
        app.config.presets = config::EncodingPresetsConfig::high();
        app.saved_config = app.config.clone();
        cycle_quality_preset(&mut app, true);
        assert_eq!(app.config.quality_preset, config::QualityPreset::Custom);
        app.config.presets.uhd.crf = 41;
        cycle_quality_preset(&mut app, true);

        app.discard_settings();
        cycle_quality_preset(&mut app, true);

        assert_eq!(app.config.quality_preset, config::QualityPreset::Custom);
        assert_eq!(app.config.presets, config::EncodingPresetsConfig::high());
    }

    /// An attached app on the Queue with two Ready jobs.
    fn attached_on_ready_queue() -> (
        App,
        std::sync::mpsc::Receiver<daemon::client::ClientRequest>,
        std::sync::mpsc::Sender<daemon::client::ClientEvent>,
    ) {
        let (mut app, sent, events) = app::tests::attached_app();
        app.navigate_to_queue();
        for job in &mut app.queue.jobs {
            job.status = crate::queue::JobStatus::Ready;
        }
        (app, sent, events)
    }

    #[test]
    fn queue_enter_skips_ready_jobs_but_t_edits_them() {
        let (mut app, _, _) = attached_on_ready_queue();
        app.encoding_active = false;
        app.queue.jobs[1].status = crate::queue::JobStatus::AwaitingConfig;
        handle_key(&mut app, KeyCode::Enter);
        assert_eq!(app.current_screen, Screen::TrackConfig);
        assert_eq!(app.queue.config_job_index, 1);

        app.navigate_to_queue();
        handle_key(&mut app, KeyCode::Up);
        handle_key(&mut app, KeyCode::Char('t'));
        assert_eq!(app.current_screen, Screen::TrackConfig);
        assert_eq!(app.queue.config_job_index, 0);
    }

    #[test]
    fn a_restarted_daemon_of_another_version_blocks_actions() {
        let (mut app, sent, events) = attached_on_ready_queue();
        let mut restarted =
            app::tests::snapshot_with(5, false, &["/nonexistent/a.mkv", "/nonexistent/b.mkv"]);
        restarted.version = "0.0.1-old".into();
        restarted.instance = 2;
        events
            .send(daemon::client::ClientEvent::Snapshot(Box::new(restarted)))
            .unwrap();
        app.process_client_events();

        handle_key(&mut app, KeyCode::Delete);

        assert!(sent.try_recv().is_err());
        assert_eq!(
            app.message.as_deref(),
            Some(
                t(app.config.language, Msg::DaemonVersionMismatch)
                    .replace("{daemon}", "0.0.1-old")
                    .replace("{tui}", env!("CARGO_PKG_VERSION"))
                    .as_str()
            )
        );
    }

    #[test]
    fn a_restart_into_another_version_closes_job_dialogs_and_the_track_edit() {
        let (mut app, sent, events) = attached_on_ready_queue();
        app.confirm_dialog = Some((ConfirmAction::RemoveRip(0), true));
        app.queue.config_job_index = 0;
        app.current_screen = Screen::TrackConfig;
        let mut restarted =
            app::tests::snapshot_with(5, false, &["/nonexistent/a.mkv", "/nonexistent/b.mkv"]);
        restarted.version = "0.0.1-old".into();
        restarted.instance = 2;
        events
            .send(daemon::client::ClientEvent::Snapshot(Box::new(restarted)))
            .unwrap();
        app.process_client_events();

        assert_eq!(app.confirm_dialog, None);
        assert_eq!(app.current_screen, Screen::Queue);
        let version_message = t(app.config.language, Msg::DaemonVersionMismatch)
            .replace("{daemon}", "0.0.1-old")
            .replace("{tui}", env!("CARGO_PKG_VERSION"));
        assert_eq!(app.message.as_deref(), Some(version_message.as_str()));

        handle_key(&mut app, KeyCode::Delete);

        assert!(sent.try_recv().is_err());
        assert_eq!(app.message.as_deref(), Some(version_message.as_str()));
    }

    #[test]
    fn a_rejected_token_blocks_actions() {
        let (mut app, sent, events) = attached_on_ready_queue();
        events
            .send(daemon::client::ClientEvent::TokenRejected)
            .unwrap();
        app.process_client_events();

        handle_key(&mut app, KeyCode::Delete);

        assert!(sent.try_recv().is_err());
        assert_eq!(
            app.message.as_deref(),
            Some(t(app.config.language, Msg::DaemonTokenRejected))
        );
    }

    #[test]
    fn new_conversion_on_finish_while_attached_clears_finished() {
        let (mut app, sent, _events) = app::tests::attached_app();
        app.queue.jobs[0].status = crate::queue::JobStatus::Done;
        app.current_screen = Screen::Finish;

        handle_key(&mut app, KeyCode::Enter);
        handle_key(&mut app, KeyCode::Char('y'));

        assert_eq!(app.current_screen, Screen::Home);
        assert_eq!(
            sent.try_iter().collect::<Vec<_>>(),
            vec![daemon::client::ClientRequest::ClearFinished(
                serde_json::json!({"confirm": false})
            )]
        );
    }

    #[test]
    fn the_remove_key_reaches_the_daemon_once_it_is_reachable_again() {
        let (mut app, sent, events) = app::tests::attached_app();
        app.navigate_to_queue();
        for job in &mut app.queue.jobs {
            job.status = crate::queue::JobStatus::Ready;
        }
        app.queue_cursor = 1;
        let remote = &app.session;
        let id = remote.ids[1];
        events
            .send(daemon::client::ClientEvent::Unreachable("refused".into()))
            .unwrap();
        events.send(daemon::client::ClientEvent::Reachable).unwrap();
        app.process_client_events();

        handle_key(&mut app, KeyCode::Delete);

        assert_eq!(
            sent.try_iter().collect::<Vec<_>>(),
            vec![
                daemon::client::ClientRequest::SettingsAccess,
                daemon::client::ClientRequest::Remove(id),
            ]
        );
    }

    fn select_config_row(app: &mut App, field: ui::config_screen::ConfigField) {
        app.config_selected = ui::config_screen::visible_config_items(&app.config)
            .iter()
            .position(|item| item.field == field)
            .unwrap();
    }

    fn read_only_attached_app() -> (
        App,
        std::sync::mpsc::Receiver<daemon::client::ClientRequest>,
        std::sync::mpsc::Sender<daemon::client::ClientEvent>,
    ) {
        let (mut app, sent, events) = app::tests::attached_app();
        events
            .send(daemon::client::ClientEvent::Reply {
                request: daemon::client::RequestKind::SettingsAccess,
                result: Ok(serde_json::json!({"local": false})),
            })
            .unwrap();
        app.process_client_events();
        app.current_screen = Screen::Configuration;
        (app, sent, events)
    }

    #[test]
    fn theme_preview_is_local_until_saved_and_can_be_discarded() {
        use config::appearance::Appearance;
        use ui::{config_screen::ConfigField, theme::Theme};
        let (mut app, sent, _events) = read_only_attached_app();
        let (other, _, _) = app::tests::attached_app();
        let config = app.config.clone();
        let jobs = app.session.ids.clone();
        let initial = app.palette;
        select_config_row(&mut app, ConfigField::Theme);
        handle_key(&mut app, KeyCode::Char('h'));
        assert_eq!(app.appearance.theme, Theme::TerminalDefault);
        handle_key(&mut app, KeyCode::Char('l'));
        assert!(!app.config_is_dirty());
        handle_key(&mut app, KeyCode::Right);
        assert_eq!(app.appearance.theme, Theme::CatppuccinMocha);
        assert!(app.config_is_dirty());
        assert!(!Appearance::path().exists());
        handle_key(&mut app, KeyCode::Char('d'));
        assert_eq!(app.current_screen, Screen::Dependencies);
        handle_key(&mut app, KeyCode::Esc);
        assert_eq!(app.current_screen, Screen::Configuration);
        handle_key(&mut app, KeyCode::Esc);
        assert!(matches!(
            app.confirm_dialog,
            Some((ConfirmAction::DiscardConfigChanges, false))
        ));
        handle_key(&mut app, KeyCode::Char('n'));
        assert_eq!(app.appearance.theme, Theme::CatppuccinMocha);
        handle_key(&mut app, KeyCode::Char('s'));
        assert!(!app.config_is_dirty());
        assert_eq!(Appearance::load().unwrap().theme, Theme::CatppuccinMocha);
        assert_eq!(other.appearance.theme, Theme::TokyoNight);
        assert_eq!(other.palette, initial);
        let (reopened, _, _) = app::tests::attached_app();
        assert_eq!(reopened.appearance.theme, Theme::CatppuccinMocha);
        assert_eq!(reopened.palette, app.palette);
        handle_key(&mut app, KeyCode::Left);
        app.encoding_active = true;
        handle_key(&mut app, KeyCode::Char('q'));
        assert!(matches!(
            app.confirm_dialog,
            Some((ConfirmAction::ExitApp, false))
        ));
        handle_key(&mut app, KeyCode::Esc);
        handle_key(&mut app, KeyCode::Esc);
        handle_key(&mut app, KeyCode::Char('y'));
        assert_eq!(app.current_screen, Screen::Home);
        assert_eq!(app.appearance.theme, Theme::CatppuccinMocha);
        assert_eq!(app.palette, reopened.palette);
        assert!(!app.config_is_dirty());
        assert_eq!(app.config, config);
        assert_eq!(app.session.ids, jobs);
        assert!(matches!(
            sent.try_recv(),
            Err(std::sync::mpsc::TryRecvError::Empty)
        ));
    }

    #[test]
    fn host_rows_are_read_only_for_a_remote_attach() {
        use ui::config_screen::ConfigField;
        let (mut app, sent, _events) = read_only_attached_app();
        let port = app.config.daemon.port;

        select_config_row(&mut app, ConfigField::DaemonPort);
        handle_key(&mut app, KeyCode::Enter);
        assert!(app.config_edit_buffer.is_none());
        handle_key(&mut app, KeyCode::Right);
        select_config_row(&mut app, ConfigField::DiscStagingDirectory);
        handle_key(&mut app, KeyCode::Char('b'));
        handle_key(&mut app, KeyCode::Enter);

        assert_eq!(app.current_screen, Screen::Configuration);
        assert!(app.config_edit_buffer.is_none());
        assert_eq!(app.config.daemon.port, port);
        assert!(sent.try_recv().is_err());

        let language = app.config.language;
        select_config_row(&mut app, ConfigField::Language);
        handle_key(&mut app, KeyCode::Right);
        assert_ne!(app.config.language, language);
        select_config_row(&mut app, ConfigField::OutputSuffix);
        handle_key(&mut app, KeyCode::Enter);
        assert!(app.config_edit_buffer.is_some());
    }

    #[test]
    fn host_rows_stay_editable_for_a_local_attach() {
        let (mut app, _sent, _events) = app::tests::attached_app();
        app.current_screen = Screen::Configuration;
        select_config_row(&mut app, ui::config_screen::ConfigField::DaemonPort);
        handle_key(&mut app, KeyCode::Enter);
        assert!(app.config_edit_buffer.is_some());
        app.config_edit_buffer = Some("9234".to_owned());
        handle_key(&mut app, KeyCode::Enter);
        assert_eq!(app.config.daemon.port, 9234);
    }

    #[test]
    fn saving_settings_never_sends_a_blank_token() {
        let (mut app, sent, events) = app::tests::attached_app();
        app.current_screen = Screen::Configuration;
        app.config.daemon.auth_token = String::new();
        app.config.output.suffix = "_remote".into();

        save_config(&mut app);

        let requests: Vec<_> = sent.try_iter().collect();
        assert_eq!(requests.len(), 1);
        let daemon::client::ClientRequest::SettingsSet(body) = &requests[0] else {
            panic!("expected SettingsSet, got {requests:?}");
        };
        assert_eq!(body["output"]["suffix"], serde_json::json!("_remote"));
        assert!(body["daemon"].get("auth_token").is_none(), "{body}");
        assert!(body["daemon"].get("port").is_some());
        assert!(app.config_is_dirty());

        let mut saved = serde_json::to_value(&app.config).unwrap();
        saved["daemon"]["auth_token"] = serde_json::json!("");
        events
            .send(daemon::client::ClientEvent::Reply {
                request: daemon::client::RequestKind::SettingsSet,
                result: Ok(saved),
            })
            .unwrap();
        app.process_client_events();
        assert!(!app.config_is_dirty());
        assert_eq!(
            app.message.as_deref(),
            Some(t(app.config.language, Msg::SavedExclaim))
        );
    }

    #[test]
    fn saving_settings_sends_a_typed_token() {
        let (mut app, sent, _events) = app::tests::attached_app();
        app.config.daemon.auth_token = "x".repeat(40);

        save_config(&mut app);

        let requests: Vec<_> = sent.try_iter().collect();
        let [daemon::client::ClientRequest::SettingsSet(body)] = requests.as_slice() else {
            panic!("expected one SettingsSet, got {requests:?}");
        };
        assert_eq!(
            body["daemon"]["auth_token"],
            serde_json::json!("x".repeat(40))
        );
    }

    #[test]
    fn a_refused_save_keeps_the_edits() {
        let (mut app, _sent, events) = app::tests::attached_app();
        app.config.output.suffix = "_remote".into();
        save_config(&mut app);

        events
            .send(daemon::client::ClientEvent::Reply {
                request: daemon::client::RequestKind::SettingsSet,
                result: Err(ClientError::Http {
                    status: 400,
                    error: "invalid settings".into(),
                }),
            })
            .unwrap();
        app.process_client_events();

        assert!(app.config_is_dirty());
        assert_eq!(app.config.output.suffix, "_remote");
        assert_eq!(app.message.as_deref(), Some("invalid settings"));
    }

    #[test]
    fn autostart_while_attached_asks_the_daemon() {
        let (app, sent, _events) = app::tests::attached_app();

        apply_autostart(&app, true);
        apply_autostart(&app, false);

        assert_eq!(
            sent.try_iter().collect::<Vec<_>>(),
            vec![
                daemon::client::ClientRequest::ServiceSet(serde_json::json!({"enabled": true})),
                daemon::client::ClientRequest::ServiceSet(serde_json::json!({"enabled": false})),
            ]
        );
        assert!(!app.config_is_dirty());
    }

    #[test]
    fn autostart_sends_nothing_while_the_daemon_is_unreachable() {
        let (mut app, sent, events) = app::tests::attached_app();
        events
            .send(daemon::client::ClientEvent::Unreachable("refused".into()))
            .unwrap();
        app.process_client_events();

        apply_autostart(&app, true);

        assert!(sent.try_recv().is_err());
    }

    #[test]
    fn autostart_is_read_only_for_a_remote_attach() {
        let (mut app, sent, _events) = read_only_attached_app();
        if !daemon::service::supported() {
            return;
        }
        select_config_row(&mut app, ui::config_screen::ConfigField::DaemonAutostart);

        handle_key(&mut app, KeyCode::Right);

        assert!(sent.try_recv().is_err());
    }

    #[test]
    fn quitting_while_attached_does_not_ask_or_kill() {
        let (mut app, sent, _events) = app::tests::attached_app();
        app.encoding_active = true;
        app.navigate_to_queue();

        handle_key(&mut app, KeyCode::Char('q'));

        assert!(app.confirm_dialog.is_none());
        assert!(app.should_quit);
        assert!(sent.try_recv().is_err());
    }

    #[test]
    fn the_terminal_watch_returns_on_the_first_check_without_a_terminal() {
        let checks = std::sync::atomic::AtomicUsize::new(0);
        let is_terminal = || {
            let n = checks.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            n < 2
        };

        wait_for_terminal_loss(is_terminal, Duration::ZERO);

        assert_eq!(checks.load(std::sync::atomic::Ordering::SeqCst), 3);
    }

    #[test]
    fn an_unreachable_daemon_still_answers_the_exit_confirmation() {
        let (mut app, sent, events) = app::tests::attached_app();
        events
            .send(daemon::client::ClientEvent::Unreachable("refused".into()))
            .unwrap();
        app.process_client_events();
        app.config.output.suffix = "_x".into();
        handle_key(&mut app, KeyCode::Char('q'));
        assert!(!app.should_quit);

        handle_key(&mut app, KeyCode::Char('y'));

        assert!(app.should_quit);
        assert!(sent.try_recv().is_err());
    }

    #[test]
    fn an_unreachable_daemon_blocks_a_cancel_confirmation() {
        let (mut app, sent, events) = app::tests::attached_app();
        app.encoding_active = true;
        app.navigate_to_queue();
        events
            .send(daemon::client::ClientEvent::Unreachable("refused".into()))
            .unwrap();
        app.process_client_events();
        app.confirm_dialog = Some((ConfirmAction::CancelEncoding, false));

        handle_key(&mut app, KeyCode::Char('y'));
        handle_key(&mut app, KeyCode::Enter);

        assert!(matches!(
            app.confirm_dialog,
            Some((ConfirmAction::CancelEncoding, false))
        ));
        assert!(app.encoding_active);
        assert!(sent.try_recv().is_err());
    }

    #[test]
    fn quitting_while_attached_keeps_the_daemon_rips() {
        let root = std::env::temp_dir().join(format!("av1c-attached-quit-{}", std::process::id()));
        let file = disc::staging::staged_rip(&root, u32::MAX);
        let (mut app, _sent, _events) = app::tests::attached_app();
        app.config.disc.staging_directory = Some(root.to_string_lossy().into_owned());
        app.saved_config = app.config.clone();
        app.queue.jobs[0].path.clone_from(&file);
        app.queue.jobs[0].temporary = true;
        app.encoding_active = true;
        app.request_exit();
        assert!(app.should_quit);
        drop(app);

        assert!(file.exists());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn the_home_cursor_stops_on_the_last_menu_entry() {
        let mut app = app::tests::empty_app();
        for _ in 0..ui::home::MENU_ITEMS + 2 {
            handle_home_key(&mut app, KeyCode::Down);
        }
        assert_eq!(app.home_index, ui::home::MENU_ITEMS - 1);
    }

    #[test]
    fn no_args_starts_the_tui() {
        assert_eq!(parse_cli([] as [&str; 0]).unwrap(), Cli::Tui);
    }

    #[test]
    fn a_valid_flag_is_accepted() {
        assert_eq!(parse_cli(["--start"]).unwrap(), Cli::Start);
        assert_eq!(parse_cli(["--daemon"]).unwrap(), Cli::Start);
        assert_eq!(
            parse_cli(["--start-foreground"]).unwrap(),
            Cli::StartForeground
        );
        assert_eq!(
            parse_cli(["--daemon-foreground"]).unwrap(),
            Cli::StartForeground
        );
        assert_eq!(parse_cli(["--restart"]).unwrap(), Cli::Restart);
        assert_eq!(parse_cli(["--stop"]).unwrap(), Cli::Stop);
        assert_eq!(parse_cli(["--purge"]).unwrap(), Cli::Purge);
        assert_eq!(
            parse_cli(["--install-service"]).unwrap(),
            Cli::InstallService
        );
        assert_eq!(
            parse_cli(["--uninstall-service"]).unwrap(),
            Cli::UninstallService
        );
    }

    #[test]
    fn purge_confirmation_accepts_only_yes() {
        assert!(is_purge_yes("y"));
        assert!(is_purge_yes("Yes\n"));
        assert!(!is_purge_yes("n"));
        assert!(!is_purge_yes("\n"));
        assert!(!is_purge_yes("yeah"));
    }

    #[test]
    fn purge_dirs_are_unique() {
        let dirs = purge_dirs();
        assert_ne!(dirs, Vec::<PathBuf>::new());
        for (i, dir) in dirs.iter().enumerate() {
            assert!(
                !dirs[i + 1..].iter().any(|other| other == dir),
                "duplicate purge path {}",
                dir.display()
            );
        }
    }

    #[test]
    fn a_typo_suggests_the_closest_flag() {
        let err = parse_cli(["--stiop"]).unwrap_err();
        assert!(err.contains("Did you mean `--stop`"), "{err}");
    }

    #[test]
    fn extra_arguments_are_rejected() {
        let err = parse_cli(["--stop", "foo"]).unwrap_err();
        assert!(err.contains("Unexpected extra argument: foo"), "{err}");
    }

    #[test]
    fn a_one_character_argument_is_not_suggested_a_flag() {
        for arg in ["", "-", "x"] {
            let err = parse_cli([arg]).unwrap_err();
            assert!(err.contains(&format!("Unknown argument: {arg}")), "{err}");
            assert!(!err.contains("Did you mean"), "{err}");
        }
    }

    #[test]
    fn a_distant_unknown_flag_is_not_suggested() {
        let err = parse_cli(["--foo"]).unwrap_err();
        assert!(err.contains("Unknown argument: --foo"), "{err}");
        assert!(!err.contains("Did you mean"), "{err}");
    }

    #[test]
    fn starting_the_daemon_refuses_an_unreadable_config_and_leaves_it_alone() {
        let path = config::AppConfig::config_path();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let corrupt = b"[daemon\nenabled = tru\n";
        std::fs::write(&path, corrupt).unwrap();

        let error = config::AppConfig::load_for_daemon().unwrap_err();

        assert!(
            error.starts_with(t(
                config::AppConfig::default().language,
                Msg::ConfigUnreadableRefused
            )),
            "{error}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), corrupt);
        assert!(!path.with_extension("toml.bak").exists());

        std::fs::remove_file(&path).unwrap();
        assert_eq!(
            config::AppConfig::load_for_daemon().unwrap(),
            (config::AppConfig::default(), None)
        );
        assert!(!path.exists());
    }

    #[test]
    fn starting_the_daemon_with_an_invalid_browse_root_saves_nothing() {
        let on_disk = || std::fs::read(config::AppConfig::config_path()).unwrap();
        let mut config = config::AppConfig::default();
        let missing = std::env::temp_dir()
            .join(format!("av1c_no_such_root_{}", std::process::id()))
            .to_string_lossy()
            .into_owned();
        config.daemon.browse_root.clone_from(&missing);

        config.save().unwrap();
        let before = on_disk();
        let result = config.resolved_browse_root();

        assert_eq!(
            result,
            Err(t(config.language, Msg::BrowseRootInvalid).to_string())
        );
        assert_eq!(on_disk(), before);
        assert_eq!(config.daemon.browse_root, missing);
    }

    #[test]
    fn config_editor_changes_unicode_at_character_boundaries() {
        let mut app = app::tests::empty_app();
        app.config_edit_buffer = Some("åb".to_string());
        app.config_edit_cursor = 1;

        edit_config_insert(&mut app, '中');
        assert_eq!(app.config_edit_buffer.as_deref(), Some("å中b"));
        edit_config_backspace(&mut app);
        assert_eq!(app.config_edit_buffer.as_deref(), Some("åb"));
        edit_config_delete(&mut app);
        assert_eq!(app.config_edit_buffer.as_deref(), Some("å"));
    }

    #[test]
    fn invalid_daemon_port_stays_in_the_editor() {
        use crate::ui::config_screen::{ConfigField, visible_config_items};

        let mut app = app::tests::empty_app();
        let original = app.config.daemon.port;
        app.config_selected = visible_config_items(&app.config)
            .iter()
            .position(|item| item.field == ConfigField::DaemonPort)
            .unwrap();
        app.config_edit_buffer = Some("0".to_string());
        app.config_edit_cursor = 1;

        commit_config_edit(&mut app);

        assert_eq!(app.config.daemon.port, original);
        assert_eq!(app.config_edit_buffer.as_deref(), Some("0"));
        assert_eq!(app.message_kind, app::MessageKind::Error);
    }

    /// Settings with custom SVT-AV1 values and the cursor on `field`.
    fn settings_on(field: ui::config_screen::ConfigField) -> App {
        use ui::config_screen::{ConfigField, PresetMetric};
        let mut app = app::tests::empty_app();
        app.clear_message();
        app.current_screen = Screen::Configuration;
        app.config.quality_preset = config::QualityPreset::Custom;
        app.config.encoder = match field {
            ConfigField::Preset(_, PresetMetric::NvencCq) => config::Encoder::Nvenc,
            ConfigField::Preset(_, PresetMetric::QsvQuality) => config::Encoder::Qsv,
            ConfigField::Preset(_, PresetMetric::AmfQuality) => config::Encoder::Amf,
            ConfigField::VvcQp | ConfigField::VvcPreset => config::Encoder::Vvenc,
            _ => config::Encoder::SvtAv1,
        };
        select_config_row(&mut app, field);
        app
    }

    /// Opens the editor, replaces its text with `text` and presses Enter.
    fn type_value(app: &mut App, text: &str) {
        handle_key(app, KeyCode::Enter);
        for _ in 0..app.config_edit_cursor {
            handle_key(app, KeyCode::Backspace);
        }
        for character in text.chars() {
            handle_key(app, KeyCode::Char(character));
        }
        handle_key(app, KeyCode::Enter);
    }

    #[test]
    fn a_typed_threshold_accepts_a_decimal_point_or_comma() {
        for text in ["93.25", "93,25", " 93.25 "] {
            let mut app = settings_on(ui::config_screen::ConfigField::VmafThreshold);
            type_value(&mut app, text);
            assert_eq!(app.config_edit_buffer, None, "{text}");
            assert!((app.config.quality.vmaf_threshold - 93.25).abs() < f64::EPSILON);
            // The editor starts from the current value.
            handle_key(&mut app, KeyCode::Enter);
            assert_eq!(app.config_edit_buffer.as_deref(), Some("93.25"));
        }
    }

    #[test]
    fn an_invalid_number_stays_in_the_editor() {
        use ui::config_screen::{ConfigField, PresetMetric, PresetTier};
        let crf = ConfigField::Preset(PresetTier::Uhd, PresetMetric::Crf);
        for (field, texts, max) in [
            (
                ConfigField::VmafThreshold,
                &["", "NaN", "inf", "-1", "-0", "-0.0", "100.5", "9.3.2"][..],
                "100",
            ),
            (ConfigField::SvtPreset, &["", "14", "4.5", "-1"], "13"),
            (ConfigField::VvcQp, &["64", "-1"], "63"),
            (ConfigField::VvcPreset, &["5"], "4"),
            (ConfigField::OpusBitratePerChannel, &["15", "257"], "256"),
            (crf, &["64", "300", "99999"], "63"),
        ] {
            for text in texts {
                let mut app = settings_on(field);
                let before = app.config.clone();
                type_value(&mut app, text);
                assert_eq!(app.config, before, "{text}");
                assert_eq!(app.config_edit_buffer.as_deref(), Some(*text));
                assert_eq!(app.message_kind, app::MessageKind::Error);
                let message = app.message.clone().unwrap();
                assert!(message.contains(max), "{message}");
            }
        }
    }

    #[test]
    fn a_rejected_number_says_when_it_must_be_whole() {
        use ui::config_screen::ConfigField;
        for lang in crate::i18n::Language::ALL {
            for (field, text, expected, range) in [
                (
                    ConfigField::SvtPreset,
                    "4.5",
                    Msg::InvalidWholeNumber,
                    ["0", "13"],
                ),
                (
                    ConfigField::VmafThreshold,
                    "101",
                    Msg::InvalidNumber,
                    ["0", "100"],
                ),
            ] {
                let mut app = settings_on(field);
                app.config.language = lang;
                type_value(&mut app, text);
                let expected = t(lang, expected)
                    .replace("{min}", range[0])
                    .replace("{max}", range[1]);
                assert_eq!(app.message.as_deref(), Some(expected.as_str()), "{lang:?}");
            }
            assert_ne!(
                t(lang, Msg::InvalidWholeNumber),
                t(lang, Msg::InvalidNumber)
            );
        }
    }

    #[test]
    fn typed_numbers_reach_both_ends_of_their_range() {
        type Read = fn(&config::AppConfig) -> u16;
        use ui::config_screen::{ConfigField, PresetMetric, PresetTier};
        let preset = |metric| ConfigField::Preset(PresetTier::UhdHdr, metric);
        let quality = |encoder: config::Encoder| u16::from(encoder.max_quality());
        let cases: [(ConfigField, u16, u16, Read); 7] = [
            (ConfigField::SvtPreset, 0, 13, |config| {
                config.performance.svt_preset.into()
            }),
            (ConfigField::OpusBitratePerChannel, 16, 256, |config| {
                config.audio.opus_bitrate_per_channel
            }),
            (
                preset(PresetMetric::Crf),
                0,
                quality(config::Encoder::SvtAv1),
                |config| config.presets.uhd_hdr.crf.into(),
            ),
            (preset(PresetMetric::FilmGrain), 0, 50, |config| {
                config.presets.uhd_hdr.film_grain.into()
            }),
            (
                preset(PresetMetric::NvencCq),
                0,
                quality(config::Encoder::Nvenc),
                |config| config.presets.uhd_hdr.nvenc_cq.into(),
            ),
            (
                preset(PresetMetric::QsvQuality),
                0,
                quality(config::Encoder::Qsv),
                |config| config.presets.uhd_hdr.qsv_quality.into(),
            ),
            (
                preset(PresetMetric::AmfQuality),
                0,
                quality(config::Encoder::Amf),
                |config| config.presets.uhd_hdr.amf_quality.into(),
            ),
        ];
        for (field, min, max, read) in cases {
            let mut app = settings_on(field);
            for value in [min, max, min + 1] {
                type_value(&mut app, &value.to_string());
                assert_eq!(app.config_edit_buffer, None, "{field:?} {value}");
                assert_eq!(read(&app.config), value, "{field:?}");
            }
            // The arrows stop at the same ends.
            for (value, key) in [(min, KeyCode::Left), (max, KeyCode::Right)] {
                type_value(&mut app, &value.to_string());
                handle_key(&mut app, key);
                assert_eq!(read(&app.config), value, "{field:?}");
            }
        }
        let mut app = settings_on(ConfigField::VmafThreshold);
        for (text, value) in [("0", 0.0), ("100", 100.0)] {
            type_value(&mut app, text);
            assert!((app.config.quality.vmaf_threshold - value).abs() < f64::EPSILON);
        }
    }

    #[test]
    fn changing_the_encoder_keeps_every_encoders_values() {
        use ui::config_screen::ConfigField;
        let mut app = settings_on(ConfigField::Encoder);
        app.config.performance.svt_preset = 2;
        app.config.performance.nvenc_preset = "p6".into();
        let uhd = &mut app.config.presets.uhd;
        uhd.crf = 41;
        uhd.film_grain = 7;
        uhd.nvenc_cq = 33;
        uhd.qsv_quality = 17;
        uhd.amf_quality = 19;
        let before = app.config.clone();
        for _ in config::Encoder::ALL {
            handle_key(&mut app, KeyCode::Right);
            assert_eq!(app.config.presets, before.presets);
            assert_eq!(app.config.performance, before.performance);
        }
        assert_eq!(app.config, before, "back at the first encoder");
    }

    #[test]
    fn a_late_save_reply_leaves_the_row_being_typed_in_place() {
        use ui::config_screen::{ConfigField, PresetMetric, PresetTier, selected_config_item};
        let (mut app, _sent, events) = app::tests::attached_app();
        app.current_screen = Screen::Configuration;
        app.config.quality_preset = config::QualityPreset::Custom;
        app.saved_config.clone_from(&app.config);
        select_config_row(&mut app, ConfigField::Encoder);
        handle_key(&mut app, KeyCode::Right);
        let submitted = app.config.clone();
        handle_key(&mut app, KeyCode::Char('s'));
        app.discard_settings();
        let grain = ConfigField::Preset(PresetTier::Sd, PresetMetric::FilmGrain);
        select_config_row(&mut app, grain);
        handle_key(&mut app, KeyCode::Enter);

        events
            .send(daemon::client::ClientEvent::Reply {
                request: daemon::client::RequestKind::SettingsSet,
                result: Ok(serde_json::to_value(&submitted).unwrap()),
            })
            .unwrap();
        app.process_client_events();

        assert_eq!(selected_config_item(&app).unwrap().field, grain);
        assert_eq!(app.config_edit_buffer.as_deref(), Some("0"));
        for key in [KeyCode::Backspace, KeyCode::Char('9'), KeyCode::Enter] {
            handle_key(&mut app, key);
        }
        assert_eq!(app.config.presets.sd.film_grain, 9);
        assert_eq!(
            app.config.presets.hd.nvenc_cq,
            submitted.presets.hd.nvenc_cq
        );
        // The daemon stored the other encoder, so this draft is unsaved.
        assert_eq!(app.saved_config, submitted);
        assert!(app.config_is_dirty());
    }

    #[test]
    fn tab_visits_every_section_once_and_wraps() {
        use ui::config_screen::{ConfigField, visible_config_items};
        for encoder in [config::Encoder::SvtAv1, config::Encoder::Qsv] {
            let mut app = settings_on(ConfigField::Language);
            app.config.encoder = encoder;
            let mut firsts = vec![
                ConfigField::Language,
                ConfigField::Theme,
                ConfigField::SvtPreset,
                ConfigField::QualityPreset,
                match encoder {
                    config::Encoder::Qsv => ConfigField::Preset(
                        ui::config_screen::PresetTier::Sd,
                        ui::config_screen::PresetMetric::QsvQuality,
                    ),
                    _ => ConfigField::Preset(
                        ui::config_screen::PresetTier::Sd,
                        ui::config_screen::PresetMetric::Crf,
                    ),
                },
                ConfigField::OutputSuffix,
                ConfigField::AudioLanguages,
                ConfigField::AudioDefaultMode,
                ConfigField::VideoCrop,
                ConfigField::DaemonBindAddress,
                ConfigField::DiscMakemkvconPath,
            ];
            if encoder == config::Encoder::Qsv {
                firsts.retain(|field| *field != ConfigField::SvtPreset);
            }
            let field = |app: &App| visible_config_items(&app.config)[app.config_selected].field;
            let mut seen = Vec::new();
            for _ in 0..firsts.len() {
                seen.push(field(&app));
                handle_key(&mut app, KeyCode::Tab);
            }
            assert_eq!(seen, firsts);
            assert_eq!(app.config_selected, 0);
            for expected in firsts.iter().rev() {
                handle_key(&mut app, KeyCode::BackTab);
                assert_eq!(field(&app), *expected);
            }
        }
    }

    #[test]
    fn shift_tab_from_mid_section_goes_to_the_previous_one() {
        use ui::config_screen::{ConfigField, visible_config_items};
        let mut app = settings_on(ConfigField::VmafThreshold);
        handle_key(&mut app, KeyCode::BackTab);
        let selected = visible_config_items(&app.config)[app.config_selected].field;
        assert_eq!(selected, ConfigField::SvtPreset);
    }

    #[test]
    fn section_keys_work_while_the_daemon_is_unreachable() {
        use ui::config_screen::{ConfigField, visible_config_items};
        let mut app = settings_on(ConfigField::VmafThreshold);
        app.session.reachable = false;
        let start = app.config_selected;
        let last = visible_config_items(&app.config).len() - 1;
        for key in [KeyCode::Tab, KeyCode::BackTab] {
            app.config_selected = start;
            handle_key(&mut app, key);
            assert_ne!(app.config_selected, start, "{key:?}");
        }
        handle_key(&mut app, KeyCode::End);
        assert_eq!(app.config_selected, last);
        handle_key(&mut app, KeyCode::Home);
        assert_eq!(app.config_selected, 0);
        // A number cannot be opened for editing meanwhile.
        app.config_selected = start;
        handle_key(&mut app, KeyCode::Enter);
        assert_eq!(app.config_edit_buffer, None);
    }

    #[test]
    fn tab_is_ignored_while_editing() {
        let mut app = settings_on(ui::config_screen::ConfigField::OutputSuffix);
        handle_key(&mut app, KeyCode::Enter);
        let (row, text) = (app.config_selected, app.config_edit_buffer.clone());
        assert!(text.is_some());
        for key in [KeyCode::Tab, KeyCode::BackTab] {
            handle_key(&mut app, key);
            assert_eq!(app.config_selected, row);
            assert_eq!(app.config_edit_buffer, text);
        }
    }

    /// ← → cycles the output container through the supported set, wrapping
    /// at both ends.
    #[test]
    fn output_container_cycles_through_supported_containers() {
        use crate::ui::config_screen::{ConfigField, visible_config_items};

        let mut app = app::tests::empty_app();
        app.config.output.container = "mkv".to_string();
        let index = visible_config_items(&app.config)
            .iter()
            .position(|item| item.field == ConfigField::OutputContainer)
            .unwrap();

        let mut seen = Vec::new();
        for _ in 0..3 {
            adjust_config_value(&mut app, index, true);
            seen.push(app.config.output.container.clone());
        }
        assert_eq!(seen, ["mp4", "webm", "mkv"]);
        adjust_config_value(&mut app, index, false);
        assert_eq!(app.config.output.container, "webm");
    }

    #[test]
    fn only_control_or_alt_characters_are_shortcuts() {
        let key = |code, modifiers| event::KeyEvent::new(code, modifiers);

        assert!(is_shortcut_char(key(
            KeyCode::Char('u'),
            KeyModifiers::CONTROL
        )));
        assert!(is_shortcut_char(key(KeyCode::Char('b'), KeyModifiers::ALT)));
        assert!(!is_shortcut_char(key(
            KeyCode::Char('@'),
            KeyModifiers::CONTROL | KeyModifiers::ALT
        )));
        assert!(!is_shortcut_char(key(
            KeyCode::Char('U'),
            KeyModifiers::SHIFT
        )));
        assert!(!is_shortcut_char(key(KeyCode::Left, KeyModifiers::CONTROL)));
    }

    #[test]
    fn confirm_arrows_select_the_button_in_their_direction() {
        let mut app = app::tests::empty_app();
        app.confirm_dialog = Some((ConfirmAction::ExitApp, false));

        handle_confirm_dialog_key(&mut app, KeyCode::Left);
        assert!(app.confirm_dialog.as_ref().unwrap().1);
        handle_confirm_dialog_key(&mut app, KeyCode::Right);
        assert!(!app.confirm_dialog.as_ref().unwrap().1);
    }

    #[test]
    fn confirming_cancel_encoding_sends_a_cancel_request() {
        let (mut app, sent, _) = app::tests::attached_app();
        app.encoding_active = true;
        execute_confirm_action(&mut app, ConfirmAction::CancelEncoding);
        assert_eq!(
            sent.try_iter().collect::<Vec<_>>(),
            vec![daemon::client::ClientRequest::Cancel]
        );
    }

    #[test]
    fn confirming_cancel_encoding_is_a_noop_when_idle() {
        let (mut app, sent, _) = app::tests::attached_app();
        execute_confirm_action(&mut app, ConfirmAction::CancelEncoding);
        assert!(sent.try_recv().is_err());
    }

    #[test]
    fn confirm_yes_cancels_encoding_after_dialog_take() {
        let (mut app, sent, _) = app::tests::attached_app();
        app.encoding_active = true;
        app.confirm_dialog = Some((ConfirmAction::CancelEncoding, true));
        handle_confirm_dialog_key(&mut app, KeyCode::Char('y'));
        assert!(app.confirm_dialog.is_none());
        assert_eq!(
            sent.try_iter().collect::<Vec<_>>(),
            vec![daemon::client::ClientRequest::Cancel]
        );
    }

    fn app_on_track_config_of_an_encoding_dv_job() -> App {
        let mut app = app::tests::empty_app();
        app.saved_config.encoder = crate::config::Encoder::SvtAv1;
        let mut job = crate::queue::EncodingJob::new(PathBuf::from("dv.mkv"));
        job.metadata = Some(crate::analyzer::VideoMetadata {
            width: 3840,
            height: 2160,
            hdr_type: crate::analyzer::HdrType::DolbyVision,
            dv_profile: Some(8),
            dv_bl_compat: Some(1),
            hdr10_static: None,
            hdr10_plus: false,
            codec_name: "hevc".into(),
            frame_rate_num: 24,
            frame_rate_den: 1,
            duration_secs: 1.0,
        });
        job.dv_mode = Some(crate::analyzer::DvMode::KeepDolbyVision);
        job.output_path = Some(PathBuf::from("dv_av1.mkv"));
        job.status = crate::queue::JobStatus::Encoding { progress: 0.0 };
        app.queue.jobs.push(job);
        app.queue.config_job_index = 0;
        app.encoding_active = true;
        app.current_screen = Screen::TrackConfig;
        app
    }

    #[test]
    fn saving_settings_is_refused_while_a_rip_needs_them() {
        let (mut app, sent, events) = app::tests::attached_app();
        app.config.disc.staging_directory = Some("/scratch".to_string());
        app.saved_config = app.config.clone();
        let mut rip = crate::queue::EncodingJob::new(PathBuf::from("/scratch/rip-a1/DISC_t00.mkv"));
        rip.status = crate::queue::JobStatus::Ready;
        rip.temporary = true;
        app.queue.jobs.push(rip);
        app.config.disc.staging_directory =
            Some(std::env::temp_dir().to_string_lossy().into_owned());

        save_config(&mut app);
        let daemon::client::ClientRequest::SettingsSet(body) = sent.try_recv().unwrap() else {
            panic!("expected a settings request");
        };
        let mut state = daemon::state::DaemonState::new(app.saved_config.clone());
        state.queue.push(app.queue.jobs.last().unwrap().clone());
        let shared = std::sync::Arc::new(std::sync::Mutex::new(state));
        let (status, response) = daemon::api::settings_post(&shared, &body, true);
        assert_eq!(status, 409, "{response}");
        events
            .send(daemon::client::ClientEvent::Reply {
                request: daemon::client::RequestKind::SettingsSet,
                result: Err(ClientError::Http {
                    status,
                    error: response["error"].as_str().unwrap().to_string(),
                }),
            })
            .unwrap();
        app.process_client_events();
        assert_eq!(
            app.saved_config.disc.staging_directory,
            Some("/scratch".to_string())
        );
        let message = app.message.clone().expect("the refusal is shown");
        assert!(
            message.contains(t(app.config.language, Msg::QueuedRipsPinStagingDirectory)),
            "{message}"
        );
    }

    /// Toggling remux puts the output where the saved settings say, not where
    /// unsaved edits on the Settings screen do.
    #[test]
    fn the_remux_key_names_the_output_from_the_saved_settings() {
        let mut app = app::tests::empty_app();
        app.saved_config.output.same_directory = false;
        app.saved_config.output.output_directory = Some("/saved".to_string());
        app.saved_config.output.container = "mkv".to_string();
        app.config = app.saved_config.clone();
        app.config.output.output_directory = Some("/unsaved".to_string());
        let mut job = crate::queue::EncodingJob::new(PathBuf::from("/tmp/movie.mkv"));
        job.status = crate::queue::JobStatus::AwaitingConfig;
        app.queue.jobs.push(job);
        app.queue.config_job_index = 0;
        app.current_screen = Screen::TrackConfig;

        handle_track_config_key(&mut app, KeyCode::Char('r'));

        assert!(app.queue.jobs[0].remux_only);
        assert_eq!(
            app.queue.jobs[0].output_path,
            Some(PathBuf::from("/saved/movie_remux.mkv"))
        );
    }

    #[test]
    fn track_keys_do_nothing_once_the_job_is_encoding() {
        let mut app = app_on_track_config_of_an_encoding_dv_job();

        handle_track_config_key(&mut app, KeyCode::Char('r'));
        handle_track_config_key(&mut app, KeyCode::Char('d'));

        assert!(!app.queue.jobs[0].remux_only);
        assert_eq!(
            app.queue.jobs[0].output_path,
            Some(PathBuf::from("dv_av1.mkv"))
        );
        assert_eq!(app.dv_dialog, None);

        handle_track_config_key(&mut app, KeyCode::Esc);
        assert_eq!(app.current_screen, Screen::Queue);
    }

    #[test]
    fn an_open_dv_dialog_cannot_change_a_job_that_started_encoding() {
        let mut app = app_on_track_config_of_an_encoding_dv_job();
        app.dv_dialog = Some(1);

        handle_key(&mut app, KeyCode::Enter);

        assert_eq!(app.dv_dialog, None);
        assert_eq!(
            app.queue.jobs[0].dv_mode,
            Some(crate::analyzer::DvMode::KeepDolbyVision)
        );
    }

    #[test]
    fn esc_leaves_the_queue_without_cancelling() {
        for work in ["rip", "analysis", "encode"] {
            let (mut app, sent, _events) = attached_on_ready_queue();
            match work {
                "rip" => app.session.disc_active = true,
                "analysis" => app.queue.jobs[0].status = crate::queue::JobStatus::Analyzing,
                _ => app.encoding_active = true,
            }
            assert!(app.work_active(), "{work}");

            handle_key(&mut app, KeyCode::Esc);

            assert_eq!(app.current_screen, Screen::Home, "{work}");
            assert!(app.confirm_dialog.is_none(), "{work}");
            assert!(sent.try_recv().is_err(), "{work}");
        }
    }

    #[test]
    fn each_kind_of_work_has_its_own_cancel_key() {
        use crate::queue::JobStatus::{Analyzing, Ready};
        let (mut app, _sent, _events) = attached_on_ready_queue();
        for key in ['D', 'A', 'E'] {
            handle_key(&mut app, KeyCode::Char(key));
            assert_eq!(app.confirm_dialog, None, "{key} while idle");
        }
        app.session.disc_active = true;
        app.queue.jobs[0].status = Analyzing;
        app.encoding_active = true;
        for (key, action) in [
            ('D', ConfirmAction::CancelDisc),
            ('A', ConfirmAction::CancelAnalysis),
            ('E', ConfirmAction::CancelEncoding),
        ] {
            handle_key(&mut app, KeyCode::Char(key));
            assert_eq!(app.confirm_dialog.take(), Some((action, false)));
        }
        app.queue.jobs[0].status = Ready;
        app.disc_state = app::DiscState::Cancelling;
        handle_key(&mut app, KeyCode::Char('D'));
        assert_eq!(app.confirm_dialog, None);
    }

    #[test]
    fn home_and_end_reach_both_ends_of_every_list() {
        let cursor = |app: &App| match app.current_screen {
            Screen::FileExplorer => app.explorer_index,
            Screen::FileConfirm => app.file_confirm_scroll,
            Screen::DiscDrives => app.disc_drive_cursor,
            Screen::DiscTitles => app.disc_cursor,
            Screen::Queue => app.queue_cursor,
            Screen::Finish => app.finish_cursor,
            _ => app.deps_selected,
        };
        for (screen, last) in [
            (Screen::FileExplorer, 24),
            (Screen::FileConfirm, 24),
            // The row for a disc backup on disk is always last.
            (Screen::DiscDrives, 0),
            (Screen::DiscTitles, 4),
            (Screen::Queue, 24),
            (Screen::Finish, 24),
            (Screen::Dependencies, 2),
        ] {
            let mut app = long_lists();
            app.current_screen = screen;
            handle_key(&mut app, KeyCode::End);
            assert_eq!(cursor(&app), last, "{screen:?}");
            app.detail_scroll = 3;
            handle_key(&mut app, KeyCode::Home);
            assert_eq!(cursor(&app), 0, "{screen:?}");
            if matches!(screen, Screen::Queue | Screen::Finish | Screen::DiscTitles) {
                assert_eq!(app.detail_scroll, 0, "{screen:?}");
            }

            app.queue.jobs.clear();
            app.dir_entries.clear();
            app.disc_titles.clear();
            app.deps_report.clear();
            handle_key(&mut app, KeyCode::End);
            assert_eq!(cursor(&app), 0, "{screen:?} when empty");
        }
    }

    #[test]
    fn page_keys_move_ten_rows_and_stop_at_the_ends() {
        for screen in [Screen::FileExplorer, Screen::FileConfirm] {
            let mut app = long_lists();
            app.current_screen = screen;
            for (key, expected) in [
                (KeyCode::PageDown, 10),
                (KeyCode::PageDown, 20),
                (KeyCode::PageDown, 24),
                (KeyCode::PageUp, 14),
                (KeyCode::PageUp, 4),
                (KeyCode::PageUp, 0),
            ] {
                handle_key(&mut app, key);
                let cursor = match screen {
                    Screen::FileExplorer => app.explorer_index,
                    _ => app.file_confirm_scroll,
                };
                assert_eq!(cursor, expected, "{screen:?} {key:?}");
            }
        }
    }

    /// 25 files in the browser and the queue, 5 disc titles, 3 dependencies.
    fn long_lists() -> App {
        let mut app = app::tests::empty_app();
        let paths = (0..25).map(|n| PathBuf::from(format!("/m/{n}.mkv")));
        app.queue.jobs = paths
            .clone()
            .map(|path| {
                let mut job = crate::queue::EncodingJob::new(path);
                job.status = crate::queue::JobStatus::Done;
                job
            })
            .collect();
        app.dir_entries = paths
            .map(|path| app::Entry {
                path,
                is_dir: false,
                size: None,
            })
            .collect();
        app.batch_start = 0;
        app.disc_state = app::DiscState::Ready;
        app.disc_titles = (0..5)
            .map(|id| disc::DiscTitle {
                id,
                name: format!("t{id}"),
                duration: Duration::from_mins(1),
                size_bytes: 1,
                chapters: 1,
                tracks: Vec::new(),
            })
            .collect();
        app.deps_report = vec![
            utils::DependencyReport {
                key: "ffmpeg",
                installed: true,
                command: None,
            };
            3
        ];
        app
    }

    #[test]
    fn settings_cannot_be_changed_while_the_daemon_is_unreachable() {
        use crate::ui::config_screen::ConfigField;
        use daemon::client::ClientEvent;
        let (mut app, _sent, events) = app::tests::attached_app();
        app.navigate_to_configuration();
        let before = (app.config.clone(), app.appearance.clone());
        events
            .send(ClientEvent::Unreachable("refused".into()))
            .unwrap();
        app.process_client_events();
        for field in [ConfigField::Encoder, ConfigField::Theme] {
            select_config_row(&mut app, field);
            for key in [KeyCode::Left, KeyCode::Right] {
                handle_key(&mut app, key);
                assert_eq!((app.config.clone(), app.appearance.clone()), before);
            }
            let keys = ui::help::screen_keys(&app);
            assert!(!keys.contains(&("←→", Msg::Adjust)), "{field:?}");
        }
        let row = app.config_selected;
        handle_key(&mut app, KeyCode::Down);
        assert_eq!(app.config_selected, row + 1);

        events.send(ClientEvent::Reachable).unwrap();
        app.process_client_events();
        select_config_row(&mut app, ConfigField::Encoder);
        handle_key(&mut app, KeyCode::Right);
        assert_ne!(app.config.encoder, before.0.encoder);
    }

    #[test]
    fn help_opens_and_closes_without_side_effects() {
        for close in [
            KeyCode::Char('?'),
            KeyCode::Esc,
            KeyCode::Char('q'),
            KeyCode::Enter,
        ] {
            for reachable in [true, false] {
                let (mut app, sent, _events) = attached_on_ready_queue();
                app.session.reachable = reachable;
                app.queue_cursor = 1;
                handle_key(&mut app, KeyCode::Char('?'));
                assert!(app.help_open);
                handle_key(&mut app, KeyCode::Up);
                handle_key(&mut app, KeyCode::Char('x'));
                handle_key(&mut app, close);
                assert!(!app.help_open, "{close:?}");
                assert_eq!(app.current_screen, Screen::Queue);
                assert_eq!(app.queue_cursor, 1);
                assert!(!app.should_quit);
                assert_eq!(app.confirm_dialog, None);
                assert!(sent.try_recv().is_err());
            }
        }
    }

    #[test]
    fn a_question_mark_can_be_typed_in_a_text_field() {
        use crate::ui::config_screen::ConfigField;
        let mut app = app::tests::empty_app();
        app.navigate_to_configuration();
        select_config_row(&mut app, ConfigField::OutputSuffix);
        app.config.output.suffix = "a".into();
        handle_key(&mut app, KeyCode::Enter);
        handle_key(&mut app, KeyCode::Char('?'));
        assert_eq!(app.config_edit_buffer.as_deref(), Some("a?"));
        assert!(!app.help_open);
    }

    #[test]
    fn a_confirmation_over_help_gets_the_keys() {
        let (mut app, _sent, _events) = attached_on_ready_queue();
        handle_key(&mut app, KeyCode::Char('?'));
        app.confirm_dialog = Some((ConfirmAction::ExitApp, false));
        handle_key(&mut app, KeyCode::Esc);
        assert_eq!(app.confirm_dialog, None);
        assert!(app.help_open);
    }

    #[test]
    fn quitting_asks_only_when_something_would_be_lost() {
        type Setup = fn(&mut App);
        let cases: [(&str, Setup, bool); 6] = [
            ("nothing to lose", |_| {}, false),
            (
                "unsaved settings",
                |app| app.config.output.suffix = "_x".into(),
                true,
            ),
            (
                "a setting being typed",
                |app| {
                    app.current_screen = Screen::Configuration;
                    app.config_edit_buffer = Some("_x".into());
                },
                true,
            ),
            (
                "files in review",
                |app| {
                    app.current_screen = Screen::FileConfirm;
                    app.session.pending = vec![app.queue.jobs[0].clone()];
                },
                true,
            ),
            (
                "open track changes",
                |app| {
                    app.navigate_to_track_config(0);
                    app.queue.jobs[0].track_selection.audio_indices = vec![3];
                },
                true,
            ),
            (
                "track changes set aside",
                |app| {
                    app.navigate_to_track_config(0);
                    app.queue.jobs[0].track_selection.audio_indices = vec![3];
                    app.navigate_to_queue();
                },
                true,
            ),
        ];
        for (name, setup, asks) in cases {
            for working in [false, true] {
                let (mut app, _sent, _events) = attached_on_ready_queue();
                setup(&mut app);
                if working {
                    app.session.disc_active = true;
                }
                app.request_exit();
                assert_eq!(app.should_quit, !asks, "{name}, working: {working}");
                let dialog = asks.then_some((ConfirmAction::ExitApp, false));
                assert_eq!(app.confirm_dialog, dialog, "{name}, working: {working}");
            }
        }
    }

    #[test]
    fn quitting_during_work_says_that_it_continues() {
        let (mut app, _sent, _events) = attached_on_ready_queue();
        assert_eq!(exit_note(&app), None);
        app.encoding_active = true;
        assert_eq!(
            exit_note(&app),
            Some(t(app.config.language, Msg::WorkContinues))
        );
        app.session.reachable = false;
        assert_eq!(exit_note(&app), None);
    }

    #[test]
    fn cancelling_the_encode_leaves_a_running_rip_alone() {
        let (mut app, sent, _) = app::tests::attached_app();
        app.session.disc_active = true;
        app.encoding_active = true;

        execute_confirm_action(&mut app, ConfirmAction::CancelEncoding);

        assert_eq!(
            sent.try_iter().collect::<Vec<_>>(),
            vec![daemon::client::ClientRequest::Cancel]
        );
        assert!(app.disc_operation_active());
    }

    #[test]
    fn browse_fills_a_folder_setting_from_the_explorer() {
        use crate::ui::config_screen::{ConfigField, visible_config_items};
        let root = std::env::temp_dir().join(format!("av1c-browse-setting-{}", std::process::id()));
        let picked = root.join("picked");
        std::fs::create_dir_all(&picked).unwrap();
        let (mut app, _, events) = app::tests::attached_app();
        app.current_screen = Screen::Configuration;
        app.config.output.same_directory = false;
        app.config.output.output_directory = Some(root.to_string_lossy().into_owned());
        app.config_selected = visible_config_items(&app.config)
            .iter()
            .position(|item| item.field == ConfigField::OutputDirectory)
            .unwrap();

        handle_config_key(&mut app, KeyCode::Char('b'));
        assert!(matches!(app.current_screen, Screen::FileExplorer));
        assert_eq!(app.selection_mode, app::SelectionMode::SettingFolder);
        assert_eq!(app.current_dir, root);

        handle_explorer_key(&mut app, KeyCode::Esc);
        assert_eq!(app.current_screen, Screen::Configuration);
        assert_eq!(app.config_edit_buffer, None);

        handle_config_key(&mut app, KeyCode::Char('b'));
        // One reply for each time the browser was opened.
        for _ in 0..2 {
            events
                .send(daemon::client::ClientEvent::Reply {
                    request: daemon::client::RequestKind::Browse,
                    result: Ok(serde_json::json!({"path": root, "dirs": [{"name": "picked"}]})),
                })
                .unwrap();
        }
        app.process_client_events();
        app.explorer_index = app
            .dir_entries
            .iter()
            .position(|entry| entry.path == picked)
            .unwrap();
        handle_explorer_key(&mut app, KeyCode::Char(' '));
        assert_eq!(app.current_screen, Screen::Configuration);
        handle_config_key(&mut app, KeyCode::Enter);

        assert_eq!(
            app.config.output.output_directory,
            Some(picked.to_string_lossy().into_owned())
        );
        let _ = std::fs::remove_dir_all(root);
    }

    fn snapshot_with_version(version: &str) -> daemon::client::RemoteSnapshot {
        let mut snapshot = daemon::client::snapshot_of(daemon::state::DaemonState::new(
            config::AppConfig::default(),
        ));
        snapshot.version = version.to_string();
        snapshot
    }

    fn refusal(mode: Result<(SocketAddr, Box<daemon::client::RemoteSnapshot>), String>) -> String {
        match mode {
            Err(message) => message,
            Ok((addr, _)) => panic!("attached to {addr}"),
        }
    }

    const LISTEN: &str = "0.0.0.0:7777";

    #[test]
    fn a_matching_daemon_attaches() {
        let probed = std::cell::Cell::new(None);
        let mode = first_snapshot(
            LISTEN.parse().unwrap(),
            |addr| {
                probed.set(Some(addr));
                let mut snapshot = snapshot_with_version(env!("CARGO_PKG_VERSION"));
                snapshot.taken_ms = 4242;
                Ok(snapshot)
            },
            i18n::Language::English,
        );
        let loopback: SocketAddr = "127.0.0.1:7777".parse().unwrap();
        assert_eq!(probed.get(), Some(loopback));
        let Ok((addr, first)) = mode else {
            panic!("did not attach");
        };
        assert_eq!(addr, loopback);
        assert_eq!(first.taken_ms, 4242);
    }

    #[test]
    fn a_different_version_refuses_naming_both() {
        let message = refusal(first_snapshot(
            LISTEN.parse().unwrap(),
            |_| Ok(snapshot_with_version("0.0.1-old")),
            i18n::Language::English,
        ));
        assert_eq!(
            message,
            format!(
                "The running daemon is version 0.0.1-old, this TUI is {}. Run `av1converter --restart`.",
                env!("CARGO_PKG_VERSION")
            )
        );
    }

    #[test]
    fn every_language_names_both_versions_and_the_address() {
        for lang in i18n::Language::ALL {
            let mismatch = refusal(first_snapshot(
                LISTEN.parse().unwrap(),
                |_| Ok(snapshot_with_version("0.0.1-old")),
                lang,
            ));
            assert!(mismatch.contains("0.0.1-old"), "{lang:?}: {mismatch}");
            assert!(
                mismatch.contains(env!("CARGO_PKG_VERSION")),
                "{lang:?}: {mismatch}"
            );
            assert!(mismatch.contains("--restart"), "{lang:?}: {mismatch}");
            assert!(!mismatch.contains('{'), "{lang:?}: {mismatch}");
            let unreachable = refusal(first_snapshot(
                LISTEN.parse().unwrap(),
                |_| Err(ClientError::Unreachable("refused".to_string())),
                lang,
            ));
            assert!(
                unreachable.contains("127.0.0.1:7777"),
                "{lang:?}: {unreachable}"
            );
            assert!(!unreachable.contains('{'), "{lang:?}: {unreachable}");
        }
    }

    #[test]
    fn a_daemon_without_snapshot_refuses() {
        let message = refusal(first_snapshot(
            LISTEN.parse().unwrap(),
            |_| {
                Err(ClientError::Http {
                    status: 404,
                    error: "not found".to_string(),
                })
            },
            i18n::Language::English,
        ));
        assert_eq!(
            message,
            format!(
                "The running daemon is version ?, this TUI is {}. Run `av1converter --restart`.",
                env!("CARGO_PKG_VERSION")
            )
        );
    }

    #[test]
    fn an_unparseable_snapshot_refuses_as_a_version_mismatch() {
        let message = refusal(first_snapshot(
            LISTEN.parse().unwrap(),
            |_| Err(ClientError::BadResponse("missing field `tag`".to_string())),
            i18n::Language::English,
        ));
        assert!(
            message.starts_with("The running daemon is version ?,"),
            "{message}"
        );
    }

    #[test]
    fn an_unanswering_daemon_refuses_instead_of_running_locally() {
        let mode = first_snapshot(
            LISTEN.parse().unwrap(),
            |_| Err(ClientError::Unreachable("connection refused".to_string())),
            i18n::Language::English,
        );
        assert!(mode.is_err());
        assert_eq!(
            refusal(mode),
            "The daemon is running but not answering on 127.0.0.1:7777."
        );
    }

    #[test]
    fn a_daemon_rejecting_the_token_refuses_with_the_token_message() {
        let rejected = || {
            Err(ClientError::Http {
                status: 401,
                error: "unauthorized".to_string(),
            })
        };
        let message = refusal(first_snapshot(
            LISTEN.parse().unwrap(),
            |_| rejected(),
            i18n::Language::English,
        ));
        assert_eq!(
            message,
            "The daemon rejected this TUI's access token. Check `daemon.auth_token` in config.toml."
        );
    }
}
