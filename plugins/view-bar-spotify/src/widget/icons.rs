use super::*;

/// Icones dos botoes: aceso = ligado; apagado = o player nao deixa agora.
impl App {
    pub fn button(&self, g: &Gfx, hit: Hit, hot: bool, x: f64, y: f64, a: f64) {
        if a <= 0.0 { return }
        let (m, i) = (&self.m, &self.icons);
        let (on, can) = match hit { Hit::Shuffle => (m.shuffle, m.can_shuffle), Hit::Repeat => (m.repeat != Repeat::Off, m.can_repeat), Hit::Prev => (false, m.can_prev), Hit::Next => (false, m.can_next), _ => (false, true) };
        let color = if on || hot && can { self.accent } else { self.theme.text };
        let a = a * if !can { 0.3 } else if on || hot { 1.0 } else { 0.75 };
        match hit {
            Hit::Prev => g.shape(&i.prev, x - 4.5, y - 4.5, 1.0, color, a, None),
            Hit::Next => g.shape(&i.next, x - 4.5, y - 4.5, 1.0, color, a, None),
            Hit::Play if m.playing => g.shape(&i.pause, x - 4.5, y - 5.5, 1.0, color, a, None),
            Hit::Play => g.shape(&i.play, x - 4.75, y - 5.5, 1.0, color, a, None),
            _ => {
                let t = if hit == Hit::Shuffle { &i.shuffle } else if m.repeat == Repeat::One { &i.once } else { &i.repeat };
                if let Some(s) = t { g.write(t, x - s.width / 2.0, y - s.height() / 2.0, color, a, true) }
            }
        }
    }

    /// Simbolo do player no lugar da capa, enquanto ela nao chega.
    pub fn logo(&self, g: &Gfx, x: f64, y: f64, size: f64, a: f64) {
        if a <= 0.0 { return }
        let (k, x, y) = (size / 20.0, x - size / 2.0, y - size / 2.0);
        if !self.m.spotify() { return g.shape(&self.icons.note, x, y, k, self.theme.text, a, None) }
        g.rect(rc(x, y, size, size), size, self.theme.text, a);
        for (p, w) in self.icons.logo.iter().zip([2.0, 1.7, 1.4]) { g.shape(p, x, y, k, self.theme.bg, a, Some(w)) }
    }
}
