use std::collections::HashSet;
use std::process::{Command, Stdio};

use crate::model::Net;

fn nmcli(args: &[&str]) -> Option<String> {
    let o = Command::new("nmcli").args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

fn fields(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut it = line.chars();
    while let Some(c) = it.next() {
        match c {
            '\\' => out.last_mut().unwrap().extend(it.next()),
            ':' => out.push(String::new()),
            c => out.last_mut().unwrap().push(c),
        }
    }
    out
}

fn parse(scan: &str, known: &HashSet<String>) -> Vec<Net> {
    let mut nets: Vec<Net> = Vec::new();
    for l in scan.lines() {
        let f = fields(l);
        let [in_use, ssid, sec, signal] = f.as_slice() else { continue };
        if ssid.is_empty() || ssid == "--" {
            continue;
        }
        let connected = in_use == "*";
        let security = match sec.as_str() {
            "" | "--" => "open",
            s if s.contains("802.1X") || s.contains("EAP") => "eap",
            _ => "psk",
        };
        let strength = signal.parse().unwrap_or(0);
        match nets.iter_mut().find(|n| n.ssid == *ssid) {
            Some(n) => {
                if connected || (!n.connected && strength > n.strength) {
                    n.strength = strength;
                    n.security = security;
                }
                n.connected |= connected;
                n.known |= connected;
            }
            None => nets.push(Net { ssid: ssid.clone(), security, strength, known: connected || known.contains(ssid), connected }),
        }
    }
    nets.sort_by_key(|n| (!n.connected, !n.known, -n.strength));
    nets
}

pub fn list() -> Vec<Net> {
    let known = nmcli(&["-t", "-f", "NAME,TYPE", "connection", "show"])
        .unwrap_or_default()
        .lines()
        .map(fields)
        .filter(|f| f.get(1).is_some_and(|t| t == "802-11-wireless"))
        .map(|mut f| f.swap_remove(0))
        .collect();
    parse(&nmcli(&["-t", "-f", "IN-USE,SSID,SECURITY,SIGNAL", "dev", "wifi", "list", "--rescan", "no"]).unwrap_or_default(), &known)
}

pub fn scan() {
    nmcli(&["dev", "wifi", "rescan"]);
}

pub fn connect(ssid: &str, password: Option<&str>) -> bool {
    match password {
        // never `nmcli ... password PW`: every process can read a command line in /proc
        Some(pw) => connect_secret(ssid, pw).unwrap_or(false),
        None => nmcli(&["connection", "up", "id", ssid]).or_else(|| nmcli(&["dev", "wifi", "connect", ssid])).is_some(),
    }
}

/// Key management for an access point from its flags (NM80211ApSecurityFlags), as nmcli picks it.
fn security(flags: u32, wpa: u32, rsn: u32) -> Option<&'static str> {
    const PRIVACY: u32 = 0x1;
    const PSK: u32 = 0x100;
    const EAP: u32 = 0x200;
    const SAE: u32 = 0x400;
    let all = wpa | rsn;
    if all & PSK != 0 {
        Some("wpa-psk")
    } else if all & SAE != 0 {
        Some("sae")
    } else if all & EAP != 0 {
        None // enterprise networks need more than a password
    } else if flags & PRIVACY != 0 {
        Some("none") // WEP
    } else {
        Some("open")
    }
}

