//! Real-CLI daemon lifecycle tests against throwaway config and data homes.
//!
//! Every process test runs the built binary in a child-specific
//! `XDG_CONFIG_HOME` / `XDG_DATA_HOME` pair so it can never reach, signal or
//! delete the user's own daemon. State is polled with deadlines, never fixed
//! sleeps.

use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_av1converter");
const TOKEN: &str = "lifecycle-fixture-token-0123456789abcdef";
const STARTUP_DEADLINE: Duration = Duration::from_secs(30);

/// A throwaway home with an enabled, loopback-only daemon and a seeded queue.
struct Fixture {
    root: PathBuf,
    port: u16,
    token: String,
    instance: Option<u64>,
}

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "av1c_lifecycle_{}_{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).expect("unique fixture home");
        fs::create_dir_all(root.join("config").join("av1converter")).expect("config home");
        fs::create_dir_all(root.join("data").join("av1converter")).expect("data home");
        let port = free_port();
        fs::write(
            root.join("config").join("av1converter").join("config.toml"),
            format!(
                "[daemon]\nenabled = true\nbind_address = \"127.0.0.1\"\nport = {port}\n\
                 auth_token = \"{TOKEN}\"\n"
            ),
        )
        .expect("config.toml");
        // A terminal job: it is restored untouched and proves the queue
        // survives the lifecycle without doing any media work.
        fs::write(
            root.join("data").join("av1converter").join("queue.json"),
            SEEDED_QUEUE,
        )
        .expect("queue.json");
        Self {
            root,
            port,
            token: TOKEN.to_owned(),
            instance: None,
        }
    }

    fn command(&self, arg: &str) -> Command {
        let mut command = Command::new(BIN);
        command
            .args((!arg.is_empty()).then_some(arg))
            .env("XDG_CONFIG_HOME", self.root.join("config"))
            .env("XDG_DATA_HOME", self.root.join("data"))
            .env("HOME", &self.root)
            .env("TMPDIR", &self.root)
            .env("TMP", &self.root)
            .env("TEMP", &self.root)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if arg.is_empty() {
            // A piped TUI must not open the developer's controlling terminal.
            #[cfg(unix)]
            {
                use std::os::unix::process::CommandExt;
                unsafe {
                    command.pre_exec(|| {
                        if libc::setsid() == -1 {
                            Err(std::io::Error::last_os_error())
                        } else {
                            Ok(())
                        }
                    });
                }
            }
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                command.creation_flags(windows_sys::Win32::System::Threading::DETACHED_PROCESS);
            }
        }
        command
    }

    fn run(&self, arg: &str) -> Output {
        self.command(arg).output().expect("run binary")
    }

    fn config_file(&self) -> PathBuf {
        self.root.join("config/av1converter/config.toml")
    }

    fn pid_file(&self) -> PathBuf {
        self.root.join("data/av1converter/daemon.pid")
    }

    fn queue_file(&self) -> PathBuf {
        self.root.join("data/av1converter/queue.json")
    }

    /// Polls `/api/snapshot` until the daemon answers or the deadline passes.
    fn snapshot(&mut self) -> Option<serde_json::Value> {
        let deadline = Instant::now() + STARTUP_DEADLINE;
        loop {
            if let Some(body) = self.try_snapshot() {
                self.instance = body["instance"].as_u64();
                return Some(body);
            }
            if Instant::now() >= deadline {
                return None;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn try_snapshot(&self) -> Option<serde_json::Value> {
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).ok()?;
        stream.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
        write!(
            stream,
            "GET /api/snapshot HTTP/1.1\r\nHost: 127.0.0.1\r\n\
             Authorization: Bearer {}\r\nConnection: close\r\n\r\n",
            self.token
        )
        .ok()?;
        let mut response = String::new();
        stream.read_to_string(&mut response).ok()?;
        if !response.starts_with("HTTP/1.1 200") {
            return None;
        }
        serde_json::from_str(response.split_once("\r\n\r\n")?.1).ok()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Some(instance) = self.instance
            && self.pid_file().exists()
            && self
                .try_snapshot()
                .and_then(|body| body["instance"].as_u64())
                == Some(instance)
        {
            let _ = self.command("--stop").status();
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("ephemeral port");
    listener.local_addr().expect("local addr").port()
}

const SEEDED_QUEUE: &str = r#"{
  "state": {
    "jobs": [
      {
        "path": "/fixture/survivor.mkv",
        "metadata": null,
        "audio_tracks": [],
        "subtitle_tracks": [],
        "track_selection": {"audio_indices": [], "subtitle_indices": [], "audio_to_opus": []},
        "status": "Done",
        "output_path": null,
        "crf": null,
        "source_size": null,
        "output_size": null,
        "source_deleted": false,
        "source_kept_vmaf": null,
        "remux_only": false,
        "dv_mode": null
      }
    ]
  },
  "ids": [1],
  "next_id": 2
}"#;

#[test]
fn background_start_stop_and_restart_preserve_the_queue() {
    let mut fixture = Fixture::new();

    let started = fixture.run("--start");
    assert!(
        started.status.success(),
        "--start failed: {}",
        String::from_utf8_lossy(&started.stderr)
    );

    let body = fixture.snapshot().expect("daemon answers after --start");
    let first = body["instance"].as_u64().unwrap();
    assert_eq!(body["queue"]["ids"], serde_json::json!([1]));
    assert!(fixture.pid_file().exists(), "--start records a PID");

    let restarted = fixture.run("--restart");
    assert!(
        restarted.status.success(),
        "--restart failed: {}",
        String::from_utf8_lossy(&restarted.stderr)
    );
    let body = fixture.snapshot().expect("daemon answers after --restart");
    let second = body["instance"].as_u64().unwrap();
    assert_eq!(body["queue"]["ids"], serde_json::json!([1]));
    assert_eq!(
        body["queue"]["state"]["jobs"][0]["path"],
        "/fixture/survivor.mkv"
    );
    assert_ne!(first, second, "--restart must yield a new daemon instance");

    let queue = fs::read_to_string(fixture.queue_file()).expect("queue.json after restart");
    assert!(
        queue.contains("survivor.mkv"),
        "the queue survives --restart"
    );

    let stopped = fixture.run("--stop");
    assert!(
        stopped.status.success(),
        "--stop failed: {}",
        String::from_utf8_lossy(&stopped.stderr)
    );
    assert!(
        !fixture.pid_file().exists(),
        "--stop releases the PID record"
    );
    assert!(
        fixture.try_snapshot().is_none(),
        "the stopped daemon no longer answers"
    );

    let queue = fs::read_to_string(fixture.queue_file()).expect("queue.json after --stop");
    assert!(queue.contains("survivor.mkv"), "the queue survives --stop");
}

#[cfg(unix)]
#[test]
fn status_does_not_claim_a_starting_owner_is_listening() {
    let fixture = Fixture::new();
    let mut record = fs::File::create(fixture.pid_file()).unwrap();
    record.try_lock().unwrap();
    write!(record, "{}", std::process::id()).unwrap();
    let result = fixture.run("--status");
    assert!(result.status.success());
    let status = String::from_utf8(result.stdout).unwrap();
    assert!(
        status.contains(&format!("(PID {})", std::process::id())),
        "{status}"
    );
    assert!(!status.contains("http://"), "{status}");
    assert!(status.contains("still starting"), "{status}");
}

#[test]
fn a_missing_daemon_starts_once_then_attaches() {
    let mut fixture = Fixture::new();
    let _ = fixture.run("");
    assert!(fixture.pid_file().exists());
    let first = fixture.snapshot().unwrap();
    let record = fs::read_to_string(fixture.pid_file()).unwrap();
    let log = fixture.pid_file().with_file_name("daemon-startup.log");
    fs::write(&log, "no second launch").unwrap();
    let _ = fixture.run("");
    let config = fs::read_to_string(fixture.config_file()).unwrap();
    fs::write(
        fixture.config_file(),
        config.replace(TOKEN, &"x".repeat(32)),
    )
    .unwrap();
    let refused = fixture.run("");
    assert!(String::from_utf8_lossy(&refused.stderr).contains("daemon.auth_token"));
    assert_eq!(fs::read_to_string(log).unwrap(), "no second launch");
    assert_eq!(fs::read_to_string(fixture.pid_file()).unwrap(), record);
    assert_eq!(fixture.snapshot().unwrap()["instance"], first["instance"]);
}

#[cfg(unix)]
#[test]
fn an_incompatible_or_unresponsive_owner_is_never_replaced() {
    let mut fixture = Fixture::new();
    assert!(fixture.run("--start").status.success());
    let mut snapshot = fixture.snapshot().unwrap();
    assert!(fixture.run("--stop").status.success());
    fixture.instance = None;
    snapshot["version"] = serde_json::json!("3.3.0");
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let addr = server.server_addr().to_ip().unwrap();
    let mut owner = fs::File::create(fixture.pid_file()).unwrap();
    owner.try_lock().unwrap();
    let record = format!("{}\n{addr}\n", std::process::id());
    owner.write_all(record.as_bytes()).unwrap();
    let log = fixture.pid_file().with_file_name("daemon-startup.log");
    fs::write(&log, "no second launch").unwrap();
    let before = fs::read(fixture.queue_file()).unwrap();
    let client = fixture.command("").spawn().unwrap();
    let request = server.recv_timeout(STARTUP_DEADLINE).unwrap().unwrap();
    assert_eq!(request.url(), "/api/snapshot");
    request
        .respond(tiny_http::Response::from_string(snapshot.to_string()))
        .unwrap();
    let refused = client.wait_with_output().unwrap();
    assert!(!refused.status.success());
    let message = String::from_utf8(refused.stderr).unwrap();
    assert!(
        message.contains("3.3.0") && message.contains(env!("CARGO_PKG_VERSION")),
        "{message}"
    );
    drop(server);
    let down = fixture.run("");
    assert!(!down.status.success());
    assert!(
        String::from_utf8_lossy(&down.stderr).contains("not answering"),
        "{down:?}"
    );
    assert_eq!(fs::read_to_string(log).unwrap(), "no second launch");
    assert_eq!(fs::read_to_string(fixture.pid_file()).unwrap(), record);
    assert_eq!(fs::read(fixture.queue_file()).unwrap(), before);
}

#[test]
fn two_first_launches_attach_to_one_instance() {
    let mut fixture = Fixture::new();
    fs::remove_file(fixture.queue_file()).unwrap();
    fs::write(
        fixture.config_file(),
        format!("[daemon]\nport = {}\n", fixture.port),
    )
    .unwrap();
    let first = fixture.command("").spawn().unwrap();
    let second = fixture.command("").spawn().unwrap();
    let outputs = [
        first.wait_with_output().unwrap(),
        second.wait_with_output().unwrap(),
    ];
    let saved: toml::Value =
        toml::from_str(&fs::read_to_string(fixture.config_file()).unwrap()).unwrap();
    fixture.token = saved["daemon"]
        .get("auth_token")
        .and_then(toml::Value::as_str)
        .expect("first launch saves a token")
        .to_owned();
    assert!(fixture.token.len() >= 32);
    let snapshot = fixture.snapshot().unwrap();
    assert_eq!(snapshot["queue"]["ids"], serde_json::json!([]));
    let record = fs::read_to_string(fixture.pid_file()).unwrap();
    let pid = record.lines().next().unwrap();
    let attached = format!(
        "Attached to daemon PID {pid}, instance {}",
        snapshot["instance"]
    );
    let count: usize = fs::read_dir(fixture.pid_file().parent().unwrap())
        .unwrap()
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("av1converter.log.")
        })
        .map(|entry| {
            fs::read_to_string(entry.path())
                .unwrap()
                .matches(&attached)
                .count()
        })
        .sum();
    assert_eq!(count, 2, "{outputs:?}");
    assert!(!saved["daemon"].as_table().unwrap().contains_key("enabled"));
    assert!(fixture.run("--stop").status.success());
}

