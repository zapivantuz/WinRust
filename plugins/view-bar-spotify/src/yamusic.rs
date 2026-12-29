//! Local YaMusic RS Plus integration. Only a fixed set of playback actions;
//! no network requests, credentials, audio URLs, or external processes.

use crate::media::Snap;
use std::{fs, path::PathBuf};
use windows::{Data::Json::JsonObject, Win32::{Foundation::*, UI::WindowsAndMessaging::*}, core::*};

#[derive(Clone, Copy, Default)]
pub struct Now {
    pub pid: u32,
    pub key: u32,
    pub liked: bool,
    pub disliked: bool,
    pub wave: bool,
    pub volume: Option<u8>,
}

pub fn matches(id: &str) -> bool {
    id.eq_ignore_ascii_case("YaMusicRS.Plus")
        || id.rsplit(['\\', '/']).next().is_some_and(|s| {
            s.eq_ignore_ascii_case("yamusic-rs-plus.exe")
        })
}

fn track_key(id: &str) -> u32 {
    id.bytes().fold(0x811c9dc5u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x01000193))
}

/// Only accept the snapshot for the same track as Windows' media session.
pub fn read(snap: &Snap) -> Option<Now> {
    if !snap.id.as_deref().is_some_and(matches) { return None }
    let file = PathBuf::from(std::env::var_os("APPDATA")?).join("yamusic-rs-plus").join("now-playing.json");
    if fs::metadata(&file).ok()?.len() > 32768 { return None }
    let doc = JsonObject::Parse(&HSTRING::from(fs::read_to_string(file).ok()?)).ok()?;
    let str_prop = |d: &JsonObject, k: &HSTRING| d.GetNamedString(k).ok().map(|s| s.to_string_lossy());
    if str_prop(&doc, h!("schema"))?.as_str() != "yamusic-rs-plus/now-playing-v1"
        || !doc.GetNamedBoolean(h!("taskbar_controls")).unwrap_or(false) { return None }
    let pid = doc.GetNamedNumber(h!("pid")).ok()?;
    if pid < 1.0 || pid > u32::MAX as f64 || pid.fract() != 0.0 { return None }
    let t = doc.GetNamedObject(h!("track")).ok()?;
    let title = str_prop(&t, h!("title"))?;
    let version = str_prop(&t, h!("version"))?;
    let display = if version.is_empty() { title } else { format!("{title} ({version})") };
    if display != snap.title || str_prop(&t, h!("artists"))? != snap.artist
        || str_prop(&t, h!("album"))? != snap.album { return None }
    let id = str_prop(&t, h!("id"))?;
    if id.is_empty() { return None }
    Some(Now {
        pid: pid as u32, key: track_key(&id),
        liked: t.GetNamedBoolean(h!("liked")).unwrap_or(false),
        disliked: t.GetNamedBoolean(h!("disliked")).unwrap_or(false),
        wave: t.GetNamedBoolean(h!("wave_available")).unwrap_or(false),
        volume: doc.GetNamedNumber(h!("volume_percent")).ok()
            .filter(|v| v.is_finite() && (0.0..=100.0).contains(v) && v.fract() == 0.0)
            .map(|v| v as u8),
    })
}

/// The receiver also verifies that the action is enabled and the track key
/// still matches. Never send a pointer or string across process boundaries.
pub fn command(snap: &Snap, code: usize) {
    let _ = send(snap, code);
}

pub fn set_volume(snap: &Snap, percent: u8) -> bool {
    percent <= 100 && send(snap, 100 + usize::from(percent))
}

fn send(snap: &Snap, code: usize) -> bool {
    if crate::media::testing() || !((1..=4).contains(&code) || (100..=200).contains(&code)) { return false; }
    let Some(n) = read(snap) else { return false; };
    if (code == 3 && !n.wave) || (code >= 100 && n.volume.is_none()) { return false; }
    unsafe {
        let Ok(hwnd) = FindWindowW(w!("yamusic_rs_plus_smtc"), None) else { return false; };
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid != n.pid { return false; }
        let msg = RegisterWindowMessageW(w!("YaMusicRS.Plus.TaskbarCommand.v1"));
        msg != 0 && PostMessageW(Some(hwnd), msg, WPARAM(code), LPARAM(n.key as isize)).is_ok()
    }
}

/// Widget UI state; optimistic during dragging, then reconciled with the actual client.
pub struct VolumeState {
    pub value: Option<u8>,
    pub snapshot: Option<Now>,
    last_nonzero: u8,
    pending: Option<(u8, std::time::Instant)>,
    last_read: Option<std::time::Instant>,
    track: u32,
}

impl VolumeState {
    pub fn new() -> Self {
        Self {
            value: None, snapshot: None, pending: None, last_read: None, track: u32::MAX,
            last_nonzero: crate::settings::text("yamusic_last_volume")
                .and_then(|v| v.parse::<u8>().ok()).filter(|v| (1..=100).contains(v)).unwrap_or(50),
        }
    }

    pub fn refresh(&mut self, snap: &Snap) {
        use std::time::{Duration, Instant};
        if self.track != snap.track {
            self.track = snap.track;
            self.pending = None;
            self.last_read = None;
            self.value = None;
            self.snapshot = None;
        }
        if self.last_read.is_some_and(|at| at.elapsed() < Duration::from_millis(220)) { return; }
        self.last_read = Some(Instant::now());
        self.snapshot = read(snap);
        let value = self.snapshot.and_then(|n| n.volume);
        if let Some((wanted, at)) = self.pending {
            if value != Some(wanted) && value.is_some() && at.elapsed() < Duration::from_millis(1000) { return; }
            self.pending = None;
        }
        self.value = value;
        if let Some(v) = value.filter(|v| *v > 0) { self.last_nonzero = v; }
    }

    pub fn set(&mut self, snap: &Snap, v: u8) {
        let Some(old) = self.value else { return; };
        let v = v.min(100);
        if old == v || !set_volume(snap, v) { return; }
        if v == 0 && old > 0 {
            self.last_nonzero = old;
            crate::settings::set("yamusic_last_volume", Some(&old.to_string()));
        } else if v > 0 {
            self.last_nonzero = v;
        }
        self.value = Some(v);
        self.pending = Some((v, std::time::Instant::now()));
    }

    pub fn toggle(&mut self, snap: &Snap) {
        if let Some(v) = self.value { self.set(snap, if v == 0 { self.last_nonzero } else { 0 }); }
    }

    pub fn step(&mut self, snap: &Snap, steps: i32) {
        if let Some(v) = self.value { self.set(snap, (i32::from(v) + steps).clamp(0, 100) as u8); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_player_and_track_key() {
        assert!(matches("YaMusicRS.Plus"));
        assert!(!matches("Spotify.exe"));
        assert!(!matches("NotYaMusicRS.Plus"));
        assert_eq!(track_key("888982"), 0xb667eef4);
    }
}
