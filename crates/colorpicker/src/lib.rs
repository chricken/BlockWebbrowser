use browser_core::{BrowserMessage, BrowserModule, ColorTarget};
use tokio::sync::mpsc;

/// HSL → RGB (h: 0..360, s/l: 0..1), als (r, g, b) in 0..255.
pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0) / 360.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match (h * 6.0) as u32 {
        0..=5 if h < 1.0 / 6.0 => (c, x, 0.0),
        0..=5 if h < 2.0 / 6.0 => (x, c, 0.0),
        0..=5 if h < 3.0 / 6.0 => (0.0, c, x),
        0..=5 if h < 4.0 / 6.0 => (0.0, x, c),
        0..=5 if h < 5.0 / 6.0 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    )
}

/// HSV → RGB (je 0..1 bzw. Grad), als (r, g, b) in 0..255.
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match h as u32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    )
}

/// colorpicker-Modul: Farbrad (Hue/Sat) + Helligkeit-Slider.
/// Bestimmt die Primärfarbe und meldet sie als PrimaryColorChanged.
pub struct ColorPicker {
    h: f32,
    s: f32,
    l: f32,
}

impl ColorPicker {
    pub fn new() -> Self {
        Self {
            h: 210.0,
            s: 0.65,
            l: 0.55,
        }
    }

    pub fn current_rgb(&self) -> (u8, u8, u8) {
        hsl_to_rgb(self.h, self.s, self.l)
    }

    fn apply(&mut self, msg: &BrowserMessage) -> Option<BrowserMessage> {
        match msg {
            BrowserMessage::OpenColorPicker => Some(BrowserMessage::ColorPickerOpened),
            BrowserMessage::SetHslTarget { h, s, l, target } => {
                self.h = *h;
                self.s = *s;
                self.l = *l;
                let (r, g, b) = self.current_rgb();
                Some(BrowserMessage::ColorChanged {
                    target: *target,
                    r,
                    g,
                    b,
                })
            }
            _ => None,
        }
    }
}

impl Default for ColorPicker {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserModule for ColorPicker {
    fn name(&self) -> &'static str {
        "colorpicker"
    }

    async fn run(
        &self,
        mut rx: mpsc::Receiver<BrowserMessage>,
        tx: mpsc::Sender<BrowserMessage>,
    ) {
        let mut picker = ColorPicker::new();
        while let Some(msg) = rx.recv().await {
            if let Some(changed) = picker.apply(&msg) {
                let _ = tx.send(changed).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsl_primaries() {
        assert_eq!(hsl_to_rgb(0.0, 1.0, 0.5), (255, 0, 0));
        assert_eq!(hsl_to_rgb(120.0, 1.0, 0.5), (0, 255, 0));
        assert_eq!(hsl_to_rgb(240.0, 1.0, 0.5), (0, 0, 255));
        assert_eq!(hsl_to_rgb(0.0, 0.0, 1.0), (255, 255, 255));
        assert_eq!(hsl_to_rgb(0.0, 0.0, 0.0), (0, 0, 0));
    }

    #[test]
    fn hsl_broadcast() {
        let mut p = ColorPicker::new();
        let out = p.apply(&BrowserMessage::SetHslTarget { h: 0.0, s: 1.0, l: 0.5, target: ColorTarget::Primary });
        assert!(matches!(out, Some(BrowserMessage::ColorChanged { r: 255, g: 0, b: 0, .. })));
        assert!(matches!(
            p.apply(&BrowserMessage::OpenColorPicker),
            Some(BrowserMessage::ColorPickerOpened)
        ));
    }
}
