//! UI sounds, played from the sound server's sample cache.
//!
//! At start every sound is decoded once and uploaded to the server (PipeWire's pulse
//! layer keeps it in memory). Playing one is then a single small message on an open
//! socket: no process, no file read, no decoding, and the server mixes it with
//! whatever else is playing. Latency is that of the server (a few ms), so a sound
//! starts on the same frame as the motion it belongs to.
//!
//! A sound comes from `~/.local/share/rice/sounds/<name>.wav` when that file exists
//! (your own picks, imported with `rice-sound import`, never committed: library
//! licences such as Epidemic Sound's forbid passing the files on), else from the
//! generated set in `~/dotfiles/src/loka/sounds/` (made by `loka/sounds/make.py`).
//!
//! The vocabulary: one sound, one meaning, everywhere.
//!   what arrives    alert (the machine needs you now), notify (someone or something wants
//!                   you), connect / disconnect (gained / lost), charge (energy in)
//!   what you did    done (it worked: copied, saved), denied (it did not), on / off (a state
//!                   you can't see changed: mic, Do not Disturb, caffeine), recstart /
//!                   recstop (the screen is, or is no longer, being recorded), arm (press
//!                   again?), screenshot, open / close (the island), tick (volume level)
//!   reward          complete (you finished something: the focus timer); rare, so it may
//!                   be the longest and most musical
//!
//! Rules (the why is in loka/sounds/make.py):
//! - a sound says what the eyes may miss: notifications, connections, charging,
//!   the volume level; never what you just did and watch (switching workspaces)
//! - takes: `open.wav`, `open-2.wav`, `open-3.wav` play in turn, so a sound heard all
//!   day is never quite the same twice; your own `open.wav` replaces all three
//! - the volume tick is a note on the scale: `vol0` (low) to `vol10` (high), else `tick`
//! - priority: while an important sound plays, smaller ones wait their turn (are dropped)
//! - Do not Disturb silences what arrives on its own (notify, connect, disconnect, charge);
//!   what you did yourself still answers. Game mode silences all but `alert`
//! - one sound at most every 70 ms, so a held key does not rattle

use std::collections::HashMap;
use std::ffi::CString;
use std::io::{BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use pulseaudio::protocol::{self, ChannelMap, Command, Prop, SampleFormat, SampleSpec};

/// Every event loka plays, most important first; each needs at least `<name>.wav`.
pub const NAMES: &[&str] = &[
    "alert", "charge", "complete", "notify", "connect", "disconnect", "recstart", "recstop", "screenshot",
    "arm", "denied", "done", "on", "off", "open", "close", "tick",
];

fn priority(event: &str) -> u8 {
    match event {
        "alert" => 5,
        "charge" | "complete" => 4,
        "notify" | "connect" | "disconnect" | "recstart" | "recstop" => 3,
        "screenshot" | "arm" | "denied" => 2,
        "done" | "on" | "off" | "open" | "close" => 1,
        _ => 0,
    }
}

/// Set by the app: Do not Disturb is on.
pub static DND: AtomicBool = AtomicBool::new(false);
/// Set by the app: game mode is on.
pub static GAME: AtomicBool = AtomicBool::new(false);

/// Sounds that arrive on their own, which Do not Disturb holds back.
fn arrives(event: &str) -> bool {
    matches!(event, "notify" | "connect" | "disconnect" | "charge")
}

enum Req {
    Play(&'static str, Option<u8>),
    Reload,
}

static TX: OnceLock<Sender<Req>> = OnceLock::new();

fn send(name: &'static str, step: Option<u8>) {
    if !crate::config::SOUNDS.load(Ordering::Relaxed)
        || (GAME.load(Ordering::Relaxed) && name != "alert")
        || (DND.load(Ordering::Relaxed) && arrives(name))
    {
        return;
    }
    if let Some(tx) = TX.get() {
        let _ = tx.send(Req::Play(name, step));
    }
}

/// Play an event's sound now (its next take).
pub fn play(name: &'static str) {
    send(name, None);
}

/// A state you can't see changed: `on` or `off`.
pub fn toggle(on: bool) {
    play(if on { "on" } else { "off" });
}

/// Play it after `ms`, without holding up the caller (an alert said twice).
pub fn play_after(name: &'static str, ms: u64) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(ms));
        play(name);
    });
}

/// The volume tick, as the note for `level` (0.0 to 1.0) on the scale.
pub fn play_level(level: f32) {
    send("tick", Some((level.clamp(0.0, 1.0) * 10.0).round() as u8));
}

/// Upload every sound again (after `rice-sound import`).
pub fn reload() {
    if let Some(tx) = TX.get() {
        let _ = tx.send(Req::Reload);
    }
}