#[test]
fn implicit_start_requires_consent_for_legacy_work() {
    for backup in [false, true] {
        let mut fixture = Fixture::new();
        let config = fixture.config_file();
        let old = fs::read_to_string(&config)
            .unwrap()
            .replace("enabled = true", "enabled = false");
        let staging = fixture.root.join("staging");
        let orphan = staging.join("rip-999999999-0123456789abcdef");
        fs::create_dir_all(&orphan).unwrap();
        let marker = orphan.join(".av1converter-staging");
        fs::write(&marker, "keep").unwrap();
        let old = format!(
            "{old}\n[disc]\nstaging_directory = '{}'\n",
            staging.display()
        );
        fs::write(&config, &old).unwrap();
        let queue = fixture.queue_file();
        let bak = queue.with_extension("json.bak");
        if backup {
            fs::rename(&queue, &bak).unwrap();
        }
        let result = fixture.run("");
        assert!(!result.status.success());
        assert!(
            String::from_utf8_lossy(&result.stderr).contains("--start"),
            "{result:?}"
        );
        assert_eq!(fs::read_to_string(&config).unwrap(), old);
        assert_eq!(fs::read_to_string(&marker).unwrap(), "keep");
        assert_eq!(
            fs::read_to_string(if backup { &bak } else { &queue }).unwrap(),
            SEEDED_QUEUE
        );
        assert!(!fixture.pid_file().exists());
        assert!(!if backup { &queue } else { &bak }.exists());
        assert!(fixture.run("--start").status.success());
        let snapshot = fixture.snapshot().unwrap();
        assert_eq!(snapshot["queue"]["ids"], serde_json::json!([1]));
        let saved: toml::Value = toml::from_str(&fs::read_to_string(&config).unwrap()).unwrap();
        assert!(saved["daemon"].get("enabled").is_none());
        assert_eq!(
            saved["daemon"]["port"].as_integer(),
            Some(i64::from(fixture.port))
        );
        assert_eq!(saved["daemon"]["auth_token"].as_str(), Some(TOKEN));
        assert!(fixture.run("--stop").status.success());
        let _ = fixture.run("");
        assert!(fixture.pid_file().exists());
        assert_ne!(
            fixture.snapshot().unwrap()["instance"],
            snapshot["instance"]
        );
    }
}

