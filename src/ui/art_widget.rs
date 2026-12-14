use crate::core::art::{AsciiFrame, Rgb};
use crate::core::fft::{AnalysisFrame, WAVE_POINTS};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::Widget;

pub struct AsciiFrameWidget<'a> {
    pub frame: &'a AsciiFrame,
}

impl Widget for AsciiFrameWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let w = (area.width as usize).min(self.frame.width);
        let h = (area.height as usize).min(self.frame.height);
        for row in 0..h {
            for col in 0..w {
                let src = self.frame.cells[row * self.frame.width + col];
                if let Some(cell) = buf.cell_mut((area.x + col as u16, area.y + row as u16)) {
                    cell.set_char(src.ch);
                    if src.ch != ' ' {
                        cell.set_fg(Color::Rgb(src.fg.r, src.fg.g, src.fg.b));
                    }
                    if let Some(bg) = src.bg {
                        cell.set_bg(Color::Rgb(bg.r, bg.g, bg.b));
                    }
                }
            }
        }
    }
}

pub struct WaveformWidget<'a> {
    pub analysis: &'a AnalysisFrame,
    pub accent1: Rgb,
    pub accent2: Rgb,
    pub active: bool,
}

impl Widget for WaveformWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        const BRAILLE_BITS: [[u8; 4]; 2] = [
            [0x01, 0x02, 0x04, 0x40],
            [0x08, 0x10, 0x20, 0x80],
        ];
        let w = area.width as usize;
        let h = area.height as usize;
        if w < 4 || h < 2 {
            return;
        }

        let sub_w = w * 2;
        let sub_h = h * 4;
        let mid_y = (sub_h - 1) as f32 * 0.5;
        let max_amp = (sub_h as f32 * 0.45).max(1.0);

        let mut grid = vec![0u8; w * h];
        let mut prev_range: Option<(usize, usize)> = None;

        for sx in 0..sub_w {
            let (y_lo, y_hi) = if self.active {
                let pos = sx as f32 * (WAVE_POINTS - 1) as f32 / (sub_w - 1).max(1) as f32;
                let idx0 = (pos.floor() as usize).min(WAVE_POINTS - 1);
                let idx1 = (idx0 + 1).min(WAVE_POINTS - 1);
                let frac = pos - idx0 as f32;
                let (mn0, mx0) = self.analysis.wave[idx0];
                let (mn1, mx1) = self.analysis.wave[idx1];
                let mn = ((mn0 + (mn1 - mn0) * frac) * 1.15).clamp(-1.0, 1.0);
                let mx = ((mx0 + (mx1 - mx0) * frac) * 1.15).clamp(-1.0, 1.0);
                let y_top = (mid_y - mx * max_amp).round().clamp(0.0, (sub_h - 1) as f32) as usize;
                let y_bot = (mid_y - mn * max_amp).round().clamp(0.0, (sub_h - 1) as f32) as usize;
                (y_top.min(y_bot), y_top.max(y_bot))
            } else {
                let y = mid_y.round() as usize;
                (y, y)
            };

            let (draw_lo, draw_hi) = if let Some((p_lo, p_hi)) = prev_range {
                (y_lo.min(p_hi), y_hi.max(p_lo))
            } else {
                (y_lo, y_hi)
            };
            prev_range = Some((y_lo, y_hi));

            let cell_x = sx / 2;
            let dot_x = sx % 2;
            for sy in draw_lo..=draw_hi {
                let cell_y = sy / 4;
                let dot_y = sy % 4;
                grid[cell_y * w + cell_x] |= BRAILLE_BITS[dot_x][dot_y];
            }
        }

        for row in 0..h {
            for col in 0..w {
                let bits = grid[row * w + col];
                if bits == 0 {
                    continue;
                }
                let ch = char::from_u32(0x2800 + bits as u32).unwrap_or(' ');
                let fg = if self.active {
                    let t = col as f32 / w.saturating_sub(1).max(1) as f32;
                    let c = lerp_rgb(self.accent1, self.accent2, t);
                    Color::Rgb(c.r, c.g, c.b)
                } else {
                    Color::Rgb(56, 66, 84)
                };
                if let Some(cell) = buf.cell_mut((area.x + col as u16, area.y + row as u16)) {
                    cell.set_char(ch);
                    cell.set_fg(fg);
                }
            }
        }
    }
}

#[inline]
pub(super) fn lerp_rgb(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    Rgb::new(
        (a.r as f32 * (1.0 - t) + b.r as f32 * t).round() as u8,
        (a.g as f32 * (1.0 - t) + b.g as f32 * t).round() as u8,
        (a.b as f32 * (1.0 - t) + b.b as f32 * t).round() as u8,
    )
}
