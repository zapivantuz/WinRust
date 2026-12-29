//! O widget de uma barra: estado, animacoes, desenho e mouse. As medidas sao em DIP (1 = um pixel a 100%).
use crate::{app::{App, post_close}, bars, design::*, gfx::*, media::{self, Do, Repeat}, settings, t, theme::Rgb};
use std::time::{Duration, Instant};
use windows::Win32::{Foundation::*, Graphics::Direct2D::ID2D1Bitmap, UI::{Input::KeyboardAndMouse::ReleaseCapture, WindowsAndMessaging::*}};
use windows_numerics::Matrix3x2;
use windows::core::w;

pub const WIDE: f64 = 232.0; // largura da janela; a pilula se ajusta ao titulo

#[derive(Clone, Copy, PartialEq)]
enum Level { Full, Compact, Disc } // tudo; capa e ondas; so a capa

/// Valor que desliza ate o destino, acelerando e freando.
#[derive(Clone, Copy)]
pub struct Anim { from: f64, to: f64, start: Instant, ms: f64 }
impl Anim {
    pub fn at(v: f64) -> Anim { Anim { from: v, to: v, start: Instant::now(), ms: 0.0 } }
    pub fn go(&mut self, to: f64, _ms: u64, _delay: u64) {
        *self = Self::at(to);
    }
    pub fn now(&self) -> f64 {
        let p = Instant::now().saturating_duration_since(self.start).as_secs_f64() * 1000.0 / self.ms.max(0.001);
        if p >= 1.0 { return self.to }
        let e = if p < 0.5 { 4.0 * p * p * p } else { 1.0 - (2.0 - 2.0 * p).powi(3) / 2.0 };
        self.from + (self.to - self.from) * e
    }
    pub fn moving(&self) -> bool { self.from != self.to && self.start.elapsed().as_secs_f64() * 1000.0 < self.ms }
}

/// Coisas marcadas para daqui a pouco; o numero descarta as que ficaram velhas.
#[derive(Clone, Copy, PartialEq)]
enum Later { Open(u32), Opened(u32), Wave(u32), Gone(u32), Left(u32), Card(u32), Toast(u32) }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit { None, Body, Disc, Seek, Like, Dislike, Wave, Prev, Play, Next, Volume, Shuffle, Repeat }

const CONTROLS: [Hit; 7] = [Hit::Like, Hit::Dislike, Hit::Wave, Hit::Prev, Hit::Play, Hit::Next, Hit::Volume];
const CONTROL_STEP: f64 = 18.0;
const CONTROL_WIDTH: f64 = CONTROL_STEP * CONTROLS.len() as f64;

pub struct Widget {
    pub index: usize, pub hwnd: HWND,
    surface: Option<Surface>, scale: f64, top: bool,
    x: i32, y: i32, w: i32, h: i32,
    pub shown: bool, visible: bool, expanded: bool, hover: bool, over: bool, controls: bool, dragging: bool,
    scene: u32, leave: u32, toasts: u32,
    later: Vec<(Instant, Later)>,
    small: f64, wide: f64, text_w: f64, level: Level, room: f64,
    offset: Option<i32>, group: Option<i32>, icons_end: i32, last_scan: Option<(i32, i32)>, steady: bool,
    fit: String, track: u32, next_tick: Instant, slide: Instant,
    title: Option<Text>, artist: Option<Text>, toast: Option<Text>, cover: Option<ID2D1Bitmap>,
    root: Anim, pill: Anim, info: Anim, cover_a: Anim, controls_a: Anim, eq: Anim, fill: Anim, line_h: Anim, line_a: Anim, texts: Anim, right: Anim, toast_a: Anim,
    pub hot: Hit, down: Option<(Hit, i32, i32)>, down_track: u32,
}

impl Widget {
    pub fn new(index: usize, hwnd: HWND) -> Widget {
        let now = Instant::now();
        let a = Anim::at;
        Widget {
            index, hwnd, surface: None, scale: 1.0, top: false, x: 0, y: 0, w: 0, h: 0,
            shown: false, visible: false, expanded: false, hover: false, over: false, controls: false, dragging: false,
            scene: 0, leave: 0, toasts: 0, later: vec![], small: 30.0, wide: WIDE, text_w: 50.0, level: Level::Full, room: 0.0,
            offset: settings::offset(index), group: None, icons_end: i32::MIN, last_scan: None, steady: false, fit: String::new(), track: u32::MAX, next_tick: now, slide: now,
            title: None, artist: None, toast: None, cover: None,
            root: a(0.0), pill: a(30.0), info: a(0.0), cover_a: a(0.0), controls_a: a(0.0), eq: a(1.0), fill: a(0.0), line_h: a(2.0), line_a: a(1.0), texts: a(1.0), right: a(1.0), toast_a: a(0.0),
            hot: Hit::None, down: None, down_track: 0,
        }
    }

