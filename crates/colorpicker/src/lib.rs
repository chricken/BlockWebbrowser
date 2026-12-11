use browser_core::{BrowserMessage, BrowserModule};
use tokio::sync::mpsc;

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
    hue: f32,
    sat: f32,
    bright: f32,
}

impl ColorPicker {
    pub fn new() -> Self {
        Self {
            hue: 210.0,
            sat: 0.7,
            bright: 0.9,
        }
    }

    pub fn current_rgb(&self) -> (u8, u8, u8) {
        hsv_to_rgb(self.hue, self.sat, self.bright)
    }

    fn apply(&mut self, msg: &BrowserMessage) -> Option<BrowserMessage> {
        match msg {
            BrowserMessage::OpenColorPicker => Some(BrowserMessage::ColorPickerOpened),
            BrowserMessage::SetWheelColor { hue, sat } => {
                self.hue = *hue;
                self.sat = *sat;
                let (r, g, b) = self.current_rgb();
                Some(BrowserMessage::PrimaryColorChanged { r, g, b })
            }
            BrowserMessage::SetBrightness { bright } => {
                self.bright = *bright;
                let (r, g, b) = self.current_rgb();
                Some(BrowserMessage::PrimaryColorChanged { r, g, b })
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
    fn hsv_primaries() {
        assert_eq!(hsv_to_rgb(0.0, 1.0, 1.0), (255, 0, 0));
        assert_eq!(hsv_to_rgb(120.0, 1.0, 1.0), (0, 255, 0));
        assert_eq!(hsv_to_rgb(240.0, 1.0, 1.0), (0, 0, 255));
        assert_eq!(hsv_to_rgb(0.0, 0.0, 1.0), (255, 255, 255));
        assert_eq!(hsv_to_rgb(0.0, 0.0, 0.0), (0, 0, 0));
    }

    #[test]
    fn wheel_and_brightness_broadcast() {
        let mut p = ColorPicker::new();
        p.apply(&BrowserMessage::SetBrightness { bright: 1.0 });
        let out = p.apply(&BrowserMessage::SetWheelColor { hue: 0.0, sat: 1.0 });
        assert!(matches!(out, Some(BrowserMessage::PrimaryColorChanged { r: 255, .. })));
        let out = p.apply(&BrowserMessage::SetBrightness { bright: 0.5 });
        assert!(matches!(out, Some(BrowserMessage::PrimaryColorChanged { .. })));
        assert!(matches!(
            p.apply(&BrowserMessage::OpenColorPicker),
            Some(BrowserMessage::ColorPickerOpened)
        ));
    }
}
