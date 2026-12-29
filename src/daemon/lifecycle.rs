//! Background daemon lifecycle: detaching from the terminal, the PID file,
//! and stopping a running instance.
//!
//! Unix detaches with `setsid` and stops with `SIGTERM`; Windows detaches a
//! console-free child and stops it through a per-run named event. Both record
//! the PID and the bound listener in the PID file, and Windows appends the
//! event name as a third line.

use std::fs::File;
#[cfg(unix)]
use std::io::Read;
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[cfg(windows)]
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
#[cfg(windows)]
use windows_sys::Win32::System::Threading::{
    CreateEventW, EVENT_MODIFY_STATE, OpenEventW, SetEvent, WaitForSingleObject,
};

/// How long the parent waits for the detached child to bind its listener
/// before declaring startup failed.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(30);
/// How long `stop` waits for the daemon to exit. Covers the daemon's
/// `HTTP_JOIN_GRACE`, then its `SHUTDOWN_GRACE` for a rip, an encode and the
/// worker join, and the final queue save.
const STOP_TIMEOUT: Duration = Duration::from_secs(45);
/// How long `lock_pid_file` waits out a lock held for a moment by a
/// `locked_pid` probe.
#[cfg(unix)]
const PID_LOCK_WAIT: Duration = Duration::from_secs(1);

/// Data directory for the PID file, queue and background log
/// (same location the debug logger uses).
pub fn data_dir() -> PathBuf {
    crate::config::env_dir("XDG_DATA_HOME")
        .or_else(|| crate::config::env_dir("HOME").map(|home| home.join(".local/share")))
        .or_else(|| crate::config::env_dir("LOCALAPPDATA"))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("av1converter")
}

pub fn pid_file() -> PathBuf {
    data_dir().join("daemon.pid")
}

/// Older standalone encoders own `tui.lock` until their encode ends.
pub fn tui_encoding_pid() -> Option<u32> {
    tui_encoding_pid_in(&data_dir().join("tui.lock"))
}

pub(crate) fn tui_encoding_pid_in(path: &std::path::Path) -> Option<u32> {
    let pid = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| text.trim().parse::<u32>().ok())
        .filter(|&pid| alive(pid));
    if pid.is_none() {
        let _ = std::fs::remove_file(path);
    }
    pid
}

/// Stdout and stderr of the detached daemon, holding whatever it prints before
/// its log is open. Rewritten at every start; the daemon's own log is the
/// rolling `daemon.log.<date>` next to it.
pub fn log_file() -> PathBuf {
    data_dir().join("daemon-startup.log")
}

/// The queue as it stood when the daemon last changed it.
pub fn queue_file() -> PathBuf {
    data_dir().join("queue.json")
}

/// PID recorded in the file while another process holds its daemon lock.
#[cfg(unix)]
fn locked_pid(path: &std::path::Path) -> Option<u32> {
    use std::os::fd::AsRawFd;

    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .ok()?;
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
        let _ = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_UN) };
        return None;
    }
    if io::Error::last_os_error().kind() != io::ErrorKind::WouldBlock {
        return None;
    }
    let mut contents = String::new();
    file.read_to_string(&mut contents).ok()?;
    contents.lines().next()?.trim().parse().ok()
}

#[cfg(not(unix))]
fn locked_pid(path: &std::path::Path) -> Option<u32> {
    std::fs::read_to_string(path)
        .ok()?
        .lines()
        .next()?
        .trim()
        .parse()
        .ok()
}

/// Publish the listener and, on Windows, the stop event in one write.
pub(crate) fn append_listen(path: &std::path::Path, listen: &str) -> io::Result<()> {
    let mut file = std::fs::OpenOptions::new().append(true).open(path)?;
    file.write_all(format!("\n{listen}").as_bytes())?;
    file.sync_all()
}

/// The stop event name recorded in the PID file, if any (Windows).
#[cfg(any(windows, test))]
fn stop_event_in(path: &std::path::Path, pid: u32) -> Option<String> {
    let record = std::fs::read_to_string(path).ok()?;
    let mut lines = record.lines();
    if lines.next()?.parse::<u32>().ok()? != pid {
        return None;
    }
    lines
        .nth(1)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
}