#[test]
fn implicit_start_refuses_network_binds_and_malformed_config() {
    let fixture = Fixture::new();
    for bind in ["0.0.0.0", "::", "192.0.2.1"] {
        let text = format!(
            "[daemon]\nbind_address = '{bind}'\nallow_insecure_lan = true\nbrowse_root = '{}'\nport = {}\n",
            fixture.root.display(),
            fixture.port
        );
        fs::write(fixture.config_file(), &text).unwrap();
        let out = fixture.run("");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("--start"),
            "{out:?}"
        );
        assert_eq!(fs::read_to_string(fixture.config_file()).unwrap(), text);
        assert!(!fixture.pid_file().exists());
    }
    fs::write(fixture.config_file(), "[daemon\n").unwrap();
    let out = fixture.run("");
    assert!(String::from_utf8_lossy(&out.stderr).contains("config.toml"));
    assert_eq!(
        fs::read_to_string(fixture.config_file()).unwrap(),
        "[daemon\n"
    );
    assert!(!fixture.pid_file().exists());
}

#[test]
fn concurrent_starts_leave_one_owner() {
    let mut fixture = Fixture::new();
    let config_file = fixture.config_file();
    let config = fs::read_to_string(&config_file).unwrap().replace(TOKEN, "");
    fs::write(&config_file, config).unwrap();
    let first = fixture.command("--start").spawn().unwrap();
    let second = fixture.command("--start").spawn().unwrap();
    let results = [
        first.wait_with_output().unwrap(),
        second.wait_with_output().unwrap(),
    ];
    assert!(
        results.iter().any(|out| out.status.success()),
        "{results:?}"
    );
    let config = fs::read_to_string(&config_file).unwrap();
    let saved: toml::Value = toml::from_str(&config).unwrap();
    fixture.token = saved["daemon"]["auth_token"].as_str().unwrap().to_owned();
    assert!(fixture.token.len() >= 32);
    let record = fs::read_to_string(fixture.pid_file()).unwrap();
    let pid = record.lines().next().unwrap();
    for result in results {
        let output = if result.status.success() {
            result.stdout
        } else {
            result.stderr
        };
        assert!(
            String::from_utf8_lossy(&output).contains(&format!("(PID {pid})")),
            "{}",
            String::from_utf8_lossy(&output)
        );
    }
    let body = fixture.snapshot().unwrap();
    assert_eq!(body["queue"]["ids"], serde_json::json!([1]));
    assert_eq!(body["queue"]["state"]["jobs"][0]["status"], "Done");
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(fs::read_to_string(&config_file).unwrap(), config);
    assert!(fixture.run("--stop").status.success());
    assert!(!fixture.pid_file().exists());
}

