use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub struct Stats {
    prev_total: u64,
    prev_idle: u64,
    rc6: Option<PathBuf>,
    prev_rc6: Option<(u64, Instant)>,
    pub cpu: i32,
    pub mem: i32,
    pub igpu: i32,
}

fn read_small<'a>(p: &Path, buf: &'a mut [u8; 512]) -> Option<&'a str> {
    let mut f = File::open(p).ok()?;
    let n = f.read(buf).ok()?;
    std::str::from_utf8(&buf[..n]).ok()
}

fn cpu_times() -> Option<(u64, u64)> {
    let mut buf = [0u8; 512];
    let s = read_small(Path::new("/proc/stat"), &mut buf)?;
    let line = s.lines().next()?;
    let mut total = 0u64;
    let mut idle = 0u64;
    for (idx, field) in line.split_whitespace().skip(1).enumerate() {
        let v: u64 = field.parse().ok()?;
        total += v;
        if idx == 3 || idx == 4 {
            idle += v;
        }
    }
    Some((total, idle))
}

impl Stats {
    pub fn new() -> Self {
        let rc6 = fs::read_dir("/sys/class/drm").ok().and_then(|d| {
            d.filter_map(|e| e.ok())
                .map(|e| e.path().join("gt/gt0/rc6_residency_ms"))
                .find(|p| p.exists())
        });
        let (t, i) = cpu_times().unwrap_or((0, 0));
        Self { prev_total: t, prev_idle: i, rc6, prev_rc6: None, cpu: -1, mem: -1, igpu: -1 }
    }

    pub fn sample(&mut self) {
        if let Some((t, i)) = cpu_times() {
            let dt = t.saturating_sub(self.prev_total);
            let di = i.saturating_sub(self.prev_idle);
            if let Some(v) = ((dt - di.min(dt)) * 100).checked_div(dt) {
                self.cpu = v as i32;
            }
            self.prev_total = t;
            self.prev_idle = i;
        }
        let mut buf = [0u8; 512];
        if let Some(s) = read_small(Path::new("/proc/meminfo"), &mut buf) {
            let mut total = 0u64;
            let mut avail = 0u64;
            for l in s.lines() {
                let mut it = l.split_whitespace();
                match (it.next(), it.next().and_then(|v| v.parse::<u64>().ok())) {
                    (Some("MemTotal:"), Some(v)) => total = v,
                    (Some("MemAvailable:"), Some(v)) => {
                        avail = v;
                        if total > 0 {
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if let Some(v) = ((total - avail.min(total)) * 100).checked_div(total) {
                self.mem = v as i32;
            }
        }
        if let Some(p) = &self.rc6
            && let Some(r) = read_small(p, &mut buf).and_then(|s| s.trim().parse::<u64>().ok()) {
                let now = Instant::now();
                if let Some((pr, pt)) = self.prev_rc6 {
                    let span = now.duration_since(pt).as_millis() as u64;
                    if let Some(idle) = (r.saturating_sub(pr) * 100).checked_div(span) {
                        self.igpu = (100 - idle.min(100) as i32).clamp(0, 100);
                    }
                }
                self.prev_rc6 = Some((r, now));
            }
    }
}
