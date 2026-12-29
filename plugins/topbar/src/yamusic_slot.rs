//! Primary horizontal bar reservation for the optional YaMusic widget. No IPC commands are accepted.
use super::*;
use std::cell::Cell;
thread_local! { static ACTIVE: Cell<bool> = const { Cell::new(false) }; }

const fn ascii_wide<const N: usize>(s: &[u8; N]) -> [u16; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < N { out[i] = s[i] as u16; i += 1; }
    out
}
const CLASS: &[u16] = &ascii_wide(b"YaMusicViewBarV1\0");
const TITLE: &[u16] = &ascii_wide(b"View Bar Spotify\0");
const ACTIVE_KEY: &[u16] = &ascii_wide(b"YaMusicRS.Plus.WidgetActive.v1\0");
const LEFT: &[u16] = &ascii_wide(b"YaMusicRS.Plus.SlotLeft.v1\0");
const RIGHT: &[u16] = &ascii_wide(b"YaMusicRS.Plus.SlotRight.v1\0");

pub(crate) fn width() -> i32 {
    if ACTIVE.get() && !vert() && !winrust_common::style::caelestia() { sc(240) } else { 0 }
}

pub(crate) unsafe fn poll(hwnd: HWND) -> bool {
    if hwnd != BAR.load(Relaxed) as HWND { return false; }
    let widget = FindWindowW(CLASS.as_ptr(), TITLE.as_ptr());
    let active = !widget.is_null() && GetPropW(widget, ACTIVE_KEY.as_ptr()) as usize == 1;
    ACTIVE.replace(active) != active
}

fn bounds(bar_width: i32, tray_start: i32, reserved: i32, gap: i32, widget_width: i32) -> Option<(i32, i32)> {
    let right = tray_start - gap;
    let left = right - widget_width;
    (reserved >= widget_width + gap && bar_width > reserved && left > 0 && right <= bar_width).then_some((left, right))
}

pub(crate) unsafe fn publish(hwnd: HWND) {
    if hwnd != BAR.load(Relaxed) as HWND { return; }
    let mut r: RECT = zeroed();
    GetClientRect(hwnd, &mut r);
    let reserved = width();
    if reserved > 0 {
        let l = layout(r.right);
        if let Some((left, right)) = bounds(r.right, l.apps.0, reserved, sc(4), sc(232)) {
            if GetPropW(hwnd, LEFT.as_ptr()) as usize != (left + 1) as usize {
                SetPropW(hwnd, LEFT.as_ptr(), (left + 1) as usize as HANDLE);
            }
            if GetPropW(hwnd, RIGHT.as_ptr()) as usize != (right + 1) as usize {
                SetPropW(hwnd, RIGHT.as_ptr(), (right + 1) as usize as HANDLE);
            }
            return;
        }
    }
    RemovePropW(hwnd, LEFT.as_ptr());
    RemovePropW(hwnd, RIGHT.as_ptr());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slot_is_before_tray_and_inside_bar() {
        assert_eq!(bounds(1920, 1600, 240, 4, 232), Some((1364, 1596)));
        assert_eq!(bounds(1100, 850, 360, 6, 348), Some((496, 844)));
        assert_eq!(bounds(200, 190, 240, 4, 232), None);
        assert_eq!(bounds(1100, 200, 240, 4, 232), None);
        assert_eq!(bounds(1100, 1200, 240, 4, 232), None);
        assert_eq!(bounds(1100, 850, 0, 4, 232), None);
    }
}
