//! The window manager loka talks to: i3 over its IPC, or niri when NIRI_SOCKET is set.

use std::os::fd::BorrowedFd;
use std::time::Instant;

use crate::i3::{Focus, I3};
use crate::niri::Niri;

pub enum Wm {
    I3(I3),
    Niri(Niri),
}

impl Wm {
    pub fn new() -> Self {
        match std::env::var("NIRI_SOCKET") {
            Ok(p) if !p.is_empty() => Wm::Niri(Niri::new(p)),
            _ => Wm::I3(I3::new()),
        }
    }

    pub fn connected(&self) -> bool {
        match self {
            Wm::I3(i) => i.connected(),
            Wm::Niri(n) => n.connected(),
        }
    }

    pub fn connect(&mut self) -> bool {
        match self {
            Wm::I3(i) => i.connect(),
            Wm::Niri(n) => n.connect(),
        }
    }

    pub fn retry_due(&self, now: Instant) -> Option<Instant> {
        match self {
            Wm::I3(i) => i.retry_due(now),
            Wm::Niri(n) => n.retry_due(now),
        }
    }

    pub fn fd(&self) -> Option<BorrowedFd<'_>> {
        match self {
            Wm::I3(i) => i.fd(),
            Wm::Niri(n) => n.fd(),
        }
    }

    pub fn workspaces(&mut self) -> (Vec<i32>, i32, Vec<i32>) {
        match self {
            Wm::I3(i) => i.workspaces(),
            Wm::Niri(n) => n.workspaces(),
        }
    }

    pub fn focus(&mut self) -> Focus {
        match self {
            Wm::I3(i) => i.focus(),
            Wm::Niri(n) => n.focus(),
        }
    }

    pub fn command(&mut self, cmd: &str) {
        match self {
            Wm::I3(i) => i.command(cmd),
            Wm::Niri(n) => n.command(cmd),
        }
    }
}