fn assert_start_refused(fixture: &Fixture) {
    let queue = fixture.queue_file();
    let backup = queue.with_extension("json.bak");
    fs::write(&backup, SEEDED_QUEUE).unwrap();
    fs::write(&queue, b"{bad json").unwrap();
    let staging = fixture.root.join("staging/rip-999999999-0123456789abcdef");
    fs::create_dir_all(&staging).unwrap();
    let marker = staging.join(".av1converter-staging");
    fs::write(&marker, b"staged").unwrap();
    // An orphan old enough for the startup sweep, not protected by the active-rip window.
    #[cfg(unix)]
    for path in [&marker, &staging] {
        fs::File::open(path)
            .unwrap()
            .set_modified(std::time::UNIX_EPOCH + Duration::from_secs(1))
            .unwrap();
    }
    let config = fixture.config_file();
    let text = fs::read_to_string(&config).unwrap().replace(TOKEN, "");
    let text = format!(
        "{text}\n[disc]\nstaging_directory = '{}'\n",
        staging.parent().unwrap().display()
    );
    fs::write(&config, &text).unwrap();
    let result = fixture.run("--start");
    if result.status.success() {
        let _ = fixture.run("--stop");
        panic!("unexpected startup: {result:?}");
    }
    assert!(!fixture.pid_file().exists());
    assert_eq!(fs::read(queue).unwrap(), b"{bad json");
    assert_eq!(fs::read_to_string(backup).unwrap(), SEEDED_QUEUE);
    assert_eq!(fs::read(marker).unwrap(), b"staged");
    assert_eq!(fs::read_to_string(config).unwrap(), text);
}