    fn anims(&self) -> [&Anim; 12] { [&self.root, &self.pill, &self.info, &self.cover_a, &self.controls_a, &self.eq, &self.fill, &self.line_h, &self.line_a, &self.texts, &self.right, &self.toast_a] }
    fn after(&mut self, ms: u64, l: Later) { self.later.push((Instant::now() + Duration::from_millis(ms), l)) }

    // ---------- o que esta tocando ----------

    pub fn on_media(&mut self, app: &mut App) {
        if self.index == 0 {
            unsafe {
                if app.m.id.is_some() && !app.m.title.is_empty() {
                    let _ = SetPropW(self.hwnd, w!("YaMusicRS.Plus.WidgetActive.v1"), Some(HANDLE(1usize as _)));
                } else {
                    let _ = RemovePropW(self.hwnd, w!("YaMusicRS.Plus.WidgetActive.v1"));
                }
            }
        }
        if app.m.id.is_none() || app.m.title.is_empty() {
            if self.shown { self.disappear(app); }
            return;
        }
        if self.track != app.m.track { self.show_track(app) }
        if !self.shown { self.appear(app) }
    }

    fn show_track(&mut self, app: &App) {
        self.track = app.m.track;
        self.cover = None;
        self.fit.clear();
        self.fit_width(app);
        if self.expanded { self.cover_a.go(if app.m.cover.is_some() { 1.0 } else { 0.0 }, 350, 0); self.wave() }
    }

    fn appear(&mut self, app: &mut App) {
        self.scene += 1;
        self.shown = true;
        self.expanded = true;
        self.root = Anim::at(1.0);
        self.info = Anim::at(1.0);
        self.cover_a = Anim::at(if app.m.cover.is_some() { 1.0 } else { 0.0 });
        self.scan(app, true);
        self.fit_width(app);
        self.pill = Anim::at(self.wide);
        self.show_controls(true);
        self.place(app);
        self.next_tick = Instant::now() + Duration::from_millis(500);
    }

    fn wave(&mut self) { self.show_controls(true); }

    fn show_controls(&mut self, _on: bool) {
        self.controls = self.level != Level::Disc;
        self.controls_a = Anim::at(if self.controls { 1.0 } else { 0.0 });
        self.eq = Anim::at(0.0);
    }

    fn disappear(&mut self, app: &mut App) {
        self.scene += 1;
        self.shown = false;
        self.expanded = false;
        self.root = Anim::at(0.0);
        self.fit.clear();
        self.place(app);
    }

    /// Um quadro. Devolve em quantos milissegundos quer o proximo.
    pub fn frame(&mut self, app: &mut App) -> u32 {
        let now = Instant::now();
        let mut due = vec![];
        self.later.retain(|l| if l.0 <= now { due.push(l.1); false } else { true });
        for l in due { self.run(app, l) }
        if self.shown && now >= self.next_tick {
            self.next_tick = now + Duration::from_millis(500);
            self.tick(app);
        }
        if self.visible { self.draw(app) }
        let pace = if self.shown { 500 } else { u32::MAX };
        self.later.iter().map(|l| l.0.saturating_duration_since(now).as_millis() as u32 + 1).fold(pace, u32::min)
    }

    fn run(&mut self, app: &mut App, l: Later) {
        match l {
            Later::Open(s) if s == self.scene => {
                self.pill.go(self.wide, 650, 0);
                self.info.go(1.0, 350, 300);
                self.after(450, Later::Opened(s));
            }
            Later::Opened(s) if s == self.scene => {
                self.expanded = true;
                self.cover_a.go(if app.m.cover.is_some() { 1.0 } else { 0.0 }, 350, 0);
                self.wave();
            }
            Later::Wave(s) if s == self.scene => self.show_controls(true),
            Later::Gone(s) if s == self.scene => self.place(app),
            Later::Left(n) if n == self.leave => { self.over = false; app.close_card(self.index); self.fit_width(app) }
            Later::Card(n) if n == self.leave && self.expanded && !self.dragging && !app.menu_open() && settings::preview() => app.open_card(self.index),
            Later::Toast(n) if n == self.toasts => {
                self.texts.go(if self.level == Level::Full { 1.0 } else { 0.0 }, 200, 0);
                self.right.go(1.0, 200, 0);
                self.toast_a.go(0.0, 200, 0);
            }
            _ => {}
        }
    }

