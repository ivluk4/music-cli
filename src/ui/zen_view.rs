use crate::app::App;
use crate::core::types::{
    CoverMode, GlyphPalette, PlayerView, TransportState, VisualizerMode, format_time_ms,
};
use crate::ui::cover_pane;
use crate::ui::hitboxes::HitAction;
use crate::ui::icons::{ControlIcons, cells, fit_cells};
use crate::ui::player_pane::{aux_controls_width, draw_aux_controls};
use crate::ui::terminal_graphics::{PlacementRequest, RasterSource, Surface};
use image::{Rgba, RgbaImage};
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use std::sync::{Arc, OnceLock};

const HAND_LEFT: &[u8] = include_bytes!("../../assets/hand_left.png");
const HAND_RIGHT: &[u8] = include_bytes!("../../assets/hand_right.png");
static LEFT_IMAGE: OnceLock<Arc<RgbaImage>> = OnceLock::new();
static RIGHT_IMAGE: OnceLock<Arc<RgbaImage>> = OnceLock::new();

pub fn draw(frame: &mut Frame, app: &mut App, area: Rect) {
    let buttons = cover_pane::mode_buttons(app, format!("Tab:{}", app.view_mode.label()));
    let modes_height = cover_pane::mode_bar_height(&buttons, area.width);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(modes_height), // Zen mode bar
            Constraint::Min(8),               // Main Zen body
            Constraint::Length(1),            // Spacer
            Constraint::Length(1),            // Compact now-playing + clickable progress bar
        ])
        .split(area);

    cover_pane::draw_mode_bar(frame, app, chunks[0], &buttons);

    match app.view_mode {
        PlayerView::CoverOnly => draw_centered_cover(frame, app, chunks[1]),
        PlayerView::Split => return,
    }

    draw_zen_transport(frame, app, chunks[3]);
}

fn draw_centered_cover(frame: &mut Frame, app: &mut App, area: Rect) {
    let mut layout = cover_pane::layout_for(app, area);
    if !app.zen_hands || !app.view_mode.is_centered_zen() || layout.cover.is_empty() {
        cover_pane::draw_layout(frame, app, layout);
        return;
    }

    let native = app.graphics.enabled();
    let (cell_w, cell_h) = if native {
        app.graphics.caps().cell_size().unwrap_or((1, 2))
    } else {
        (1, 2)
    };
    let aspect = f32::from(cell_w) / f32::from(cell_h);
    let padding = layout.side_padding() + 2;
    let mut cover = layout.cover;
    if layout.perimeter.is_none() {
        // The cover is already square inside a full-width canvas. Keep only the
        // center of that canvas so the native raster can't cover the hands.
        // Leave extra space in the canvas for the text-mode Disc's orbit rays.
        let width = ((f32::from(cover.height) / aspect).ceil() as u16)
            .saturating_add(
                if !native
                    && app.config.cover_mode == CoverMode::Disc
                    && app.config.visualizer_mode == VisualizerMode::Perimeter
                {
                    (f32::from(cover.height) * 0.06 / aspect).ceil() as u16
                } else {
                    0
                },
            )
            .min(cover.width);
        cover.x += (cover.width - width) / 2;
        cover.width = width;
    }
    let left = cover
        .left()
        .saturating_sub(area.left())
        .saturating_sub(padding);
    let right = area
        .right()
        .saturating_sub(cover.right())
        .saturating_sub(padding);
    if left.min(right) < 8 {
        cover_pane::draw_layout(frame, app, layout);
        return;
    }
    layout.cover = cover;
    cover_pane::draw_layout(frame, app, layout);
    if app.has_modal() {
        return;
    }

    for (surface, slot, bytes, available, texture_key) in [
        (Surface::HandLeft, &LEFT_IMAGE, HAND_LEFT, left, 1),
        (Surface::HandRight, &RIGHT_IMAGE, HAND_RIGHT, right, 2),
    ] {
        let image = slot.get_or_init(|| {
            Arc::new(
                image::load_from_memory(bytes)
                    .expect("embedded Zen hand PNG")
                    .into_rgba8(),
            )
        });
        let rows_per_column = aspect * image.height() as f32 / image.width() as f32;
        let width = available.min((f32::from(cover.height) / rows_per_column).floor() as u16);
        if width < 8 {
            continue;
        }
        let height = (f32::from(width) * rows_per_column).round().max(1.0) as u16;
        let x = if surface == Surface::HandLeft {
            area.x
        } else {
            area.right() - width
        };
        let rect = Rect::new(x, cover.y + (cover.height - height) / 2, width, height);
        let ready = native
            && app.graphics.request(PlacementRequest {
                surface,
                rect,
                mode: CoverMode::StaticGlow,
                angle: 0.0,
                texture_key,
                source: RasterSource::Thumbnail(Arc::clone(image)),
            });
        if !ready {
            draw_hand(
                frame.buffer_mut(),
                rect,
                image,
                app.requested_palette() == GlyphPalette::Ascii,
            );
        }
    }
}