#[test]
fn a_busy_port_leaves_the_queue_untouched() {
    let fixture = Fixture::new();
    let _held = TcpListener::bind(("127.0.0.1", fixture.port)).unwrap();
    assert_start_refused(&fixture);
}

#[test]
fn an_unresolvable_root_blocks_restore() {
    let fixture = Fixture::new();
    let mut config = fs::OpenOptions::new()
        .append(true)
        .open(fixture.config_file())
        .unwrap();
    writeln!(
        config,
        "browse_root = '{}'",
        fixture.root.join("missing").display()
    )
    .unwrap();
    assert_start_refused(&fixture);
}

#[test]
fn an_invalid_bind_address_blocks_restore() {
    let fixture = Fixture::new();
    let config = fs::read_to_string(fixture.config_file()).unwrap();
    fs::write(
        fixture.config_file(),
        config.replace("127.0.0.1", "not an IP"),
    )
    .unwrap();
    assert_start_refused(&fixture);
}

#[test]
fn a_malformed_config_blocks_restore() {
    let fixture = Fixture::new();
    fs::write(fixture.config_file(), "[daemon\n").unwrap();
    assert_start_refused(&fixture);
}

#[test]
fn a_live_legacy_tui_blocks_startup() {
    let mut owner = Fixture::new();
    assert!(owner.run("--start").status.success());
    owner.snapshot().expect("live helper daemon");
    let pid = fs::read_to_string(owner.pid_file()).unwrap();
    let fixture = Fixture::new();
    let lock = fixture.pid_file().with_file_name("tui.lock");
    fs::write(&lock, pid.lines().next().unwrap()).unwrap();
    assert_start_refused(&fixture);
    assert_eq!(
        fs::read_to_string(lock).unwrap(),
        pid.lines().next().unwrap()
    );
}

#[test]
fn a_stale_stop_target_is_not_signalled() {
    // A live process that is not the daemon: the record names it but was never
    // locked by a running daemon and carries no stop event, so stopping must
    // leave it alone rather than signal or force-kill it.
    let fixture = Fixture::new();
    let mut live = spawn_live_helper();
    fs::write(fixture.pid_file(), format!("{}\n127.0.0.1:1\n", live.id())).expect("stale record");

    let _ = fixture.run("--stop");

    assert!(
        live.try_wait().expect("poll helper").is_none(),
        "the stale stop target must not be signalled"
    );
    let _ = live.kill();
    let _ = live.wait();
}

/// A long-lived child process standing in for a daemon that is not one.
fn spawn_live_helper() -> std::process::Child {
    #[cfg(unix)]
    {
        Command::new("sleep")
            .arg("30")
            .spawn()
            .expect("spawn helper")
    }
    #[cfg(windows)]
    {
        Command::new("cmd")
            .args(["/C", "ping", "-n", "30", "127.0.0.1"])
            .spawn()
            .expect("spawn helper")
    }
}