/// Connect to a new secured network: the password goes to NetworkManager over D-Bus, like
/// `nmcli dev wifi connect` does internally. A failed attempt leaves no profile behind.
fn connect_secret(ssid: &str, pw: &str) -> zbus::Result<bool> {
    use std::collections::HashMap;
    use zbus::zvariant::{OwnedObjectPath, Value};
    const NM: &str = "org.freedesktop.NetworkManager";
    let conn = zbus::blocking::Connection::system()?;
    let proxy = |path: &str, iface: &str| -> zbus::Result<zbus::blocking::Proxy<'static>> {
        zbus::blocking::proxy::Builder::new(&conn)
            .destination(NM)?
            .path(path.to_owned())?
            .interface(iface.to_owned())?
            .cache_properties(zbus::proxy::CacheProperties::No)
            .build()
    };
    let nm = proxy("/org/freedesktop/NetworkManager", NM)?;
    let devices: Vec<OwnedObjectPath> = nm.call("GetDevices", &())?;
    // the strongest access point with this name, on any Wi-Fi device
    let mut best: Option<(u8, OwnedObjectPath, OwnedObjectPath, &'static str)> = None;
    for d in devices {
        if proxy(d.as_str(), "org.freedesktop.NetworkManager.Device")?.get_property::<u32>("DeviceType").unwrap_or(0) != 2 {
            continue;
        }
        let aps: Vec<OwnedObjectPath> = proxy(d.as_str(), "org.freedesktop.NetworkManager.Device.Wireless")?.call("GetAllAccessPoints", &())?;
        for ap in aps {
            let a = proxy(ap.as_str(), "org.freedesktop.NetworkManager.AccessPoint")?;
            if a.get_property::<Vec<u8>>("Ssid").unwrap_or_default() != ssid.as_bytes() {
                continue;
            }
            let flag = |k: &str| a.get_property::<u32>(k).unwrap_or(0);
            let Some(km) = security(flag("Flags"), flag("WpaFlags"), flag("RsnFlags")) else { continue };
            let strength: u8 = a.get_property("Strength").unwrap_or(0);
            if best.as_ref().is_none_or(|b| strength > b.0) {
                best = Some((strength, d.clone(), ap.clone(), km));
            }
        }
    }
    let Some((_, dev, ap, km)) = best else { return Ok(false) };
    let mut s: HashMap<&str, HashMap<&str, Value>> = HashMap::new();
    s.insert("connection", HashMap::from([("id", Value::from(ssid)), ("type", Value::from("802-11-wireless"))]));
    s.insert("802-11-wireless", HashMap::from([("ssid", Value::from(ssid.as_bytes().to_vec())), ("mode", Value::from("infrastructure"))]));
    match km {
        "open" => {}
        "none" => {
            // WEP: 5 or 13 characters, or 10 or 26 hex digits, is a key; anything else a passphrase
            let hex = pw.chars().all(|c| c.is_ascii_hexdigit());
            let key = matches!(pw.len(), 5 | 13) || (hex && matches!(pw.len(), 10 | 26));
            s.insert("802-11-wireless-security", HashMap::from([
                ("key-mgmt", Value::from("none")),
                ("wep-key0", Value::from(pw)),
                ("wep-key-type", Value::from(if key { 1u32 } else { 2u32 })),
            ]));
        }
        km => {
            s.insert("802-11-wireless-security", HashMap::from([("key-mgmt", Value::from(km)), ("psk", Value::from(pw))]));
        }
    }
    let (profile, active): (OwnedObjectPath, OwnedObjectPath) = nm.call("AddAndActivateConnection", &(s, &dev, &ap))?;
    let ac = proxy(active.as_str(), "org.freedesktop.NetworkManager.Connection.Active")?;
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let ok = loop {
        match ac.get_property::<u32>("State") {
            Ok(2) => break true,           // activated
            Ok(4) | Err(_) => break false, // deactivated, or already gone
            _ if std::time::Instant::now() > until => break false,
            _ => std::thread::sleep(std::time::Duration::from_millis(250)),
        }
    };
    if !ok {
        let _: zbus::Result<()> = proxy(profile.as_str(), "org.freedesktop.NetworkManager.Settings.Connection")?.call("Delete", &());
    }
    Ok(ok)
}

pub fn disconnect() {
    let devs = nmcli(&["-t", "-f", "DEVICE,TYPE", "dev", "status"]).unwrap_or_default();
    if let Some(dev) = devs.lines().map(fields).find(|f| f.get(1).is_some_and(|t| t == "wifi")) {
        nmcli(&["dev", "disconnect", &dev[0]]);
    }
}