fn draw_hand(buffer: &mut Buffer, rect: Rect, image: &RgbaImage, ascii: bool) {
    let rows = u32::from(rect.height) * 2;
    let columns = u32::from(rect.width);
    let sample = |x: u16, row: u32| {
        *image.get_pixel(
            (2 * u32::from(x) + 1) * image.width() / (2 * columns),
            (2 * row + 1) * image.height() / (2 * rows),
        )
    };
    let color = |Rgba([r, g, b, _])| Color::Rgb(r, g, b);
    for y in 0..rect.height {
        for x in 0..rect.width {
            let top = sample(x, u32::from(y) * 2);
            let bottom = sample(x, u32::from(y) * 2 + 1);
            let top_visible = top[3] >= 32;
            let bottom_visible = bottom[3] >= 32;
            if !top_visible && !bottom_visible {
                continue;
            }
            let cell = &mut buffer[(rect.x + x, rect.y + y)];
            if ascii {
                let pixel = if top[3] >= bottom[3] { top } else { bottom };
                let [r, g, b, _] = pixel.0.map(u32::from);
                let shades = b".:-=+*#%@";
                let shade = (r * 54 + g * 183 + b * 19) as usize * (shades.len() - 1) / (255 * 256);
                cell.set_char(char::from(shades[shade]))
                    .set_fg(color(pixel));
            } else if top_visible {
                cell.set_char('▀').set_fg(color(top));
                if bottom_visible {
                    cell.set_bg(color(bottom));
                }
            } else {
                cell.set_char('▄').set_fg(color(bottom));
            }
        }
    }
}

#[cfg(test)]
mod hands_tests {
    use super::*;
    use crate::config::AppConfig;
    use crate::ui::input::handle_event;
    use crossterm::event::{
        Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
    };
    use ratatui::{Terminal, backend::TestBackend};