pub fn start() {
    let (tx, rx) = channel();
    let _ = TX.set(tx);
    let _ = std::thread::Builder::new().name("loka-sound".into()).stack_size(256 * 1024).spawn(move || worker(rx));
}

type Res<T> = Result<T, Box<dyn std::error::Error>>;

struct Conn {
    sock: BufReader<UnixStream>,
    ver: u16,
    seq: u32,
}

impl Conn {
    fn open() -> Res<Self> {
        let path = pulseaudio::socket_path_from_env().ok_or("no audio server")?;
        let mut sock = BufReader::new(UnixStream::connect(path)?);
        sock.get_ref().set_read_timeout(Some(Duration::from_secs(2)))?;
        let cookie = pulseaudio::cookie_path_from_env().and_then(|p| std::fs::read(p).ok()).unwrap_or_default();
        let auth = protocol::AuthParams { version: protocol::MAX_VERSION, supports_shm: false, supports_memfd: false, cookie };
        protocol::write_command_message(sock.get_mut(), 0, &Command::Auth(auth), protocol::MAX_VERSION)?;
        let (_, reply) = protocol::read_reply_message::<protocol::AuthReply>(&mut sock, protocol::MAX_VERSION)?;
        let ver = protocol::MAX_VERSION.min(reply.version);
        let mut props = protocol::Props::new();
        props.set(Prop::ApplicationName, CString::new("loka-sounds")?);
        protocol::write_command_message(sock.get_mut(), 1, &Command::SetClientName(props), ver)?;
        let _ = protocol::read_reply_message::<protocol::SetClientNameReply>(&mut sock, ver)?;
        Ok(Self { sock, ver, seq: 2 })
    }

    fn send(&mut self, cmd: &Command) -> Res<()> {
        protocol::write_command_message(self.sock.get_mut(), self.seq, cmd, self.ver)?;
        self.seq += 1;
        Ok(())
    }

    /// Read one whole reply frame, whatever it carries (the crate's ack reader leaves
    /// the play-sample reply's stream index unread, which would break the next reply).
    fn reply(&mut self) -> Res<Vec<u8>> {
        let mut d = [0u8; 20];
        self.sock.read_exact(&mut d)?;
        let len = u32::from_be_bytes([d[0], d[1], d[2], d[3]]) as usize;
        if len > 1 << 20 {
            return Err("reply too long".into());
        }
        let mut body = vec![0u8; len];
        self.sock.read_exact(&mut body)?;
        // tagstruct: 'L' u32 command, 'L' u32 seq; command 2 is a reply, 0 an error
        match body.get(1..5).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])) {
            Some(2) => Ok(body),
            Some(0) => {
                let code = body.get(11..15).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])).unwrap_or(0);
                Err(format!("audio server refused (error {code})").into())
            }
            other => Err(format!("unexpected message from the audio server ({other:?})").into()),
        }
    }

    fn upload(&mut self, name: &str, w: &Wav) -> Res<()> {
        // PipeWire's pulse layer names the sample from the properties, not the name field
        let mut props = protocol::Props::new();
        props.set(Prop::MediaName, CString::new(name)?);
        props.set(Prop::EventId, CString::new(name)?);
        let params = protocol::UploadStreamParams {
            media_name: Some(CString::new(name)?),
            sample_spec: w.spec,
            channel_map: if w.spec.channels == 2 { ChannelMap::stereo() } else { ChannelMap::mono() },
            length: w.data.len() as u32,
            props,
        };
        self.send(&Command::CreateUploadStream(params))?;
        let (_, r) = protocol::read_reply_message::<protocol::CreateUploadStreamReply>(&mut self.sock, self.ver)?;
        let mut off = 0usize;
        for chunk in w.data.chunks(32 * 1024) {
            protocol::write_memblock(self.sock.get_mut(), r.channel, chunk, 0)?;
            off += chunk.len();
        }
        debug_assert_eq!(off, w.data.len());
        self.sock.get_mut().flush()?;
        self.send(&Command::FinishUploadStream(r.channel))?;
        self.reply()?;
        Ok(())
    }

    fn remove(&mut self, name: &str) -> Res<()> {
        self.send(&Command::RemoveSample(CString::new(name)?))?;
        self.reply()?;
        Ok(())
    }

    fn play(&mut self, name: &str) -> Res<()> {
        self.send(&Command::PlaySample(protocol::PlaySampleParams {
            sink_index: None,
            sink_name: None,
            volume: protocol::Volume::NORM.as_u32(),
            name: CString::new(name)?,
            props: protocol::Props::new(),
        }))?;
        self.reply()?;
        Ok(())
    }
}

fn own_dir() -> PathBuf {
    crate::config::home().join(".local/share/rice/sounds")
}

