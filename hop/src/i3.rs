//! The i3 IPC protocol: "i3-ipc", payload length, message type, JSON payload.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

use serde_json::Value;

pub const RUN_COMMAND: u32 = 0;
pub const GET_WORKSPACES: u32 = 1;
pub const SUBSCRIBE: u32 = 2;
pub const GET_TREE: u32 = 4;

type Res<T> = Result<T, Box<dyn std::error::Error>>;

pub struct I3 {
    s: UnixStream,
}

fn socket_path() -> Res<String> {
    if let Ok(p) = std::env::var("I3SOCK")
        && !p.is_empty() {
            return Ok(p);
        }
    let out = std::process::Command::new("i3").arg("--get-socketpath").output()?;
    let p = String::from_utf8(out.stdout)?.trim().to_owned();
    if p.is_empty() { Err("hop: i3 is not running".into()) } else { Ok(p) }
}

impl I3 {
    pub fn connect() -> Res<Self> {
        Ok(Self { s: UnixStream::connect(socket_path()?)? })
    }

    fn send(&mut self, kind: u32, payload: &str) -> Res<()> {
        let mut m = Vec::with_capacity(14 + payload.len());
        m.extend_from_slice(b"i3-ipc");
        m.extend_from_slice(&(payload.len() as u32).to_ne_bytes());
        m.extend_from_slice(&kind.to_ne_bytes());
        m.extend_from_slice(payload.as_bytes());
        self.s.write_all(&m)?;
        Ok(())
    }

    /// One message from i3: (type, JSON). Event types have the high bit set.
    pub fn read(&mut self) -> Res<(u32, Value)> {
        let mut head = [0u8; 14];
        self.s.read_exact(&mut head)?;
        if &head[..6] != b"i3-ipc" {
            return Err("hop: bad i3 reply".into());
        }
        let len = u32::from_ne_bytes(head[6..10].try_into()?) as usize;
        let kind = u32::from_ne_bytes(head[10..14].try_into()?);
        let mut body = vec![0u8; len];
        self.s.read_exact(&mut body)?;
        Ok((kind, serde_json::from_slice(&body)?))
    }

    pub fn ask(&mut self, kind: u32, payload: &str) -> Res<Value> {
        self.send(kind, payload)?;
        loop {
            let (k, v) = self.read()?;
            if k & 0x8000_0000 == 0 {
                return Ok(v);
            }
        }
    }

    pub fn run(&mut self, cmd: &str) -> Res<Value> {
        let r = self.ask(RUN_COMMAND, cmd)?;
        if std::env::var_os("HOP_DEBUG").is_some() {
            eprintln!("hop: i3 {cmd} -> {r}");
        }
        Ok(r)
    }

    pub fn subscribe(&mut self, events: &str) -> Res<()> {
        let v = self.ask(SUBSCRIBE, events)?;
        if v["success"].as_bool() == Some(true) { Ok(()) } else { Err("hop: i3 refused the subscription".into()) }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct R {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub fn rect(v: &Value) -> R {
    let g = |k: &str| v[k].as_i64().unwrap_or(0) as i32;
    R { x: g("x"), y: g("y"), w: g("width"), h: g("height") }
}

/// Every node, depth first, with its parent.
pub fn walk<'a>(n: &'a Value, parent: Option<&'a Value>, f: &mut dyn FnMut(&'a Value, Option<&'a Value>)) {
    f(n, parent);
    for key in ["nodes", "floating_nodes"] {
        if let Some(kids) = n[key].as_array() {
            for k in kids {
                walk(k, Some(n), f);
            }
        }
    }
}
