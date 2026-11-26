//! One running browser per profile. A second launch hands its addresses to the first
//! and exits, so links opened from other apps land in the window that is already open.
//!
//! The first instance listens on a loopback port and writes the port and a secret to a
//! file in the data directory that only the user can read. Loopback is used instead of a
//! named pipe or socket file because it is the one mechanism the standard library offers
//! on every system.
//!
//! Two launches at the same moment are kept apart by a lock file: only the launch that
//! holds the lock may become the instance, and the others wait for it to start listening.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

const FILE: &str = "instance";
const LOCK: &str = "instance.lock";
/// How long a launch waits for the instance that holds the lock to start listening.
const START_WAIT: Duration = Duration::from_secs(3);
const TIMEOUT: Duration = Duration::from_millis(400);
/// The longest one hand-off may take in total, however slowly the other side writes.
const DEADLINE: Duration = Duration::from_secs(2);
const MAX_URLS: usize = 50;
const MAX_LINE: usize = 8192;

/// Held by the first instance; removes the hand-off file when dropped, and then lets go
/// of the profile lock.
pub struct Guard {
    file: PathBuf,
    _lock: Option<fs::File>,
}

enum Lock {
    /// This launch owns the profile until the file is closed.
    Held(fs::File),
    /// Another launch owns it: it is running, or about to be.
    Busy,
    /// The file system cannot lock (some network drives): fall back to asking the port.
    Unavailable,
}

fn lock(dir: &Path) -> Lock {
    let Ok(file) = fs::OpenOptions::new().write(true).create(true).truncate(false).open(dir.join(LOCK)) else {
        return Lock::Unavailable;
    };
    match file.try_lock() {
        Ok(()) => Lock::Held(file),
        Err(fs::TryLockError::WouldBlock) => Lock::Busy,
        Err(fs::TryLockError::Error(_)) => Lock::Unavailable,
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.file);
    }
}