fn builtin_dir() -> PathBuf {
    crate::config::assets().join("sounds")
}

/// The files for one event, in the order they take turns: your own if you have one,
/// else the built-in takes. Volume steps are separate events (`vol0` .. `vol10`).
pub fn files(event: &str) -> Vec<PathBuf> {
    // your own sound wins, with its takes (rice-sound import makes -2 and -3)
    let dir = if own_dir().join(format!("{event}.wav")).is_file() { own_dir() } else { builtin_dir() };
    [event.to_owned(), format!("{event}-2"), format!("{event}-3")]
        .iter()
        .map(|n| dir.join(format!("{n}.wav")))
        .filter(|p| p.is_file())
        .collect()
}

fn events() -> Vec<String> {
    let mut v: Vec<String> = NAMES.iter().map(|n| (*n).to_owned()).collect();
    // your own tick replaces the built-in scale, unless you have a scale of your own too
    // (rice-sound import tick makes one: vol0..vol10 from your tick)
    if !own_dir().join("tick.wav").is_file() || own_dir().join("vol5.wav").is_file() {
        v.extend((0..=10).map(|i| format!("vol{i}")));
    }
    v
}

/// What the cache holds: event -> (sample names in turn, length of the first).
type Table = HashMap<String, (Vec<String>, Duration)>;

fn upload_all(c: &mut Conn) -> Res<Table> {
    let mut t = Table::new();
    for ev in events() {
        let mut names = Vec::new();
        let mut len = Duration::ZERO;
        for (i, path) in files(&ev).iter().enumerate() {
            match std::fs::read(path).map_err(Into::into).and_then(|b| Wav::parse(&b)) {
                Ok(w) => {
                    let name = format!("loka-{ev}-{i}");
                    c.upload(&name, &w)?;
                    if names.is_empty() {
                        len = w.duration();
                    }
                    names.push(name);
                }
                Err(e) => eprintln!("loka: sound {}: {e}", path.display()),
            }
        }
        if !names.is_empty() {
            t.insert(ev, (names, len));
        }
    }
    Ok(t)
}

struct Player {
    conn: Option<(Conn, Table)>,
    turn: HashMap<String, usize>,
    last: Instant,
    /// The important sound playing now: its priority and when it ends.
    busy: (u8, Instant),
    /// No reconnect and upload before this (after one that did not help).
    retry_at: Instant,
}

impl Player {
    fn ensure(&mut self) {
        if self.conn.is_none() {
            self.conn = match Conn::open().and_then(|mut c| upload_all(&mut c).map(|t| (c, t))) {
                Ok(ct) => Some(ct),
                Err(e) => {
                    eprintln!("loka: sounds: {e}");
                    None
                }
            };
        }
    }

    fn play(&mut self, event: &str, step: Option<u8>) {
        let now = Instant::now();
        let prio = priority(event);
        if now.duration_since(self.last) < Duration::from_millis(70) && prio == 0 {
            return;
        }
        if now < self.busy.1 && prio < self.busy.0 {
            return; // something more important is still sounding
        }
        self.ensure();
        let Some((_, table)) = self.conn.as_ref() else { return };
        let key = match step {
            Some(i) if table.contains_key(&format!("vol{i}")) => format!("vol{i}"),
            _ => event.to_owned(),
        };
        let Some((names, len)) = table.get(&key) else { return };
        let turn = self.turn.entry(key.clone()).or_default();
        let name = names[*turn % names.len()].clone();
        *turn += 1;
        self.last = now;
        if prio > 0 {
            self.busy = (prio, now + len.mul_f32(0.8));
        }
        let ok = self.conn.as_mut().is_some_and(|(c, _)| c.play(&name).is_ok());
        if !ok && now >= self.retry_at {
            // the server restarted (and lost the cache): reconnect, upload, retry once.
            // It answers "no such entity" also when there is no output at all, so this
            // happens at most every 30 s, not a full upload for every sound.
            self.conn = None;
            self.ensure();
            let again = self.conn.as_mut().is_some_and(|(c, _)| c.play(&name).is_ok());
            if !again {
                self.retry_at = now + Duration::from_secs(30);
            }
        }
    }
}

fn worker(rx: Receiver<Req>) {
    let now = Instant::now();
    let mut p = Player { conn: None, turn: HashMap::new(), last: now, busy: (0, now), retry_at: now };
    // samples go up at start, so the first sound is as fast as any other
    p.ensure();
    while let Ok(r) = rx.recv() {
        match r {
            Req::Reload => {
                // take the old samples out of the server first: a sound that now has fewer
                // takes (your own file instead of three built-in ones) leaves none behind
                if let Some((mut c, table)) = p.conn.take() {
                    for (names, _) in table.values() {
                        for n in names {
                            let _ = c.remove(n);
                        }
                    }
                }
                p.ensure();
            }
            Req::Play(name, step) => p.play(name, step),
        }
    }
}