    fn press(app: &mut App, ch: char) {
        handle_event(
            app,
            Event::Key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE)),
        );
    }

    fn draw(terminal: &mut Terminal<TestBackend>, app: &mut App) -> Buffer {
        terminal.draw(|frame| crate::ui::draw(frame, app)).unwrap();
        terminal.backend().buffer().clone()
    }

    #[test]
    fn hands_button_and_both_keyboard_layouts_work_only_in_centered_zen() {
        let (mut app, _, _) = App::for_test(AppConfig::default());
        let mut terminal = Terminal::new(TestBackend::new(120, 32)).unwrap();
        app.config.cover_mode = CoverMode::StaticGlow;
        app.config.visualizer_mode = VisualizerMode::Off;
        for palette in [
            GlyphPalette::Ascii,
            GlyphPalette::HalfBlock,
            GlyphPalette::Pixel,
        ] {
            app.config.glyph_palette = palette;
            for view in [PlayerView::CoverOnly] {
                app.view_mode = view;
                let off = draw(&mut terminal, &mut app);
                let button = app
                    .hitboxes
                    .target(&HitAction::ToggleZenHands)
                    .unwrap()
                    .rect;
                let label: String = (button.left()..button.right())
                    .map(|x| off[(x, button.y)].symbol())
                    .collect();
                assert_eq!(label, "h:hands");
                handle_event(
                    &mut app,
                    Event::Mouse(MouseEvent {
                        kind: MouseEventKind::Down(MouseButton::Left),
                        column: button.x,
                        row: button.y,
                        modifiers: KeyModifiers::NONE,
                    }),
                );
                assert!(app.zen_hands && app.config.zen_hands);
                let on = draw(&mut terminal, &mut app);
                assert_ne!(on[(button.x, button.y)].fg, off[(button.x, button.y)].fg);
                let side_drawn = |buffer: &Buffer, columns: std::ops::Range<u16>| {
                    columns
                        .into_iter()
                        .any(|x| (4..22).any(|y| buffer[(x, y)].symbol() != " "))
                };
                for columns in [0..20, 100..120] {
                    assert!(!side_drawn(&off, columns.clone()));
                    assert!(side_drawn(&on, columns));
                }

                app.show_help = true;
                press(&mut app, 'h');
                let modal = draw(&mut terminal, &mut app);
                assert!(app.zen_hands);
                assert!(app.hitboxes.target(&HitAction::ToggleZenHands).is_none());
                assert!(!side_drawn(&modal, 0..20));
                assert!(!side_drawn(&modal, 100..120));
                app.show_help = false;
                for key in ['h', 'H'] {
                    let old = app.zen_hands;
                    press(&mut app, key);
                    assert_eq!(app.zen_hands, !old, "{view:?} {key}");
                }
                press(&mut app, 'h');
                assert!(!app.zen_hands && !app.config.zen_hands);
                assert_eq!(draw(&mut terminal, &mut app), off);
            }
        }

        app.view_mode = PlayerView::CoverOnly;
        press(&mut app, 'h');
        for view in [PlayerView::Split] {
            app.view_mode = view;
            let on = draw(&mut terminal, &mut app);
            assert!(app.hitboxes.target(&HitAction::ToggleZenHands).is_none());
            for key in ['h', 'H'] {
                press(&mut app, key);
                assert!(app.zen_hands);
            }
            app.zen_hands = false;
            assert_eq!(draw(&mut terminal, &mut app), on);
            app.zen_hands = true;
        }
    }

    #[test]
    fn narrow_zen_with_hands_enabled_keeps_the_cover_layout() {
        let (mut app, _, _) = App::for_test(AppConfig::default());
        app.view_mode = PlayerView::CoverOnly;
        app.config.visualizer_mode = VisualizerMode::Off;
        let mut terminal = Terminal::new(TestBackend::new(46, 28)).unwrap();
        let unadorned = draw(&mut terminal, &mut app);
        app.toggle_zen_hands();
        let with_hands = draw(&mut terminal, &mut app);
        for y in 4..23 {
            for x in 0..46 {
                assert_eq!(with_hands[(x, y)], unadorned[(x, y)]);
            }
        }
    }
}

fn draw_zen_transport(frame: &mut Frame, app: &mut App, area: Rect) {
    let icons = ControlIcons::for_set(app.icon_set());
    let icon = if app.snapshot.state == TransportState::Playing {
        icons.play
    } else {
        "||"
    };
    let track_label = match app.current_track() {
        Some(t) => format!("  {icon} {} — {}  ", t.artist, t.title),
        None => format!("  {icon} nothing playing  "),
    };
    let pos_ms = app.snapshot.position_ms;
    let dur_ms = app.snapshot.duration_ms.unwrap_or(0);
    let time_str = format!(" {} / {}  ", format_time_ms(pos_ms), format_time_ms(dur_ms));

    let aux_w = aux_controls_width(&icons) + 2;
    let aux_w = if area.width >= aux_w + 22 { aux_w } else { 0 };
    let remaining_w = area.width - aux_w;
    let left_w = cells(&track_label).min(remaining_w / 2);
    let right_w = cells(&time_str).min(remaining_w / 3);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(left_w),
            Constraint::Min(6),
            Constraint::Length(right_w),
            Constraint::Length(aux_w),
        ])
        .split(area);

    app.hitboxes.add(cols[1], HitAction::Progress);

    frame.render_widget(
        Paragraph::new(fit_cells(&track_label, cols[0].width)).style(
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
        cols[0],
    );

    let bar_w = cols[1].width as usize;
    if bar_w > 0 {
        let ratio = if dur_ms > 0 {
            (pos_ms as f64 / dur_ms as f64).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let knob = ((bar_w.saturating_sub(1)) as f64 * ratio).round() as usize;
        let line = Line::from(vec![
            Span::styled("━".repeat(knob), Style::default().fg(Color::White)),
            Span::styled(
                "●",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "─".repeat(bar_w.saturating_sub(knob + 1)),
                Style::default().fg(Color::Rgb(55, 62, 76)),
            ),
        ]);
        frame.render_widget(Paragraph::new(line), cols[1]);
    }

    frame.render_widget(
        Paragraph::new(fit_cells(&time_str, cols[2].width))
            .style(Style::default().fg(Color::Rgb(135, 145, 165))),
        cols[2],
    );
    draw_aux_controls(frame, app, cols[3], &icons);
}