/// The socket address the running daemon bound, from the PID file.
pub fn running_listen() -> Option<std::net::SocketAddr> {
    running_pid()?;
    listen_in(&pid_file())
}

fn listen_in(path: &std::path::Path) -> Option<std::net::SocketAddr> {
    std::fs::read_to_string(path)
        .ok()?
        .lines()
        .nth(1)?
        .trim()
        .parse()
        .ok()
}

/// PID recorded in the locked PID file, if that process is still alive.
/// An unlocked file is stale even if its old PID has since been reused.
pub fn running_pid() -> Option<u32> {
    locked_pid(&pid_file()).filter(|&pid| alive(pid))
}

/// Lock the PID file at `path`. A lock won on an inode a departing daemon has
/// already unlinked is dropped and the path opened again. A lock held briefly
/// by a probe is waited out for up to [`PID_LOCK_WAIT`].
#[cfg(unix)]
fn lock_pid_file(path: &std::path::Path, pid: u32) -> io::Result<File> {
    use std::os::fd::AsRawFd;

    let deadline = Instant::now() + PID_LOCK_WAIT;
    loop {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(path)?;
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            let busy = io::Error::last_os_error().kind() == io::ErrorKind::WouldBlock;
            if busy && Instant::now() < deadline && locked_pid(path).is_none() {
                std::thread::sleep(Duration::from_millis(20));
                continue;
            }
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "another daemon owns the PID file",
            ));
        }
        if !is_linked_at(&file, path)? {
            continue;
        }
        file.set_len(0)?;
        file.write_all(pid.to_string().as_bytes())?;
        file.sync_all()?;
        return Ok(file);
    }
}

/// Whether `file` is the inode currently linked at `path`.
#[cfg(unix)]
fn is_linked_at(file: &File, path: &std::path::Path) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;

    let open = file.metadata()?;
    match std::fs::metadata(path) {
        Ok(linked) => Ok(open.ino() == linked.ino() && open.dev() == linked.dev()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

#[cfg(not(unix))]
fn lock_pid_file(path: &std::path::Path, pid: u32) -> io::Result<File> {
    // A Windows file lock also blocks reads, so lock a sibling, not the record.
    let lock = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_extension("lock"))?;
    lock.try_lock().map_err(io::Error::from)?;
    if locked_pid(path).is_some_and(alive) {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "another daemon owns the PID file",
        ));
    }
    let mut file = File::create(path)?;
    file.write_all(pid.to_string().as_bytes())?;
    file.sync_all()?;
    Ok(lock)
}

/// Owns the PID file for the lifetime of the daemon.
pub struct PidGuard {
    _file: File,
    path: PathBuf,
}

impl Drop for PidGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Write and exclusively hold the PID file for the lifetime of the daemon.
pub fn write_pid_file() -> io::Result<PidGuard> {
    crate::utils::ensure_private_dir(&data_dir())?;
    let path = pid_file();
    let file = lock_pid_file(&path, std::process::id())?;
    Ok(PidGuard { _file: file, path })
}

#[cfg(unix)]
pub(crate) fn alive(pid: u32) -> bool {
    // Signal 0 performs the permission/existence check without signalling
    unsafe { libc::kill(pid.cast_signed(), 0) == 0 }
}

/// Whether `pid` is a running process with this executable's image name.
/// A `tasklist` that cannot run counts as alive.
#[cfg(windows)]
pub(crate) fn alive(pid: u32) -> bool {
    let expected_image = std::env::current_exe()
        .ok()
        .and_then(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .unwrap_or_default();
    let Some(output) = std::process::Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
        .output()
        .ok()
        .filter(|output| output.status.success())
    else {
        return true;
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let mut fields = line.trim_matches('"').split("\",\"");
            Some((fields.next()?, fields.next()?.parse::<u32>().ok()?))
        })
        .any(|(image, found)| image_matches(image, &expected_image) && found == pid)
}

/// Whether an image name reported by `tasklist` names `expected`, ignoring
/// case. `tasklist` can cut long names; a cut name of at least 25 characters
/// that starts `expected` matches.
#[cfg(any(test, windows))]
fn image_matches(reported: &str, expected: &str) -> bool {
    let reported = reported.to_ascii_lowercase();
    let expected = expected.to_ascii_lowercase();
    reported == expected || (reported.chars().count() >= 25 && expected.starts_with(&reported))
}