pub fn forget(ssid: &str) {
    nmcli(&["connection", "delete", "id", ssid]);
}

#[cfg(test)]
mod tests {
    #[test]
    fn security_from_flags() {
        use super::security;
        assert_eq!(security(1, 0, 0x188), Some("wpa-psk")); // WPA2 personal
        assert_eq!(security(1, 0, 0x588), Some("wpa-psk")); // WPA2/WPA3 transition
        assert_eq!(security(1, 0, 0x488), Some("sae")); // WPA3 only
        assert_eq!(security(1, 0, 0x288), None); // enterprise
        assert_eq!(security(1, 0, 0), Some("none")); // WEP
        assert_eq!(security(0, 0, 0), Some("open"));
    }

    /// Runs against a mock NetworkManager on a private bus: dbus-run-session -- loka/dev/bus-test.sh
    #[test]
    #[ignore]
    fn connect_secret_over_mock() {
        assert!(super::connect_secret("Mock Cafe", "hunter2-secret").unwrap());
        assert!(!super::connect_secret("Mock Fails", "wrong").unwrap());
        assert!(!super::connect_secret("No Such Net", "x").unwrap());
    }

    use super::*;

    #[test]
    fn escaped_fields_split() {
        assert_eq!(fields(r"*:a\:b\\c:WPA2:59"), ["*", r"a:b\c", "WPA2", "59"]);
        assert_eq!(fields(" :::30"), [" ", "", "", "30"]);
    }

    #[test]
    fn scan_merges_sorts_and_classifies() {
        let known = HashSet::from(["home".to_owned()]);
        let n = parse(" :cafe::40\n :home:WPA2:30\n :home:WPA2:70\n*:corp:WPA2 802.1X:20\n :--:WPA2:90\n", &known);
        let row = |i: usize| (n[i].ssid.as_str(), n[i].security, n[i].strength, n[i].known, n[i].connected);
        assert_eq!(n.len(), 3);
        assert_eq!(row(0), ("corp", "eap", 20, true, true));
        assert_eq!(row(1), ("home", "psk", 70, true, false));
        assert_eq!(row(2), ("cafe", "open", 40, false, false));
    }
}

fn run(cmd: &str, args: &[&str]) -> Option<String> {
    let o = Command::new(cmd).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).trim().to_owned())
}

fn hotspot_bin() -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    format!("{home}/.local/bin/hotspot")
}

/// A Wi-Fi join code (the format phone cameras read) as rows of dark modules.
pub fn join_code(ssid: &str, pass: &str) -> Vec<Vec<bool>> {
    let esc = |s: &str| s.chars().flat_map(|c| if "\\;,:\"".contains(c) { vec!['\\', c] } else { vec![c] }).collect::<String>();
    let text = format!("WIFI:T:WPA;S:{};P:{};;", esc(ssid), esc(pass));
    let Ok(code) = qrcode::QrCode::new(text.as_bytes()) else { return Vec::new() };
    let w = code.width();
    let colors = code.to_colors();
    colors.chunks(w).map(|row| row.iter().map(|c| *c == qrcode::Color::Dark).collect()).collect()
}

/// Does the internet get through the cable, and if not, does its router send us to a login page?
/// `desk net probe IFACE` decides (the same check as Settings and the Wi-Fi sign-in prompt), bound
/// to the cable's interface so Wi-Fi cannot answer for it. None: no cable with a default route.
fn eth_probe() -> Option<(bool, String)> {
    let routes = run("ip", &["-4", "route", "show", "default"])?;
    let iface = routes.lines().find_map(|l| {
        let w: Vec<&str> = l.split_whitespace().collect();
        let dev = w.iter().position(|x| *x == "dev").and_then(|i| w.get(i + 1))?;
        let wired = !std::path::Path::new(&format!("/sys/class/net/{dev}/wireless")).exists() && (dev.starts_with("en") || dev.starts_with("eth"));
        wired.then(|| dev.to_string())
    })?;
    let desk = format!("{}/.local/bin/desk", std::env::var("HOME").unwrap_or_default());
    Some(net_answer(&run(&desk, &["net", "probe", &iface]).unwrap_or_default()))
}

