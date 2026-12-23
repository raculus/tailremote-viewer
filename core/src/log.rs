use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::sync::OnceLock;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

const LIMIT_BYTES: u64 = 5 * 1024 * 1024;

enum LogCmd {
    Line(String),
    Flush(Sender<()>),
}

static LOGGER: OnceLock<Sender<LogCmd>> = OnceLock::new();

pub fn log_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    let home = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    #[cfg(not(target_os = "windows"))]
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    home.join(".tailremoteclient")
}

pub fn log_path() -> PathBuf {
    log_dir().join("log.txt")
}

fn format_utc_now() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let total_secs = now.as_secs() as i64;
    let millis = now.subsec_millis();
    let secs_of_day = total_secs.rem_euclid(86_400);
    let days = total_secs.div_euclid(86_400);

    // Howard Hinnant's civil_from_days algorithm.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };

    let hour = secs_of_day / 3_600;
    let min = (secs_of_day % 3_600) / 60;
    let sec = secs_of_day % 60;

    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        y, m, d, hour, min, sec, millis
    )
}

fn open_file(path: &PathBuf) -> std::io::Result<(File, u64)> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(parent, fs::Permissions::from_mode(0o700));
        }
    }
    let file = OpenOptions::new().create(true).append(true).open(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    let size = file.metadata()?.len();
    Ok((file, size))
}

pub fn start() {
    #[cfg(target_os = "windows")]
    let platform = "Windows";
    #[cfg(target_os = "macos")]
    let platform = "macOS";
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let platform = std::env::consts::OS;

    start_with_label(&format!("---- TailRemote Viewer ({platform}) launch ----"));
}

pub fn start_with_label(banner: &str) {
    let _ = LOGGER.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<LogCmd>();
        thread::Builder::new()
            .name("tailremote-log".to_string())
            .spawn(move || {
                let path = log_path();
                let mut file_state: Option<(File, u64)> = None;
                while let Ok(cmd) = rx.recv() {
                    match cmd {
                        LogCmd::Line(line) => {
                            let bytes = line.as_bytes();
                            if file_state.is_none() {
                                file_state = open_file(&path).ok();
                            }
                            if let Some((_, ref mut size)) = file_state {
                                if *size + bytes.len() as u64 > LIMIT_BYTES {
                                    drop(file_state.take());
                                    let prev = path.with_file_name("log.previous.txt");
                                    let _ = fs::remove_file(&prev);
                                    let _ = fs::rename(&path, &prev);
                                    file_state = open_file(&path).ok();
                                }
                            }
                            if let Some((ref mut file, ref mut size)) = file_state {
                                if file.write_all(bytes).is_ok() {
                                    *size += bytes.len() as u64;
                                } else {
                                    file_state = None;
                                }
                            }
                        }
                        LogCmd::Flush(ack) => {
                            if let Some((ref mut file, _)) = file_state {
                                let _ = file.flush();
                                let _ = file.sync_data();
                            }
                            let _ = ack.send(());
                        }
                    }
                }
            })
            .expect("failed to spawn log thread");
        tx
    });
    write(banner);
}

pub fn write(message: &str) {
    if let Some(tx) = LOGGER.get() {
        let sanitized = message.replace(['\r', '\n'], " ");
        let line = format!("{} {}\n", format_utc_now(), sanitized);
        let _ = tx.send(LogCmd::Line(line));
    }
}

pub fn flush() {
    if let Some(tx) = LOGGER.get() {
        let (ack_tx, ack_rx) = mpsc::channel();
        if tx.send(LogCmd::Flush(ack_tx)).is_ok() {
            let _ = ack_rx.recv();
        }
    }
}