#[cfg(all(not(unix), not(windows)))]
pub(crate) fn alive(_pid: u32) -> bool {
    false
}

/// Open the startup log the detached daemon writes before its own rolling log
/// opens. Rewritten at every start; on Unix readable by its owner only.
fn startup_log() -> io::Result<File> {
    crate::utils::ensure_private_dir(&data_dir())?;
    let mut options = std::fs::OpenOptions::new();
    options.create(true).write(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(log_file())
}

/// Private launch intent passed only to the re-executed owner.
pub const IMPLICIT_START: &str = "AV1_IMPLICIT_START";

/// Detach the daemon and return the PID and listener that won startup.
#[cfg(any(unix, windows))]
pub fn spawn_background(implicit: bool) -> io::Result<(u32, std::net::SocketAddr)> {
    #[cfg(unix)]
    use std::os::unix::process::CommandExt;
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    let deadline = Instant::now() + STARTUP_TIMEOUT;
    let log = startup_log()?;
    let log_err = log.try_clone()?;

    let mut cmd = Command::new(std::env::current_exe()?);
    cmd.arg("--start-foreground")
        .env(crate::utils::logger::BACKGROUND_ENV, "1")
        .env(IMPLICIT_START, if implicit { "1" } else { "0" })
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(log_err);
    #[cfg(unix)]
    unsafe {
        cmd.current_dir("/").pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    #[cfg(windows)]
    {
        cmd.creation_flags(windows_sys::Win32::System::Threading::DETACHED_PROCESS);
        keep_stdio_from_children();
    }
    let mut child = cmd.spawn()?;
    wait_for_listen(Some(&mut child), &pid_file(), deadline)
}

/// Stop children from inheriting this process's own standard handles. The
/// daemon would otherwise hold a caller's output pipe open until it exits.
/// Children given `Stdio::inherit()` still receive duplicates.
#[cfg(windows)]
fn keep_stdio_from_children() {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::{HANDLE_FLAG_INHERIT, SetHandleInformation};

    for handle in [
        io::stdin().as_raw_handle(),
        io::stdout().as_raw_handle(),
        io::stderr().as_raw_handle(),
    ] {
        // SAFETY: only changes a flag; a missing or invalid handle is refused.
        unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0) };
    }
}

/// Background mode is unavailable on platforms with neither detachment path.
#[cfg(all(not(unix), not(windows)))]
pub fn spawn_background(_implicit: bool) -> io::Result<(u32, std::net::SocketAddr)> {
    Err(io::Error::other(
        "background mode is only supported on Unix and Windows; use --start-foreground",
    ))
}

/// Wait for a daemon that owns the queue but has not published its address yet.
pub fn wait_for_owner() -> io::Result<std::net::SocketAddr> {
    wait_for_listen(None, &pid_file(), Instant::now() + STARTUP_TIMEOUT).map(|(_, addr)| addr)
}

/// A concurrent launcher may have won ownership even if our child exited.
fn wait_for_listen(
    mut child: Option<&mut std::process::Child>,
    path: &std::path::Path,
    deadline: Instant,
) -> io::Result<(u32, std::net::SocketAddr)> {
    loop {
        let exited = match child.as_mut() {
            Some(child) => child.try_wait()?.is_some(),
            None => true,
        };
        if let Some(pid) = locked_pid(path).filter(|&pid| alive(pid)) {
            // Do not return with a competing child still able to acquire the lock.
            if (exited || child.as_ref().is_some_and(|child| child.id() == pid))
                && let Some(addr) = listen_in(path)
                && locked_pid(path) == Some(pid)
            {
                return Ok((pid, addr));
            }
        } else if exited {
            return Err(io::Error::other("daemon exited during startup"));
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "daemon did not start listening in time",
            ));
        }
        std::thread::sleep(remaining.min(Duration::from_millis(100)));
    }
}

/// Send SIGTERM and wait for the daemon to exit (it may spend up to its
/// shutdown grace period cancelling a running encode).
#[cfg(unix)]
pub fn stop(pid: u32) -> io::Result<()> {
    stop_at(&pid_file(), pid)
}