    /// Duas vezes por segundo, so enquanto o widget aparece: lugar, espaco livre e hora de sumir.
    fn tick(&mut self, app: &mut App) {
        if app.m.id.is_none() || app.m.title.is_empty() { return self.disappear(app); }
        // barra sem novidade: uma leitura por segundo; algo mudou: confere logo no passo seguinte
        if std::mem::take(&mut self.steady) {} else if self.allowed() && !app.hidden { self.scan(app, false) }
        self.fit_width(app);
        self.place(app);
    }

    // ---------- lugar na barra ----------

    /// Mede o espaco livre ate os icones. Vale depois de duas leituras iguais, para um aviso passageiro nao contar.
    fn scan(&mut self, app: &App, now: bool) {
        if self.dragging || app.menu_open() { return }
        let Some(bar) = bars::get(self.index).filter(|b| b.usable) else { return };
        let s = bar.scale;
        if let Some((l,r)) = bars::reserved(&bar) {
            self.room = (r-l) as f64 / s;
            return;
        }
        if bars::oxid(&bar) { self.room = 0.0; return; }
        let right = self.x + self.w;
        let left = right - (self.pill.now().max(self.small) * s) as i32 - 1;
        let (vis, off) = (self.visible, self.offset);
        let anchor = |group: i32| if vis { right } else { group - off.unwrap_or((6.0 * s) as i32) };
        let Some(mut r) = bars::scan(&bar, if vis { (left, right + 1) } else { (0, 0) }, anchor) else { return };
        // o widget pode estar tapando os ultimos icones: se eles continuam ao lado, vale o fim que ja se conhecia
        if vis && self.icons_end > left && r.1 >= left - (40.0 * s) as i32 { r.1 = self.icons_end }
        let same = self.last_scan == Some(r);
        self.last_scan = Some(r);
        self.steady = same;
        if !now && !same { return }
        self.icons_end = r.1;
        if self.index > 0 { self.group = Some(r.0) }
        // 20 px de folga: o proximo icone que abrir aparece ali e o widget encolhe antes de cobri-lo
        self.room = (anchor(r.0) - r.1) as f64 / s - 20.0;
    }

    fn allowed(&self) -> bool {
        match settings::place() {
            settings::Where::Primary => self.index == 0,
            settings::Where::Others => self.index > 0 || bars::others().is_empty(), // sem outra barra, fica na principal
            settings::Where::All => true,
        }
    }

