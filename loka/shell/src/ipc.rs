use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;

use crate::services::{Msg, Waker};

/// The runtime dir, or without one a private ~/.cache/run (0700), as the scripts use: never /tmp,
/// where another user could take the socket name first.
pub fn runtime_dir() -> PathBuf {
    match std::env::var_os("XDG_RUNTIME_DIR").filter(|v| !v.is_empty()) {
        Some(d) => PathBuf::from(d),
        None => {
            let d = PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cache/run");
            let _ = std::os::unix::fs::DirBuilderExt::mode(std::fs::DirBuilder::new().recursive(true), 0o700).create(&d);
            d
        }
    }
}

pub fn path() -> PathBuf {
    // Wayland: named after the Wayland display, which every client of the session sees the same
    // (DISPLAY comes and goes with Xwayland)
    if crate::disp::wayland_wanted() {
        let display = std::env::var("WAYLAND_DISPLAY").unwrap_or_default().replace(['/', '.'], "");
        return runtime_dir().join(format!("loka-{display}.sock"));
    }
    let display = std::env::var("DISPLAY").unwrap_or_default().replace([':', '.'], "");
    runtime_dir().join(format!("loka-{display}.sock"))
}

/// A command is one short line; a client that sends more, or nothing, is dropped.
const MAX_LINE: u64 = 64 * 1024;
const READ_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(2);

pub fn send(msg: &str) -> std::io::Result<String> {
    let mut s = UnixStream::connect(path())?;
    s.write_all(msg.as_bytes())?;
    s.write_all(b"\n")?;
    s.shutdown(std::net::Shutdown::Write)?;
    let mut out = String::new();
    BufReader::new(s).read_line(&mut out)?;
    Ok(out)
}

pub fn serve(w: Waker) -> std::io::Result<()> {
    let p = path();
    if UnixStream::connect(&p).is_ok() {
        return Err(std::io::Error::other("another loka is running on this display"));
    }
    let _ = std::fs::remove_file(&p);
    let listener = UnixListener::bind(&p)?;
    std::thread::Builder::new().name("loka-ipc".into()).stack_size(256 * 1024).spawn(move || {
        for conn in listener.incoming().flatten() {
            // a client that connects and stays silent must not stop every later command
            let _ = conn.set_read_timeout(Some(READ_TIMEOUT));
            let _ = conn.set_write_timeout(Some(READ_TIMEOUT));
            let mut r = BufReader::new(std::io::Read::take(&conn, MAX_LINE));
            let mut line = String::new();
            if r.read_line(&mut line).is_ok() && (line.len() as u64) < MAX_LINE {
                let l = line.trim().to_owned();
                if !l.is_empty() {
                    w.send(Msg::Ipc(l));
                }
                let _ = (&conn).write_all(b"ok\n");
            }
        }
    })?;
    Ok(())
}
