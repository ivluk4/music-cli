pub mod appearance;
pub mod art_widget;
mod compact_player;
pub mod hitboxes;
pub mod icons;
pub mod input;
pub mod list_pane;
pub mod player_pane;
mod sc_view;
pub mod settings;
pub mod terminal_graphics;
pub mod text_input;
mod ytm_account;
mod ytm_view;

use crate::app::App;
use crate::core::types::SourceTab;
use hitboxes::HitAction;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph, Wrap};

pub fn draw(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    app.hitboxes.begin_frame(area, app.has_modal());
    let context = terminal_graphics::FrameContext {
        area,
        tab: app.active_tab,
        ytm: app.showing_ytm(),
        palette: app.requested_palette(),
    };
    let modal = app.has_modal();
    app.graphics.begin_frame(context, modal);
    let [header, body] = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
    draw_source_header(frame, app, inset_x(header));
    if app.active_tab != SourceTab::YouTube || !app.showing_ytm() {
        app.ytm.thumbnails.visible(&[], &[], false);
    }
    if app.showing_ytm() {
        let [content, player] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(3)]).areas(body);
        ytm_view::draw(frame, app, inset_x(content));
        compact_player::draw(frame, app, inset_x(player));
    } else if app.config.compact_mode || body.width < 72 || body.height < 16 {
        let player_height = if body.height >= 9 { 3 } else { 0 };
        let footer_height = u16::from(body.height >= 5);
        let sep_height = u16::from(body.height >= 6);
        let [list_outer, player_area, sep_area, footer_area] = Layout::vertical([
            Constraint::Min(0),
            Constraint::Length(player_height),
            Constraint::Length(sep_height),
            Constraint::Length(footer_height),
        ])
        .areas(body);

        list_pane::draw(frame, app, inset_x(list_outer));
        if player_height > 0 {
            compact_player::draw(frame, app, inset_x(player_area));
        }
        if sep_height > 0 {
            let sep_inner = inset_x(sep_area);
            let hline = "─".repeat(sep_inner.width as usize);
            frame.render_widget(
                Paragraph::new(hline).style(Style::default().fg(Color::Rgb(42, 46, 56))),
                sep_inner,
            );
        }
        if footer_height > 0 {
            draw_footer(frame, app, footer_area);
        }
    } else {
        let root_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(10),   // Main content
                Constraint::Length(1), // Thin divider
                Constraint::Length(1), // Status / key hints
            ])
            .split(body);

        let main_area = root_chunks[0];
        let sep_area = root_chunks[1];
        let footer_area = root_chunks[2];

        // Clean CLI split: left player (~42%), 3-col divider with subtle vertical line, right list (~58%)
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(2),      // Left margin
                Constraint::Percentage(40), // Player column
                Constraint::Length(3),      // Subtle vertical separator
                Constraint::Min(20),        // Library column
                Constraint::Length(2),      // Right margin
            ])
            .split(main_area);

        player_pane::draw(frame, app, cols[1]);

        let vlines: Vec<Line> = (0..cols[2].height)
            .map(|_| {
                Line::from(Span::styled(
                    " │ ",
                    Style::default().fg(Color::Rgb(42, 46, 56)),
                ))
            })
            .collect();
        frame.render_widget(Paragraph::new(vlines), cols[2]);

        list_pane::draw(frame, app, cols[3]);

        // Subtle horizontal separator above footer
        let hline = "─".repeat(sep_area.width as usize);
        frame.render_widget(
            Paragraph::new(hline).style(Style::default().fg(Color::Rgb(42, 46, 56))),
            sep_area,
        );

        draw_footer(frame, app, footer_area);
    }

    if app.ytm.account.dialog.is_some() {
        ytm_account::draw(frame, app, area);
    } else if app.sc.auth_dialog.is_some() {
        sc_view::draw_sc_auth_dialog(frame, app, area);
    } else if app.show_folder_picker {
        draw_folder_picker(frame, app, area);
    } else if app.show_settings {
        settings::draw_settings_overlay(frame, app, area);
    } else if app.show_help {
        draw_help_overlay(frame, area, app.active_tab);
    }
    if app.compatibility_mode() {
        appearance::apply_compatibility(frame.buffer_mut());
    }
}

fn inset_x(area: Rect) -> Rect {
    let margin = if area.width >= 44 {
        2
    } else if area.width >= 30 {
        1
    } else {
        0
    };
    Rect::new(
        area.x.saturating_add(margin),
        area.y,
        area.width.saturating_sub(margin * 2),
        area.height,
    )
}