    pub fn place(&mut self, app: &mut App) {
        let bar = if self.shown && self.allowed() && !app.hidden { bars::get(self.index).filter(|b| bars::reserved(b).is_some() || !bars::oxid(b)) } else { None };
        let show = if self.shown { bars::winrust() && bar.is_some_and(|b| b.usable) && self.room >= self.small } else { self.visible && self.root.now() > 0.01 };
        if !show {
            app.close_card(self.index);
            if self.visible { unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); } }
            self.visible = false;
            if !self.shown { self.surface = None; self.cover = None } // escondido, nao guarda imagem
            return;
        }
        if let Some(bar) = bar {
            // a janela tem exatamente a altura da barra: nada consegue aparecer fora dela
            let s = bar.scale;
            if s != self.scale { self.cover = None; self.fit.clear() }
            (self.scale, self.top) = (s, bar.top);
            // Keep the entire widget within the native taskbar slot.
            self.h = bar.rect.bottom - bar.rect.top;
            (self.w, self.h) = (((self.room.min(WIDE) * s) as i32).max(1), self.h);
            let small = (self.h as f64 / s - 6.0).clamp(18.0, 56.0); // 3 px livres em cima e embaixo, como os botoes da barra
            if small != self.small {
                self.small = small;
                self.cover = None;
                self.fit_width(app);
                self.pill = Anim::at(if self.expanded { self.wide } else { small });
            }
            if !self.dragging {
                let max = (bar.rect.right - self.w).max(bar.rect.left);
                self.x = if let Some((l,r)) = bars::reserved(&bar) {
                    (r - self.w).max(l)
                } else {
                    (self.group.unwrap_or(bar.tray) - self.offset.unwrap_or((6.0 * s) as i32) - self.w).clamp(bar.rect.left, max)
                };
                self.y = bar.rect.top;
            }
        }
        if self.surface.as_ref().is_none_or(|f| (f.w, f.h) != (self.w, self.h)) { self.surface = Surface::new(self.w, self.h).ok() }
        if !self.visible {
            self.visible = true;
            self.draw(app);
            unsafe { let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); }
        }
        if let Some(bar) = bar { bars::keep_above(self.hwnd, bar.hwnd) }
    }

    /// Tamanho da pilula conforme o titulo, o modo compacto e o espaco livre na barra.
    pub fn fit_width(&mut self, app: &App) {
        let key = format!("{}|{}|{}|{}|{:.0}", app.m.track, self.small, app.font, self.scale, self.room);
        if key == self.fit { return }
        self.fit = key;
        let g = &app.gfx;
        let end = 2.0;
        let compact = self.small + 5.0 + CONTROL_WIDTH + end;
        let rest = compact + 6.0;
        let text = (self.room - rest).clamp(34.0, (WIDE - rest).max(34.0));
        self.level = if rest + text <= self.room && rest + text <= WIDE { Level::Full }
            else if compact <= self.room && compact <= WIDE { Level::Compact } else { Level::Disc };
        self.text_w = if self.level == Level::Full { text } else { 0.0 };
        let text = self.text_w.max(1.0);
        self.title = g.text(&app.m.title, &app.font, 11.5, true, Some(13.0), text, 1.0);
        self.artist = g.text(&app.m.artist, &app.font, 10.0, false, Some(12.0), text, 1.0);
        self.wide = match self.level { Level::Full => rest + text, Level::Compact => compact, Level::Disc => self.small };
        let full = if self.level == Level::Full { 1.0 } else { 0.0 };
        self.texts.go(full, 200, 0);
        self.line_a.go(full, 200, 0);
        self.slide = Instant::now();
        if self.expanded { self.pill.go(self.wide, 300, 0); self.show_controls(self.controls) }
    }

    pub fn show_volume(&mut self, app: &App, v: Option<f32>) {
        self.toasts += 1;
        let full = self.level == Level::Full;
        let s = match v { None if full => t("No audio", "Sem áudio").into(), None => "–".into(), Some(v) => format!("{}{:.0}%", if full { "Volume " } else { "" }, v * 100.0) };
        self.toast = app.gfx.text(&s, &app.font, 11.5, true, None, 200.0, 1.0);
        self.texts.go(0.0, 80, 0);
        if !full { self.right.go(0.0, 80, 0) }
        self.toast_a.go(1.0, 80, 0);
        self.after(1300, Later::Toast(self.toasts));
    }

    pub fn restyle(&mut self, app: &App) { self.cover = None; self.fit.clear(); self.fit_width(app) }

    // ---------- desenho ----------

    /// Lugar da pilula na tela, em pixels, para o cartao e o menu; true quando a barra fica no topo.
    pub fn pill_rect(&self) -> (RECT, f64, bool) {
        let s = self.scale;
        let (w, h) = ((self.pill.now() * s) as i32, (self.small * s) as i32);
        let top = self.y + (self.h - h) / 2;
        (RECT { left: self.x + self.w - w, top, right: self.x + self.w, bottom: top + h }, s, self.top)
    }

    /// Actual speaker button rectangle, in screen coordinates.
    pub fn volume_button_rect(&self) -> Option<(RECT, f64, bool)> {
        if !self.visible || !self.expanded || !self.controls || self.level == Level::Disc { return None; }
        let (pill, scale, top) = self.pill_rect();
        let right = pill.right - (2.0 * scale).round() as i32;
        Some((RECT {
            left: right - (CONTROL_STEP * scale).round() as i32,
            right,
            top: self.y,
            bottom: self.y + self.h,
        }, scale, top))
    }

    // ---------- mouse ----------

    fn hit(&self, app: &App, x: i32, y: i32) -> Hit {
        let (x, y) = (x as f64 / self.scale - (self.w as f64 / self.scale - self.pill.now()), y as f64 / self.scale - (self.h as f64 / self.scale - self.small) / 2.0);
        let h = self.small;
        if x < 0.0 || x >= self.pill.now() || y < -3.0 || y > h + 3.0 { return Hit::None }
        if self.level != Level::Disc && self.expanded {
            if self.level == Level::Full && y >= h - 4.0 && x >= h + 5.0 && x <= self.wide - CONTROL_STEP - 6.0 { return Hit::Seek }
            let rx = self.wide - 2.0 - CONTROL_WIDTH;
            if self.controls && x >= rx && x < rx + CONTROL_WIDTH { return CONTROLS[((x - rx) / CONTROL_STEP) as usize] }
        }
        if x < h { Hit::Disc } else { Hit::Body }
    }

    pub fn mouse_move(&mut self, app: &mut App, x: i32, y: i32) {

        if !self.hover {
            self.hover = true;
            self.fill.go(1.0, 120, 0);
            self.slide = Instant::now();
            self.set_over(app, true);
        }
        let hit = self.hit(app, x, y);
        if hit != self.hot {
            self.line_h.go(if hit == Hit::Seek { 4.0 } else { 2.0 }, 120, 0);
            self.hot = hit;
        }
        unsafe { SetCursor(LoadCursorW(None, if matches!(hit, Hit::Seek | Hit::Disc | Hit::Like | Hit::Dislike | Hit::Wave | Hit::Prev | Hit::Play | Hit::Next | Hit::Volume) { IDC_HAND } else { IDC_ARROW }).ok()); }
    }

    pub fn mouse_leave(&mut self, app: &mut App) {
        if self.down.is_some() { return }
        self.hover = false;
        self.hot = Hit::None;
        self.fill.go(0.0, 180, 0);
        self.line_h.go(2.0, 150, 0);
        let on = app.card_hover();
        self.set_over(app, on);
    }

    /// Mouse no widget ou no cartao. A saida espera um pouco, para dar tempo de ir de um ao outro.
    pub fn set_over(&mut self, app: &mut App, on: bool) {
        self.leave += 1;
        if on == self.over && (!on || app.card_of(self.index)) { return }
        if !on { return self.after(350, Later::Left(self.leave)) }
        self.over = true;
        if !self.expanded { return }
        self.fit_width(app);
        self.show_controls(true);
        // No hover pop-up.
    }

    pub fn mouse_down(&mut self, app: &App, x: i32, y: i32) {
        let hit = self.hit(app, x, y);
        self.down = Some((hit, x, self.x));
        self.down_track = app.m.track;
        if hit == Hit::Seek {
            let lx = x as f64 / self.scale - (self.w as f64 / self.scale - self.pill.now()) - self.small - 5.0;
            media::send(Do::Seek(lx / (self.wide - CONTROL_STEP - self.small - 5.0 - if app.glass { self.small / 2.0 } else { 6.0 })));
        }
    }

    pub fn mouse_up(&mut self, app: &mut App, x: i32, y: i32) {
        let Some((hit, ..)) = self.down.take() else { return };
        if self.dragging {
            self.dragging = false;
            if let Some(b) = bars::get(self.index) { self.set_offset(Some(self.group.unwrap_or(b.tray) - self.x - self.w)) }
            return self.place(app);
        }
        if hit != self.hit(app, x, y) { return }
        if matches!(hit, Hit::Like | Hit::Dislike | Hit::Wave) && self.down_track != app.m.track { return; }
        match hit {
            Hit::Like => crate::yamusic::command(&app.m, 1),
            Hit::Dislike => crate::yamusic::command(&app.m, 2),
            Hit::Wave => crate::yamusic::command(&app.m, 3),
            Hit::Volume => app.music_volume.toggle(&app.m),
            Hit::Body | Hit::Disc => app.open_player(),
            _ => press(hit),
        }
    }

    pub fn set_offset(&mut self, v: Option<i32>) { self.offset = v; settings::set_offset(self.index, v) }
}

/// Os textos cortados deslizam ate o fim e voltam, a 30 px por segundo.
fn slide(t: f64, extra: f64) -> f64 {
    let (go, wait) = ((extra / 30.0).max(0.6), 0.9);
    let t = t % (2.0 * wait + 2.0 * go);
    if t < wait { 0.0 } else if t < wait + go { extra * (t - wait) / go } else if t < 2.0 * wait + go { extra } else { extra * (1.0 - (t - 2.0 * wait - go) / go) }
}

pub fn press(hit: Hit) {
    media::send(match hit { Hit::Prev => Do::Prev, Hit::Play => Do::Toggle, Hit::Next => Do::Next, Hit::Shuffle => Do::Shuffle, Hit::Repeat => Do::Repeat, _ => return });
}

mod draw;
mod volume;
mod card;
mod menu;
mod icons;
pub use volume::VolumePopup;
pub use card::Card;
pub use menu::{Act, Menu, SCENERIES, TITLES};
