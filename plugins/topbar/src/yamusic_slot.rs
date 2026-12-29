//! Primary bar reservation for the optional YaMusic widget. No IPC commands are accepted.
use super::*;
use std::cell::Cell;
thread_local! { static ACTIVE: Cell<bool> = const { Cell::new(false) }; }
const LEFT: &[u16] = &[89,97,77,117,115,105,99,82,83,46,80,108,117,115,46,83,108,111,116,76,101,102,116,46,118,49,0];
const RIGHT: &[u16] = &[89,97,77,117,115,105,99,82,83,46,80,108,117,115,46,83,108,111,116,82,105,103,104,116,46,118,49,0];

pub(crate) fn width() -> i32 {
    if ACTIVE.get() && !vert() { sc(240) } else { 0 }
}

pub(crate) unsafe fn poll(hwnd: HWND) -> bool {
    if hwnd != BAR.load(Relaxed) as HWND { return false; }
    let class: Vec<u16> = "YaMusicViewBarV1".encode_utf16().chain([0]).collect();
    let title: Vec<u16> = "View Bar Spotify".encode_utf16().chain([0]).collect();
    let key: Vec<u16> = "YaMusicRS.Plus.WidgetActive.v1".encode_utf16().chain([0]).collect();
    let widget = FindWindowW(class.as_ptr(), title.as_ptr());
    let active = !widget.is_null() && GetPropW(widget, key.as_ptr()) as usize == 1;
    ACTIVE.replace(active) != active
}

pub(crate) unsafe fn publish(hwnd: HWND) {
    if hwnd != BAR.load(Relaxed) as HWND { return; }
    let mut r: RECT = zeroed();
    GetClientRect(hwnd, &mut r);
    let reserved = width();
    if reserved > 0 && r.right > reserved {
        let l = layout(r.right);
        let right = l.apps.0 - sc(4);
        let left = right - sc(232);
        if left > 0 && right <= r.right {
            SetPropW(hwnd, LEFT.as_ptr(), (left + 1) as usize as HANDLE);
            SetPropW(hwnd, RIGHT.as_ptr(), (right + 1) as usize as HANDLE);
            return;
        }
    }
    RemovePropW(hwnd, LEFT.as_ptr());
    RemovePropW(hwnd, RIGHT.as_ptr());
}