/// `online` | `portal [URL]` | `offline` -> (internet, sign-in page)
fn net_answer(line: &str) -> (bool, String) {
    match line.trim().split_once(' ').unwrap_or((line.trim(), "")) {
        ("online", _) => (true, String::new()),
        ("portal", url) if url.starts_with("http://") || url.starts_with("https://") => (false, url.to_owned()),
        _ => (false, String::new()),
    }
}

/// Hotspot and Tailscale state for the Network page.
pub fn extra() -> crate::model::NetExtra {
    let bin = hotspot_bin();
    let hotspot = run(&bin, &["status"]).unwrap_or_default();
    let mut x = crate::model::NetExtra { hotspot, ..Default::default() };
    if x.hotspot.starts_with("on ") {
        x.hs_name = run(&bin, &["name"]).unwrap_or_default();
        x.hs_pass = run(&bin, &["password"]).unwrap_or_default();
        if !x.hs_pass.is_empty() {
            x.hs_qr = join_code(&x.hs_name, &x.hs_pass);
        }
    }
    x.eth_probe = eth_probe();
    x.vpn = run("tailscale", &["status", "--json"]).and_then(|j| {
        let v: serde_json::Value = serde_json::from_str(&j).ok()?;
        let running = v.get("BackendState")?.as_str()? == "Running";
        let ip = v.pointer("/Self/TailscaleIPs/0").and_then(|i| i.as_str()).unwrap_or("").to_owned();
        Some((running, ip))
    }).or_else(|| Command::new("tailscale").arg("version").output().ok().map(|_| (false, String::new())));
    x
}

/// Turn the hotspot on or off; Err carries what to tell the user.
pub fn hotspot_toggle() -> Result<(), String> {
    let o = Command::new(hotspot_bin()).arg("toggle").env("HOTSPOT_QUIET", "1").stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
    if o.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&o.stderr).trim().trim_start_matches("hotspot: ").to_owned()) }
}

/// Tailscale up or down. It needs this user set as its operator once (./install.sh network).
pub fn vpn_set(on: bool) -> Result<(), String> {
    let o = Command::new("tailscale").arg(if on { "up" } else { "down" }).stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
    if o.status.success() {
        return Ok(());
    }
    let err = String::from_utf8_lossy(&o.stderr);
    if err.contains("denied") || err.contains("operator") {
        Err("Tailscale needs ./install.sh network once (it makes you its operator)".into())
    } else {
        Err(err.lines().next().unwrap_or("tailscale failed").to_owned())
    }
}

#[cfg(test)]
mod join_code_tests {
    #[test]
    fn join_code_is_square() {
        let q = super::join_code("abhiman's laptop", "abc;def");
        assert!(q.len() >= 21);
        assert!(q.iter().all(|r| r.len() == q.len()));
        // finder pattern in the top-left corner
        assert!(q[0][0] && q[0][6] && q[6][0] && !q[1][1]);
    }
}

#[cfg(test)]
mod net_tests {
    use super::net_answer;

    #[test]
    fn net_answers() {
        assert_eq!(net_answer("online\n"), (true, String::new()));
        assert_eq!(net_answer("portal http://10.0.0.1/login"), (false, "http://10.0.0.1/login".into()));
        assert_eq!(net_answer("portal file:///etc/passwd"), (false, String::new()));
        assert_eq!(net_answer("portal"), (false, String::new()));
        assert_eq!(net_answer(""), (false, String::new()));
    }
}