fn draw_source_header(frame: &mut Frame, app: &mut App, area: Rect) {
    const TAB_GAP: u16 = 3;
    let dim = Style::new().fg(Color::Rgb(150, 161, 181));
    let tabs = [
        (SourceTab::Local, "1 Local"),
        (SourceTab::YouTube, "2 YouTube"),
        (SourceTab::SoundCloud, "3 SoundCloud"),
    ];
    let mut offset = 0_u16;
    for (tab, label) in tabs {
        let label_width = icons::cells(label);
        let rect = Rect::new(area.x.saturating_add(offset), area.y, label_width, 1)
            .intersection(area);
        let style = if app.active_tab == tab {
            Style::new()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
        } else {
            dim
        };
        frame.render_widget(Paragraph::new(label).style(style), rect);
        app.hitboxes.add(rect, HitAction::Tab(tab));
        offset = offset.saturating_add(label_width).saturating_add(TAB_GAP);
    }

    let count = match app.active_tab {
        SourceTab::Local if app.scanning => format!("Scan: {}…", app.scanned_count),
        SourceTab::Local => app.visible_ids.len().to_string(),
        SourceTab::YouTube
            if app.ytm.current.status == crate::core::ytm::model::YtmShelfStatus::Loading =>
        {
            "Loading…".into()
        }
        SourceTab::YouTube => app.ytm.current.grid_len().to_string(),
        SourceTab::SoundCloud if app.sc.is_busy() => "Loading…".into(),
        SourceTab::SoundCloud => app.sc.visible_len().to_string(),
    };
    let width = icons::cells(&count);
    let tabs_end = offset.saturating_sub(TAB_GAP);
    if area.width >= tabs_end.saturating_add(1).saturating_add(width) {
        let rect = Rect::new(area.right() - width, area.y, width, area.height);
        frame.render_widget(Paragraph::new(count).style(dim), rect);
    }
}

