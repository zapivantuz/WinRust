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
    })
}

/// The receiver also verifies that the action is enabled and the track key
/// still matches. Never send a pointer or string across process boundaries.
pub fn command(snap: &Snap, code: usize) {
    if crate::media::testing() || !(1..=4).contains(&code) { return }
    let Some(n) = read(snap) else { return };
    if code == 3 && !n.wave { return }
    unsafe {
        let Ok(hwnd) = FindWindowW(w!("yamusic_rs_plus_smtc"), None) else { return };
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid != n.pid { return }
        let msg = RegisterWindowMessageW(w!("YaMusicRS.Plus.TaskbarCommand.v1"));
        if msg != 0 { let _ = PostMessageW(Some(hwnd), msg, WPARAM(code), LPARAM(n.key as isize)); }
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
