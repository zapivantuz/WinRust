use super::*;

// A single no-activate popup in the same widget process. Allocate its surface only on hover.
const VOLUME_W: f64 = 42.0;
const VOLUME_H: f64 = 116.0;
const VOLUME_TOP: f64 = 29.0;
const VOLUME_BOTTOM: f64 = 104.0;

fn volume_at(y: f64) -> u8 {
    ((VOLUME_BOTTOM - y) / (VOLUME_BOTTOM - VOLUME_TOP) * 100.0)
        .round().clamp(0.0, 100.0) as u8
}

fn contains(r: RECT, p: POINT) -> bool {
    p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom
}

pub struct VolumePopup {
    pub hwnd: HWND,
    owner: Option<usize>,
    surface: Option<Surface>,
    scale: f64,
    keep_until: Instant,
    dragging: bool,
    last_change: Option<Instant>,
    painted: Option<(u8, i32, i32, i32, i32, Rgb, Rgb, Rgb)>,
}

impl VolumePopup {
    pub fn new(hwnd: HWND) -> Self {
        Self {
            hwnd, owner: None, surface: None, scale: 1.0, keep_until: Instant::now(),
            dragging: false, last_change: None, painted: None,
        }
    }

    fn close(&mut self) {
        if self.dragging { unsafe { let _ = ReleaseCapture(); } }
        if self.owner.take().is_some() {
            unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); }
        }
        self.surface = None;
        self.painted = None;
        self.dragging = false;
    }

    pub fn update(&mut self, app: &App, widgets: &[Widget]) -> bool {
        let Some(value) = app.music_volume.value else { self.close(); return false; };
        if app.menu_open() || app.hidden { self.close(); return false; }
        let mut cursor = POINT::default();
        if unsafe { GetCursorPos(&mut cursor) }.is_err() { self.close(); return false; }
        let hovered = widgets.iter().enumerate().find(|(_, w)| {
            w.hot == Hit::Volume && w.volume_button_rect().is_some_and(|(r, ..)| contains(r, cursor))
        });
        if !self.dragging {
            if let Some((i, _)) = hovered {
                self.owner = Some(i);
                self.keep_until = Instant::now() + Duration::from_millis(320);
            }
        }
        let Some(w) = self.owner.and_then(|i| widgets.get(i)) else { return false; };
        let Some((button, s, top)) = w.volume_button_rect() else { self.close(); return false; };
        let monitor = crate::app::screen(w.hwnd);
        let (width, height) = ((VOLUME_W * s).round() as i32, (VOLUME_H * s).round() as i32);
        let x = ((button.left + button.right - width) / 2)
            .clamp(monitor.left, (monitor.right - width).max(monitor.left));
        let gap = (2.0 * s).round() as i32;
        let y = if top { button.bottom + gap } else { button.top - gap - height };
        let y = y.clamp(monitor.top, (monitor.bottom - height).max(monitor.top));
        let panel = RECT { left: x, top: y, right: x + width, bottom: y + height };
        if contains(button, cursor) || contains(panel, cursor) || self.dragging {
            self.keep_until = Instant::now() + Duration::from_millis(320);
        } else if Instant::now() >= self.keep_until {
            self.close();
            return false;
        }
        self.scale = s;
        if self.surface.as_ref().is_none_or(|f| f.w != width || f.h != height) {
            self.surface = Surface::new(width, height).ok();
            self.painted = None;
        }
        let Some(surface) = &self.surface else { self.close(); return false; };
        let th = &app.theme;
        let key = (value, x, y, width, height, th.bg, th.line, th.text);
        if self.painted != Some(key) {
            let g = &app.gfx;
            let label = g.text(&format!("{value}%"), &app.font, 11.0, true, None, VOLUME_W, 1.0);
            let cy = VOLUME_BOTTOM - (VOLUME_BOTTOM - VOLUME_TOP) * f64::from(value) / 100.0;
            let cx = VOLUME_W / 2.0;
            if g.paint(surface, s, |g| {
                let r = rc(0.5, 0.5, VOLUME_W - 1.0, VOLUME_H - 1.0);
                g.rect(r, 8.0, th.bg, 1.0);
                g.border(r, 8.0, th.line, 1.0);
                if let Some(t) = &label {
                    g.write(&label, (VOLUME_W - t.width) / 2.0, 7.0, th.text, 1.0, false);
                }
                g.rect(rc(cx - 2.0, VOLUME_TOP, 4.0, VOLUME_BOTTOM - VOLUME_TOP), 2.0, th.dim, 0.65);
                if value > 0 {
                    g.rect(rc(cx - 2.0, cy, 4.0, VOLUME_BOTTOM - cy), 2.0, app.accent, 1.0);
                }
                g.rect(rc(cx - 4.5, cy - 4.5, 9.0, 9.0), 4.5, app.accent, 1.0);
            }).is_ok() {
                surface.show(self.hwnd, x, y, 1.0);
                unsafe {
                    if !IsWindowVisible(self.hwnd).as_bool() {
                        let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                        let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                    }
                }
                self.painted = Some(key);
            }
        }
        true
    }

    // Capture permits dragging past the ends; release always commits the final value.
    pub fn begin(&mut self, y: i32) -> Option<u8> {
        if self.owner.is_none() || y as f64 / self.scale < VOLUME_TOP - 6.0 { return None; }
        self.dragging = true;
        self.last_change = Some(Instant::now());
        Some(volume_at(y as f64 / self.scale))
    }

    pub fn drag(&mut self, y: i32) -> Option<u8> {
        if !self.dragging || self.last_change.is_some_and(|t| t.elapsed() < Duration::from_millis(45)) { return None; }
        self.last_change = Some(Instant::now());
        Some(volume_at(y as f64 / self.scale))
    }

    pub fn release(&mut self, y: i32) -> Option<u8> {
        if !std::mem::take(&mut self.dragging) { return None; }
        Some(volume_at(y as f64 / self.scale))
    }

    pub fn cancel(&mut self) { self.dragging = false; }
}

#[cfg(test)]
mod volume_tests {
    use super::*;
    #[test]
    fn volume_slider_endpoints_and_midpoint() {
        assert_eq!(volume_at(VOLUME_TOP), 100);
        assert_eq!(volume_at(VOLUME_BOTTOM), 0);
        assert_eq!(volume_at((VOLUME_TOP + VOLUME_BOTTOM) / 2.0), 50);
        assert_eq!(volume_at(-100.0), 100);
        assert_eq!(volume_at(1000.0), 0);
        assert_eq!(CONTROLS.last(), Some(&Hit::Volume));
        assert_eq!(CONTROL_WIDTH, 126.0);
    }
}

