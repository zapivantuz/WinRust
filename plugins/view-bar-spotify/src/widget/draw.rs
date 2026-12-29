use super::*;

impl Widget {
    pub(super) fn draw(&mut self, app: &App) {
        let Some(surface) = &self.surface else { return };
        let (h, s, glass, th) = (self.small, self.scale, app.glass, &app.theme);
        let px = |v: f64| (v * s).round() / s;
        let pic = if glass { h - 7.0 } else { h - 6.0 };
        if self.cover.is_none() && let Some(c) = &app.m.cover { self.cover = app.gfx.bitmap(&c.small((pic * s).round() as usize)) }
        let (wide, y) = (px(self.pill.now()), px((self.h as f64 / s - h) / 2.0));
        let x = self.w as f64 / s - wide;
        let round = if glass { h / 2.0 } else if th.square { 0.0 } else { 8.0 };
        let info = self.info.now();
        let _ = app.gfx.paint(surface, s, |g| g.clip(rc(x, y, wide, h), || {
            // quase transparente, so para o mouse contar em toda a pilula
            g.rect(rc(x, y, wide, h), 0.0, Rgb(0, 0, 0), 1.01 / 255.0);
            if glass { g.glass(rc(x, y, wide, h), round) } else { g.rect(rc(x, y, wide, h), round, th.hover, self.fill.now()) }

            let bottom = if h >= 28.0 { 3.0 } else { 2.0 } + if glass { 1.0 } else { 0.0 };
            let tx = x + h + 5.0;
            let two = h >= 28.0;
            let ty = px(y + (h - bottom - if two { 25.0 } else { 13.0 }) / 2.0);
            let ta = info * self.texts.now();
            for (text, top, line, color) in [(&self.title, ty, 13.0, th.text), (&self.artist, ty + 13.0, 12.0, th.dim)] {
                if line == 12.0 && !two { continue }
                let extra = text.as_ref().map_or(0.0, |t| t.width - self.text_w);
                let sliding = false;
                let dx = if sliding { slide(self.slide.elapsed().as_secs_f64(), extra) } else { 0.0 };
                if self.level == Level::Full { g.clip(rc(tx, top, self.text_w, line), || g.write(text, tx - dx, top, color, ta, sliding)); }
            }
            if let Some(t) = &self.toast { g.write(&self.toast, tx, px(y + (h - bottom - t.height()) / 2.0), th.text, info * self.toast_a.now(), false) }

            if self.level != Level::Disc {
                let (rx, mid) = (x + self.wide - 2.0 - CONTROL_WIDTH, y + (h - 3.0) / 2.0);
                let local = app.music_volume.snapshot;
                for (i, hit) in CONTROLS.into_iter().enumerate() {
                    let cx = rx + CONTROL_STEP * (i as f64 + 0.5);
                    let ra = info;
                    match hit {
                        Hit::Like | Hit::Dislike | Hit::Wave => {
                            let (icon, active, available) = match hit {
                                Hit::Like => (&app.icons.heart, local.is_some_and(|n| n.liked), local.is_some()),
                                Hit::Dislike => (&app.icons.dislike, local.is_some_and(|n| n.disliked), local.is_some()),
                                _ => (&app.icons.wave, false, local.is_some_and(|n| n.wave)),
                            };
                            let alpha = if available { ra } else { ra * 0.28 };
                            if active && hit == Hit::Like {
                                g.shape(icon, cx - 6.0, mid - 5.0, 1.0, th.text, alpha, None);
                            } else {
                                g.shape(icon, cx - 6.0, mid - 5.0, 1.0, if active { app.accent } else { th.text }, alpha, Some(1.25));
                            }
                        }
                        Hit::Volume => {
                            let value = app.music_volume.value;
                            let icon = if value == Some(0) { &app.icons.muted } else { &app.icons.speaker };
                            let alpha = if value.is_some() { ra } else { ra * 0.28 };
                            g.shape(icon, cx - 6.5, mid - 5.5, 1.0, th.text, alpha, Some(1.15));
                        }
                        Hit::Play => {
                            g.rect(rc(cx - 9.0, mid - 9.0, 18.0, 18.0), 9.0, app.accent, ra);
                            let icon = if app.m.playing { &app.icons.pause } else { &app.icons.play };
                            g.shape(icon, cx - 4.5, mid - 5.5, 1.0, Rgb(25, 25, 25), ra, None);
                        }
                        _ => app.button(g, hit, self.hot == hit, cx, mid, ra),
                    }
                }
            }

            let (lh, lw) = (self.line_h.now(), self.wide - CONTROL_STEP - (h + 5.0) - if glass { h / 2.0 } else { 6.0 });
            let ly = y + h - if glass { 3.0 } else { 1.0 } - lh;
            let la = info * self.line_a.now();
            if self.level == Level::Full && lw > 0.0 {
                g.rect(rc(tx, ly, lw, lh), 0.0, th.text, la * 0.16);
                g.rect(rc(tx, ly, lw * app.m.part(), lh), 0.0, app.accent, la);
            }

            if glass && let Some(r) = &app.ring {
                let c = pt(x + h / 2.0, y + h / 2.0);
                let turn = if app.m.playing { app.started.elapsed().as_secs_f32() * 60.0 % 360.0 } else { 0.0 };
                g.moved(Matrix3x2::rotation_around(turn, c), || g.picture(r, rc(x + 1.0, y + 1.0, h - 2.0, h - 2.0), 0.0, 1.0));
            }
            let ca = self.cover_a.now();
            app.logo(g, x + h / 2.0, y + h / 2.0, if glass { h * 0.5 } else { h * 0.62 }, 1.0 - ca);
            if let Some(b) = &self.cover {
                let c = px((h - pic) / 2.0);
                g.picture(b, rc(x + c, y + c, pic, pic), if glass { h } else if th.square { 0.0 } else { 4.0 }, ca);
            }
        }));
        surface.show(self.hwnd, self.x, self.y, self.root.now());
    }

}