fn secret() -> Option<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).ok()?;
    Some(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// What became of an attempt to reach a running instance.
#[derive(Debug, PartialEq)]
enum HandOff {
    /// Nothing is listening: this launch is the first.
    Nobody,
    /// The running instance took the addresses.
    Taken,
    /// Something answered the port but did not confirm. Starting a second browser on the
    /// same profile would make the two overwrite each other's files, so the caller gives up.
    Unsure,
}

/// Try to give `urls` to an instance that is already running.
fn hand_off(file: &Path, urls: &[String]) -> HandOff {
    let Ok(text) = fs::read_to_string(file) else { return HandOff::Nobody };
    let mut parts = text.split_whitespace();
    let (Some(port), Some(secret)) = (parts.next().and_then(|p| p.parse::<u16>().ok()), parts.next()) else { return HandOff::Nobody };
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let Ok(mut stream) = TcpStream::connect_timeout(&address, TIMEOUT) else { return HandOff::Nobody };
    let _ = stream.set_read_timeout(Some(DEADLINE));
    let _ = stream.set_write_timeout(Some(TIMEOUT));
    let mut message = format!("{secret}\n");
    for url in urls.iter().take(MAX_URLS) {
        if !url.contains(['\n', '\r']) {
            message.push_str(url);
            message.push('\n');
        }
    }
    message.push('\n');
    if stream.write_all(message.as_bytes()).is_err() {
        return HandOff::Unsure;
    }
    let mut reply = [0u8; 2];
    match stream.read_exact(&mut reply) {
        Ok(()) if &reply == b"ok" => HandOff::Taken,
        // Closed without a word: not our instance (a stale file and a stranger on the port).
        Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => HandOff::Nobody,
        _ => HandOff::Unsure,
    }
}

/// Read one hand-off: the secret, then one address per line, then an empty line.
fn receive(stream: TcpStream, secret: &str) -> Option<Vec<String>> {
    let started = std::time::Instant::now();
    let _ = stream.set_read_timeout(Some(TIMEOUT));
    let _ = stream.set_write_timeout(Some(TIMEOUT));
    let mut reader = BufReader::new(stream.try_clone().ok()?).take((MAX_LINE * (MAX_URLS + 2)) as u64);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    if line.trim_end() != secret {
        return None;
    }
    let mut urls = Vec::new();
    loop {
        if started.elapsed() > DEADLINE {
            return None;
        }
        line.clear();
        if reader.read_line(&mut line).ok()? == 0 {
            break;
        }
        let url = line.trim_end();
        if url.is_empty() {
            break;
        }
        if urls.len() < MAX_URLS && url.len() <= MAX_LINE {
            urls.push(url.to_string());
        }
    }
    let mut stream = stream;
    stream.write_all(b"ok").ok()?;
    Some(urls)
}

/// Become the instance for this data directory, or hand `urls` to the one that already is.
///
/// Returns None when another instance took the addresses: the caller should exit. Otherwise
/// returns a guard to keep alive, and `on_open` is called (on another thread) with the
/// addresses of every later launch.
pub fn claim(dir: &Path, urls: &[String], on_open: impl Fn(Vec<String>) + Send + 'static) -> Option<Guard> {
    let file = dir.join(FILE);
    let not_starting = || {
        crate::attach_console(); // this launch exits right after
        eprintln!("null: another instance seems to be running but did not answer; not starting a second one")
    };
    let lock = match lock(dir) {
        // Nobody else has the profile: a hand-off file left by a crash is simply replaced.
        Lock::Held(lock) => Some(lock),
        Lock::Busy => {
            // The owner may have started a moment ago and not be listening yet.
            let started = std::time::Instant::now();
            loop {
                if hand_off(&file, urls) == HandOff::Taken {
                    return None;
                }
                if started.elapsed() >= START_WAIT {
                    not_starting();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        Lock::Unavailable => match hand_off(&file, urls) {
            HandOff::Nobody => None,
            HandOff::Taken => return None,
            HandOff::Unsure => {
                not_starting();
                return None;
            }
        },
    };
    let guard = Guard { file: file.clone(), _lock: lock };
    // Without a listener this instance still runs, but later launches cannot reach it.
    let deaf = |guard: Guard| {
        eprintln!("null: could not listen for later launches; links from other apps will not open here");
        Some(guard)
    };
    let (Ok(listener), Some(secret)) = (TcpListener::bind((Ipv4Addr::LOCALHOST, 0)), secret()) else { return deaf(guard) };
    let Ok(port) = listener.local_addr().map(|a| a.port()) else { return deaf(guard) };
    if write_private(&file, &format!("{port} {secret}\n")).is_err() {
        return deaf(guard);
    }
    let on_open = std::sync::Arc::new(std::sync::Mutex::new(on_open));
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            // Each connection gets its own short-lived thread, so a slow or silent one
            // cannot keep a real launch waiting.
            let (secret, on_open) = (secret.clone(), on_open.clone());
            std::thread::spawn(move || {
                if let Some(urls) = receive(stream, &secret) {
                    if let Ok(open) = on_open.lock() {
                        open(urls);
                    }
                }
            });
        }
    });
    Some(guard)
}

/// Write a file only the current user can read.
fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    let _ = fs::remove_file(path);
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)?.write_all(text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("null-instance-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn second_launch_hands_its_addresses_to_the_first() {
        let dir = temp_dir("handoff");
        let (tx, rx) = mpsc::channel();
        let guard = claim(&dir, &[], move |urls| tx.send(urls).unwrap()).expect("first instance");
        assert!(dir.join(FILE).exists());

        let urls = vec!["https://a.example/".to_string(), "bad\nline".to_string(), "https://b.example/x".to_string()];
        assert!(claim(&dir, &urls, |_| {}).is_none(), "second launch should hand off");
        let got = rx.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(got, vec!["https://a.example/", "https://b.example/x"]);

        // A launch without addresses still reaches the first instance (to bring it forward).
        assert!(claim(&dir, &[], |_| {}).is_none());
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), Vec::<String>::new());

        drop(guard);
        assert!(!dir.join(FILE).exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_wrong_secret_is_ignored() {
        let dir = temp_dir("secret");
        let (tx, rx) = mpsc::channel();
        let _guard = claim(&dir, &[], move |urls| tx.send(urls).unwrap()).expect("first instance");
        let text = fs::read_to_string(dir.join(FILE)).unwrap();
        let port: u16 = text.split_whitespace().next().unwrap().parse().unwrap();
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        stream.write_all(b"not-the-secret\nhttps://evil.example/\n\n").unwrap();
        let mut reply = Vec::new();
        let _ = stream.read_to_end(&mut reply);
        assert!(reply.is_empty());
        assert!(rx.recv_timeout(Duration::from_millis(300)).is_err());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_silent_connection_does_not_block_a_real_launch() {
        let dir = temp_dir("stall");
        let (tx, rx) = mpsc::channel();
        let _guard = claim(&dir, &[], move |urls| tx.send(urls).unwrap()).expect("first instance");
        let text = fs::read_to_string(dir.join(FILE)).unwrap();
        let port: u16 = text.split_whitespace().next().unwrap().parse().unwrap();
        // Connect and say nothing.
        let _silent = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        assert!(claim(&dir, &["https://a.example/".to_string()], |_| {}).is_none());
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), vec!["https://a.example/"]);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn launches_at_the_same_moment_make_one_instance() {
        let dir = temp_dir("race");
        let (tx, rx) = mpsc::channel();
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(6));
        let launches: Vec<_> = (0..6)
            .map(|n| {
                let (dir, tx, barrier) = (dir.clone(), tx.clone(), barrier.clone());
                std::thread::spawn(move || {
                    barrier.wait();
                    claim(&dir, &[format!("https://{n}.example/")], move |urls| tx.send(urls).unwrap())
                })
            })
            .collect();
        let guards: Vec<Guard> = launches.into_iter().filter_map(|t| t.join().unwrap()).collect();
        assert_eq!(guards.len(), 1, "exactly one launch becomes the instance");
        // The other five each handed their address to it.
        let mut got: Vec<String> = (0..5).flat_map(|_| rx.recv_timeout(Duration::from_secs(2)).unwrap()).collect();
        got.sort();
        got.dedup();
        assert_eq!(got.len(), 5);
        drop(guards);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_stranger_on_a_stale_port_does_not_block_starting() {
        let dir = temp_dir("stranger");
        // A crash left the file behind, and another program now listens on that port.
        let stranger = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        fs::write(dir.join(FILE), format!("{} deadbeef\n", stranger.local_addr().unwrap().port())).unwrap();
        assert!(claim(&dir, &[], |_| {}).is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_stale_file_does_not_block_starting() {
        let dir = temp_dir("stale");
        fs::write(dir.join(FILE), "1 deadbeef\n").unwrap();
        assert!(claim(&dir, &[], |_| {}).is_some());
        fs::write(dir.join(FILE), "garbage").unwrap();
        assert!(claim(&dir, &[], |_| {}).is_some());
        let _ = fs::remove_dir_all(dir);
    }
}