fn draw_footer(frame: &mut Frame, app: &App, area: Rect) {
    let status = app
        .audio_output_error
        .as_deref()
        .or(app.config_save_error.as_deref())
        .or_else(|| app.status_msg.as_ref().map(|(message, _)| message.as_str()));
    let text = if let Some(msg) = status {
        Line::from(vec![
            Span::styled(
                "  ! ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(msg, Style::default().fg(Color::Yellow)),
        ])
    } else {
        let out_info = app
            .snapshot
            .output_format
            .as_ref()
            .map(|o| {
                format!(
                    "{} · {:.1}kHz",
                    o.device_name,
                    o.sample_rate as f32 / 1000.0
                )
            })
            .unwrap_or_else(|| {
                match std::env::consts::OS {
                    "windows" => "WASAPI",
                    "linux" => "ALSA",
                    "macos" => "CoreAudio",
                    _ => "CPAL",
                }
                .to_string()
            });
        let key = Style::default().fg(Color::Rgb(190, 198, 212));
        let dim = Style::default().fg(Color::Rgb(100, 108, 122));
        let left = Line::from(vec![
            Span::styled("  Space", key),
            Span::styled(" Pause   ", dim),
            Span::styled("/", key),
            Span::styled(" Search   ", dim),
            Span::styled("o", key),
            Span::styled(" Settings   ", dim),
            Span::styled("?", key),
            Span::styled(" Help   ", dim),
            Span::styled("q", key),
            Span::styled(" Quit", dim),
        ]);
        frame.render_widget(Paragraph::new(left), area);

        let info_w = icons::cells(&out_info);
        if area.width >= 52_u16.saturating_add(info_w) {
            let right_rect = Rect::new(
                area.right().saturating_sub(info_w + 2),
                area.y,
                info_w,
                area.height,
            );
            frame.render_widget(Paragraph::new(out_info).style(dim), right_rect);
        }
        return;
    };
    frame.render_widget(Paragraph::new(text), area);
}

fn draw_help_overlay(frame: &mut Frame, area: Rect, tab: SourceTab) {
    let popup = centered_rect(64, 68, area);
    frame.render_widget(Clear, popup);
    let rule = "─".repeat(popup.width as usize);
    let dim = Style::default().fg(Color::Rgb(110, 118, 132));
    let key = Style::default()
        .fg(Color::White)
        .add_modifier(Modifier::BOLD);

    let lines = vec![
        Line::from(Span::styled(&rule, dim)),
        Line::from(Span::styled("  Term-player — Controls", key)),
        Line::from(Span::styled(&rule, dim)),
        Line::from(""),
        if tab == SourceTab::YouTube {
            Line::from("  F1–F4  Home / Navigator / Library / Likes")
        } else {
            Line::from("  1–3               Local / YouTube / SoundCloud")
        },
        Line::from("  Enter / 2×click   Play selected track"),
        Line::from("  Space             Pause / resume"),
        Line::from("  ← / →             Seek −10s / +10s (or click progress bar)"),
        Line::from("  n / p             Next / previous track"),
        Line::from("  - / +  ([ / ])    Volume −5% / +5%"),
        Line::from("  ↑ / ↓  (j / k)    Navigate list (and mouse wheel)"),
        Line::from("  / or .            Search (Esc — exit)"),
        Line::from("  s / Shift+S       Cycle sort field / direction"),
        Line::from("  z / r             Shuffle / repeat"),
        #[cfg(windows)]
        Line::from("  o                 Settings (DAC / WASAPI Shared & Exclusive)"),
        #[cfg(target_os = "linux")]
        Line::from("  o                 Settings (DAC / ALSA & PipeWire)"),
        #[cfg(target_os = "macos")]
        Line::from("  o                 Settings (DAC / CoreAudio)"),
        #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
        Line::from("  o                 Settings (Audio device selection)"),
        Line::from("  ? / , / Esc       Close help"),
        Line::from("  q                 Quit"),
        Line::from(""),
        Line::from(Span::styled(&rule, dim)),
    ];
    let p = Paragraph::new(lines).wrap(Wrap { trim: false });
    frame.render_widget(p, popup);
}

fn draw_folder_picker(frame: &mut Frame, app: &App, area: Rect) {
    let popup = centered_rect(72, 62, area);
    frame.render_widget(Clear, popup);
    let rule = "─".repeat(popup.width as usize);
    let dim = Style::default().fg(Color::Rgb(110, 118, 132));
    let key = Style::default()
        .fg(Color::White)
        .add_modifier(Modifier::BOLD);
    let (before, after) = app
        .folder_input
        .visible_parts(popup.width.saturating_sub(4));

    let mut lines = vec![
        Line::from(Span::styled(&rule, dim)),
        Line::from(Span::styled("  choose music folder", key)),
        Line::from(Span::styled(&rule, dim)),
        Line::from(""),
        Line::from(Span::styled(
            "  type or paste path (ctrl+v) and press enter — or pick below (↑/↓):",
            dim,
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "  > ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(before, Style::default().fg(Color::White)),
            Span::styled("▌", Style::default().fg(Color::Cyan)),
            Span::styled(after, Style::default().fg(Color::White)),
        ]),
        Line::from(""),
    ];

    if !app.folder_presets.is_empty() {
        lines.push(Line::from(Span::styled("  quick select:", dim)));
        for (i, (label, _)) in app.folder_presets.iter().enumerate() {
            let is_sel = i == app.folder_preset_idx;
            let prefix = if is_sel { "  ▸ " } else { "    " };
            let st = if is_sel {
                Style::default()
                    .bg(Color::Rgb(28, 34, 46))
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Rgb(175, 185, 200))
            };
            lines.push(Line::from(Span::styled(format!("{prefix}{label}"), st)));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  enter: open folder · ↑/↓: pick from list · esc: close (youtube/soundcloud still work)",
        dim,
    )));
    lines.push(Line::from(Span::styled(&rule, dim)));

    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), popup);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vert[1])[1]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn responsive_layout_renders_across_narrow_short_and_wide_terminals() {
        for (width, height) in [(24, 8), (40, 14), (60, 20), (80, 12), (80, 24), (120, 36)] {
            for tab in [SourceTab::Local, SourceTab::SoundCloud, SourceTab::YouTube] {
                let (mut app, _, _) = App::for_test(AppConfig::default());
                app.active_tab = tab;
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                terminal.draw(|frame| draw(frame, &mut app)).unwrap();
                let screen: String = terminal
                    .backend()
                    .buffer()
                    .content()
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect();
                if tab != SourceTab::YouTube && (width < 72 || height < 16) && height >= 10 {
                    assert!(
                        screen.contains("\u{23F5}"),
                        "{tab:?} at {width}x{height} should show compact player"
                    );
                    assert!(
                        !screen.contains("Player ↗"),
                        "{tab:?} at {width}x{height} should not show YouTube expand button"
                    );
                }
            }
        }

        let mut cfg = AppConfig::default();
        cfg.compact_mode = true;
        let (mut app, _, _) = App::for_test(cfg);
        let mut terminal = Terminal::new(TestBackend::new(120, 36)).unwrap();
        terminal.draw(|frame| draw(frame, &mut app)).unwrap();
        let screen: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect();
        assert!(screen.contains("\u{23F5}"));
        assert!(!screen.contains("Player ↗"));
    }
}