/// Send SIGTERM to `pid` while it holds the lock on the PID file at `path`,
/// and wait until it no longer holds it. A PID that no longer holds the lock
/// is not signalled.
#[cfg(unix)]
fn stop_at(path: &std::path::Path, pid: u32) -> io::Result<()> {
    if locked_pid(path) != Some(pid) {
        return Ok(());
    }
    if unsafe { libc::kill(pid.cast_signed(), libc::SIGTERM) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let deadline = Instant::now() + STOP_TIMEOUT;
    while Instant::now() < deadline {
        if locked_pid(path) != Some(pid) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err(io::Error::other("daemon did not exit in time"))
}

#[cfg(all(not(unix), not(windows)))]
pub fn stop(_pid: u32) -> io::Result<()> {
    Err(io::Error::other(
        "--stop is only supported on Unix and Windows",
    ))
}

/// Signal the daemon's per-run stop event and wait for it to exit. A record
/// that no longer names this PID, or a legacy daemon without an event, is
/// never signalled and never force-killed.
#[cfg(windows)]
pub fn stop(pid: u32) -> io::Result<()> {
    stop_at(&pid_file(), pid)
}

/// While the PID file at `path` still names `pid`, raise its stop event and
/// wait until the record is released. A PID the record does not name is left
/// alone; a daemon without a recorded event is refused rather than killed.
#[cfg(windows)]
fn stop_at(path: &std::path::Path, pid: u32) -> io::Result<()> {
    if locked_pid(path) != Some(pid) {
        return Ok(());
    }
    let Some(name) = stop_event_in(path, pid) else {
        return Err(io::Error::other(
            "the running daemon has no stop event; restart it instead of forcing it down",
        ));
    };
    let event = StopEvent::open(name)?;
    if !event.signal_if_current(path, pid)? {
        return Ok(());
    }
    let deadline = Instant::now() + STOP_TIMEOUT;
    while Instant::now() < deadline {
        if stop_event_in(path, pid).as_deref() != Some(event.name()) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err(io::Error::other("daemon did not exit in time"))
}

/// A per-run Windows event that `stop` signals to request shutdown.
/// The handle is closed when the guard drops.
#[cfg(windows)]
pub struct StopEvent {
    handle: HANDLE,
    name: String,
}

#[cfg(windows)]
impl StopEvent {
    /// Create a fresh, unsignalled manual-reset event with a random name.
    pub fn create() -> io::Result<Self> {
        let name = format!(
            "Local\\av1c-daemon-{}",
            crate::utils::random_hex(8).map_err(io::Error::other)?
        );
        let wide = to_wide(&name);
        let handle = unsafe { CreateEventW(std::ptr::null(), 1, 0, wide.as_ptr()) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { handle, name })
    }

    fn open(name: String) -> io::Result<Self> {
        let handle = unsafe { OpenEventW(EVENT_MODIFY_STATE, 0, to_wide(&name).as_ptr()) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { handle, name })
    }

    fn signal_if_current(&self, path: &std::path::Path, pid: u32) -> io::Result<bool> {
        if stop_event_in(path, pid).as_deref() != Some(self.name()) {
            return Ok(false);
        }
        if unsafe { SetEvent(self.handle) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(true)
    }

    /// The event name recorded in the PID file.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether the event has been raised.
    pub fn is_signaled(&self) -> bool {
        unsafe { WaitForSingleObject(self.handle, 0) == WAIT_OBJECT_0 }
    }
}

#[cfg(windows)]
impl Drop for StopEvent {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.handle) };
    }
}

/// UTF-16 with a terminating null, as the wide Win32 string APIs expect.
#[cfg(windows)]
fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_cut_tasklist_image_name_still_names_this_executable() {
        let expected = "av1converter-8cdc7a6885f2f4cc.exe";
        assert!(super::image_matches(
            "AV1CONVERTER-8CDC7A6885F2F4CC.EXE",
            expected
        ));
        assert!(super::image_matches(
            "av1converter-8cdc7a6885f2f4cc.e",
            expected
        ));
        assert!(super::image_matches("av1converter.exe", "av1converter.exe"));
        assert!(!super::image_matches("av1converter.exe", expected));
        assert!(!super::image_matches("av1", expected));
        assert!(!super::image_matches(
            "other-8cdc7a6885f2f4cc.exe",
            expected
        ));
    }

    use super::*;

    fn tui_lock_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("av1c_tui_lock_{name}_{}", std::process::id()))
    }

    #[cfg(windows)]
    #[test]
    fn a_reused_pid_does_not_signal_either_event() {
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("av1c_reused_pid_{pid}"));
        let old = StopEvent::create().unwrap();
        let new = StopEvent::create().unwrap();
        let target = StopEvent::open(old.name().to_owned()).unwrap();
        std::fs::write(&path, format!("{pid}\n127.0.0.1:8399\n{}", new.name())).unwrap();
        assert!(!target.signal_if_current(&path, pid).unwrap());
        assert!(!old.is_signaled());
        assert!(!new.is_signaled());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_stop_event_belongs_only_to_the_recorded_owner() {
        let path = std::env::temp_dir().join(format!("av1c_stop_event_{}", std::process::id()));
        std::fs::write(&path, "21\n127.0.0.1:8399\nfirst").unwrap();
        let first = stop_event_in(&path, 21).unwrap();
        assert_eq!(first, "first");
        std::fs::write(&path, "22\n127.0.0.1:8399\nsecond").unwrap();
        assert_eq!(stop_event_in(&path, 21), None);
        std::fs::write(&path, "21\n127.0.0.1:8399\nsecond").unwrap();
        assert_ne!(stop_event_in(&path, 21).unwrap(), first);
        std::fs::write(&path, "21\n127.0.0.1:8399").unwrap();
        assert_eq!(stop_event_in(&path, 21), None);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_live_tui_lock_names_its_pid() {
        let path = tui_lock_path("live");
        std::fs::write(&path, std::process::id().to_string()).unwrap();
        assert_eq!(tui_encoding_pid_in(&path), Some(std::process::id()));
        std::fs::remove_file(path).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_dead_tui_lock_is_stale_and_removed() {
        let path = tui_lock_path("dead");
        std::fs::write(&path, "999999999").unwrap();
        assert_eq!(tui_encoding_pid_in(&path), None);
        assert!(!path.exists());
    }

    #[test]
    fn a_garbage_tui_lock_is_stale() {
        let path = tui_lock_path("garbage");
        std::fs::write(&path, "x").unwrap();
        assert_eq!(tui_encoding_pid_in(&path), None);
        assert!(!path.exists());
    }

    #[cfg(unix)]
    #[test]
    fn unlocked_pid_file_is_stale_even_for_a_live_pid() {
        let path = std::env::temp_dir().join(format!("av1c_pid_lock_{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let guard = lock_pid_file(&path, std::process::id()).unwrap();
        assert_eq!(locked_pid(&path), Some(std::process::id()));
        drop(guard);
        // A child forked concurrently by another test briefly inherits open
        // descriptors until exec applies O_CLOEXEC; wait out that window.
        let deadline = Instant::now() + Duration::from_secs(1);
        while locked_pid(&path).is_some() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(locked_pid(&path), None);
        let _ = std::fs::remove_file(path);
    }

    #[cfg(unix)]
    #[test]
    fn stop_does_not_signal_a_pid_that_no_longer_holds_the_lock() {
        let path = std::env::temp_dir().join(format!("av1c_pid_stop_{}", std::process::id()));
        let mut child = std::process::Command::new("sleep")
            .arg("30")
            .spawn()
            .unwrap();
        std::fs::write(&path, child.id().to_string()).unwrap();

        stop_at(&path, child.id()).unwrap();

        let still_running = child.try_wait().unwrap().is_none();
        let _ = child.kill();
        let _ = child.wait();
        let _ = std::fs::remove_file(path);
        assert!(still_running);
    }

    #[cfg(unix)]
    #[test]
    fn a_momentary_probe_lock_does_not_refuse_the_daemon() {
        use std::os::fd::AsRawFd;

        let path = std::env::temp_dir().join(format!("av1c_pid_probe_{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        std::fs::write(&path, b"").unwrap();
        let probe = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .unwrap();
        assert_eq!(unsafe { libc::flock(probe.as_raw_fd(), libc::LOCK_EX) }, 0);

        // The probe is released once the daemon's attempt is under way, so the
        // attempt has to wait for the lock rather than fail on it.
        let (attempting, about_to_lock) = std::sync::mpsc::channel();
        let locking = {
            let path = path.clone();
            std::thread::spawn(move || {
                attempting.send(()).unwrap();
                lock_pid_file(&path, std::process::id())
            })
        };
        about_to_lock.recv().unwrap();
        drop(probe);

        let guard = locking.join().unwrap().unwrap();
        let refused = lock_pid_file(&path, std::process::id()).unwrap_err();
        assert_eq!(refused.kind(), io::ErrorKind::AlreadyExists);

        drop(guard);
        let _ = std::fs::remove_file(path);
    }

    #[cfg(unix)]
    #[test]
    fn a_pid_file_replaced_after_opening_is_not_the_linked_one() {
        let path = std::env::temp_dir().join(format!("av1c_pid_inode_{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let stale = lock_pid_file(&path, std::process::id()).unwrap();
        assert!(is_linked_at(&stale, &path).unwrap());
        std::fs::remove_file(&path).unwrap();
        assert!(!is_linked_at(&stale, &path).unwrap());
        drop(lock_pid_file(&path, std::process::id()).unwrap());
        assert!(!is_linked_at(&stale, &path).unwrap());
        let _ = std::fs::remove_file(path);
    }

    #[cfg(unix)]
    #[test]
    fn a_starting_owner_is_not_absent() {
        let path = std::env::temp_dir().join(format!("av1c_starting_{}", std::process::id()));
        let _guard = lock_pid_file(&path, std::process::id()).unwrap();
        let mut loser = std::process::Command::new("sh")
            .args(["-c", "exit 1"])
            .spawn()
            .unwrap();
        loser.wait().unwrap();
        assert_eq!(listen_in(&path), None);
        assert_eq!(
            wait_for_listen(Some(&mut loser), &path, Instant::now())
                .unwrap_err()
                .kind(),
            io::ErrorKind::TimedOut
        );
        append_listen(&path, "127.0.0.1:8399").unwrap();
        assert_eq!(
            wait_for_listen(
                Some(&mut loser),
                &path,
                Instant::now() + Duration::from_secs(1)
            )
            .unwrap(),
            (std::process::id(), "127.0.0.1:8399".parse().unwrap())
        );
        std::fs::remove_file(path).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn startup_waits_for_the_recorded_listen_address() {
        let path = std::env::temp_dir().join(format!("av1c_pid_startup_{}", std::process::id()));
        let _ = std::fs::remove_file(&path);

        let mut exited = std::process::Command::new("sh")
            .args(["-c", "exit 1"])
            .spawn()
            .unwrap();
        assert!(
            wait_for_listen(
                Some(&mut exited),
                &path,
                Instant::now() + Duration::from_secs(5)
            )
            .is_err()
        );

        let mut running = std::process::Command::new("sleep")
            .arg("10")
            .spawn()
            .unwrap();
        let _guard = lock_pid_file(&path, running.id()).unwrap();
        assert!(
            wait_for_listen(
                Some(&mut running),
                &path,
                Instant::now() + Duration::from_millis(300)
            )
            .is_err()
        );
        append_listen(&path, "127.0.0.1:9124").unwrap();
        assert!(
            wait_for_listen(
                Some(&mut running),
                &path,
                Instant::now() + Duration::from_secs(5)
            )
            .is_ok()
        );

        let _ = running.kill();
        let _ = running.wait();
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn the_listen_address_rides_on_the_second_line() {
        let path = std::env::temp_dir().join(format!("av1c_pid_listen_{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let _guard = lock_pid_file(&path, std::process::id()).unwrap();
        assert_eq!(listen_in(&path), None);
        append_listen(&path, "127.0.0.1:9123").unwrap();
        assert_eq!(locked_pid(&path), Some(std::process::id()));
        assert_eq!(listen_in(&path), Some("127.0.0.1:9123".parse().unwrap()));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn pid_guard_removes_its_file_on_drop() {
        let path = std::env::temp_dir().join(format!("av1c_pid_guard_{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let file = lock_pid_file(&path, std::process::id()).unwrap();
        let guard = PidGuard {
            _file: file,
            path: path.clone(),
        };
        assert!(path.exists());
        drop(guard);
        assert!(!path.exists());
    }
}