/// A RIFF WAVE file: 16-bit integer or 32-bit float PCM, mono or stereo, any rate.
pub struct Wav {
    pub spec: SampleSpec,
    pub data: Vec<u8>,
}

impl Wav {
    pub fn duration(&self) -> Duration {
        let frame = self.spec.channels as usize * if self.spec.format == SampleFormat::S16Le { 2 } else { 4 };
        Duration::from_secs_f64((self.data.len() / frame) as f64 / self.spec.sample_rate as f64)
    }

    pub fn parse(b: &[u8]) -> Res<Self> {
        if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
            return Err("not a WAV file".into());
        }
        let u16le = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
        let u32le = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        let (mut spec, mut data) = (None, None);
        let mut i = 12;
        while i + 8 <= b.len() {
            let len = u32le(i + 4) as usize;
            let body = i + 8;
            let end = body.checked_add(len).filter(|&e| e <= b.len()).ok_or("cut-off WAV file")?;
            match &b[i..i + 4] {
                b"fmt " if len >= 16 => {
                    let (fmt, ch, rate, bits) = (u16le(body), u16le(body + 2), u32le(body + 4), u16le(body + 14));
                    // 0xFFFE: extensible; its sub-format is at +24 (first two bytes)
                    let fmt = if fmt == 0xFFFE && len >= 26 { u16le(body + 24) } else { fmt };
                    let format = match (fmt, bits) {
                        (1, 16) => SampleFormat::S16Le,
                        (3, 32) => SampleFormat::Float32Le,
                        _ => return Err(format!("unsupported WAV format {fmt}/{bits} bit").into()),
                    };
                    if !(1..=2).contains(&ch) || !(8000..=192_000).contains(&rate) {
                        return Err("unsupported channels or rate".into());
                    }
                    spec = Some(SampleSpec { format, channels: ch as u8, sample_rate: rate });
                }
                b"data" => data = Some(b[body..end].to_vec()),
                _ => {}
            }
            i = end + (len & 1);
        }
        let spec = spec.ok_or("no fmt chunk")?;
        let mut data = data.ok_or("no data chunk")?;
        let frame = spec.channels as usize * if spec.format == SampleFormat::S16Le { 2 } else { 4 };
        data.truncate(data.len() / frame * frame);
        if data.is_empty() || data.len() > 4 << 20 {
            return Err("empty, or longer than a UI sound should be".into());
        }
        Ok(Self { spec, data })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(fmt: u16, ch: u16, bits: u16, data: &[u8]) -> Vec<u8> {
        let mut v = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0".to_vec();
        v.extend(fmt.to_le_bytes());
        v.extend(ch.to_le_bytes());
        v.extend(48000u32.to_le_bytes());
        v.extend((48000u32 * ch as u32 * bits as u32 / 8).to_le_bytes());
        v.extend((ch * bits / 8).to_le_bytes());
        v.extend(bits.to_le_bytes());
        v.extend(b"LIST\x03\0\0\0abc\0");
        v.extend(b"data");
        v.extend((data.len() as u32).to_le_bytes());
        v.extend(data);
        v
    }

    #[test]
    fn parses_pcm_and_skips_odd_chunks() {
        let w = Wav::parse(&wav(1, 2, 16, &[1, 0, 2, 0, 3, 0, 4, 0, 9])).unwrap();
        assert_eq!(w.spec.channels, 2);
        assert_eq!(w.spec.format, SampleFormat::S16Le);
        assert_eq!(w.data.len(), 8, "a half frame at the end is dropped");
        let f = Wav::parse(&wav(3, 1, 32, &[0; 8])).unwrap();
        assert_eq!(f.spec.format, SampleFormat::Float32Le);
    }

    #[test]
    fn refuses_bad_files() {
        assert!(Wav::parse(b"nope").is_err());
        assert!(Wav::parse(&wav(1, 1, 24, &[0; 6])).is_err());
        let mut cut = wav(1, 1, 16, &[0; 64]);
        cut.truncate(cut.len() - 10);
        assert!(Wav::parse(&cut).is_err());
    }

    #[test]
    fn every_sound_ships() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../sounds");
        for n in events() {
            let b = std::fs::read(dir.join(format!("{n}.wav"))).unwrap_or_else(|_| panic!("sounds/{n}.wav missing"));
            let w = Wav::parse(&b).unwrap();
            // the one reward may ring a little longer; everything else stays under a second
            let limit = if n == "complete" { Duration::from_millis(1500) } else { Duration::from_secs(1) };
            assert!(w.duration() < limit, "{n} is too long for a UI sound");
        }
    }
}
