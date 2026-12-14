use crate::app::App;
use crate::core::types::{GlyphPalette, TransportState, format_time_ms};
use crate::ui::hitboxes::HitAction;
use crate::ui::icons::{cells, fit_cells};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

pub fn draw(frame: &mut Frame, app: &mut App, area: Rect) {
    if area.height == 0 || area.width == 0 {
        return;
    }
    let rows = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .split(area);
    let show_badge = area.width >= 32;
    let show_volume = area.width >= 44;
    let show_expand = app.showing_ytm() && area.width >= 56;

    let mut constraints = Vec::with_capacity(8);
    if show_badge {
        constraints.push(Constraint::Length(3));
        constraints.push(Constraint::Length(1));
    }
    constraints.push(Constraint::Min(1));
    constraints.push(Constraint::Length(5));
    constraints.push(Constraint::Length(5));
    constraints.push(Constraint::Length(5));
    if show_volume {
        constraints.push(Constraint::Length(10));
    }
    if show_expand {
        constraints.push(Constraint::Length(11));
    }
    let cols = Layout::horizontal(constraints).split(rows[1]);
    let mut col = 0usize;

    let muted = Style::new().fg(Color::Rgb(153, 165, 187));
    frame.render_widget(
        Paragraph::new("─".repeat(usize::from(rows[0].width)))
            .style(Style::new().fg(Color::Rgb(56, 64, 82))),
        rows[0],
    );
    if show_badge {
        frame.render_widget(
            Paragraph::new(" ♪ ")
                .style(Style::new().fg(Color::LightRed).bg(Color::Rgb(65, 34, 50))),
            cols[col],
        );
        col += 2;
    }
    let label = app.current_track().map_or_else(
        || "No active track".to_owned(),
        |track| format!("{} · {}", track.title, track.artist),
    );
    frame.render_widget(
        Paragraph::new(fit_cells(&label, cols[col].width))
            .style(Style::new().add_modifier(Modifier::BOLD)),
        cols[col],
    );
    col += 1;

    let play = if app.snapshot.state == TransportState::Playing {
        " Ⅱ "
    } else {
        " ▶ "
    };
    let mut buttons = vec![
        (cols[col], " |‹ ".to_string(), HitAction::Previous),
        (cols[col + 1], play.to_string(), HitAction::PlayPause),
        (cols[col + 2], " ›| ".to_string(), HitAction::Next),
    ];
    col += 3;
    if show_volume {
        buttons.push((
            cols[col],
            format!(" ♪ {:>3}%", (app.config.volume * 100.0).round()),
            HitAction::Volume,
        ));
        col += 1;
    }
    if show_expand {
        buttons.push((
            cols[col],
            " Player ↗ ".to_string(),
            HitAction::YtmPlayerView,
        ));
    }
    for (rect, label, action) in buttons {
        frame.render_widget(Paragraph::new(label).style(muted), rect);
        app.hitboxes.add(rect, action);
    }

    let duration = app.snapshot.duration_ms.filter(|&ms| ms > 0);
    let time = if let Some(duration) = duration {
        format!(
            "{} / {}",
            format_time_ms(app.snapshot.position_ms),
            format_time_ms(duration)
        )
    } else if app.snapshot.track_id.is_some() {
        format_time_ms(app.snapshot.position_ms)
    } else {
        "–:––".into()
    };
    let time_width = cells(&time).saturating_add(2);
    let [time_area, progress] =
        Layout::horizontal([Constraint::Length(time_width), Constraint::Min(0)]).areas(rows[2]);
    frame.render_widget(Paragraph::new(time).style(muted), time_area);
    let width = usize::from(progress.width);
    let filled = duration.map_or(0, |duration| {
        ((app.snapshot.position_ms.min(duration) as u128 * width as u128) / duration as u128)
            as usize
    });
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("━".repeat(filled), Style::new().fg(Color::LightRed)),
            Span::styled("─".repeat(width - filled), muted),
        ])),
        progress,
    );
    if app.snapshot.seekable && duration.is_some() {
        app.hitboxes.add(progress, HitAction::Progress);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;
    use crate::core::types::{AudioCommand, SourceTab};
    use crossterm::event::{Event, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn controls_are_pinned_to_bottom_and_only_seekable_known_vod_has_a_progress_target() {
        for (width, height) in [(80, 24), (120, 36)] {
            let (mut app, audio, _) = App::for_test(AppConfig::default());
            app.switch_tab(SourceTab::YouTube);
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            for (seekable, duration) in [
                (false, None),
                (false, Some(90_000)),
                (true, None),
                (true, Some(90_000)),
            ] {
                app.snapshot.seekable = seekable;
                app.snapshot.duration_ms = duration;
                terminal
                    .draw(|frame| crate::ui::draw(frame, &mut app))
                    .unwrap();
                for action in [
                    HitAction::Previous,
                    HitAction::PlayPause,
                    HitAction::Next,
                    HitAction::Volume,
                    HitAction::YtmPlayerView,
                ] {
                    assert_eq!(app.hitboxes.target(&action).unwrap().rect.y, height - 2);
                }
                assert_eq!(
                    app.hitboxes.target(&HitAction::Progress).is_some(),
                    seekable && duration.is_some()
                );
            }
            let rect = app.hitboxes.target(&HitAction::Progress).unwrap().rect;
            assert_eq!(rect.y, height - 1);
            crate::ui::input::handle_event(
                &mut app,
                Event::Mouse(MouseEvent {
                    kind: MouseEventKind::Down(MouseButton::Left),
                    column: rect.right() - 1,
                    row: rect.y,
                    modifiers: KeyModifiers::NONE,
                }),
            );
            assert!(
                matches!(audio.try_recv().unwrap(), AudioCommand::Seek { target_ms, .. } if target_ms > 85_000 && target_ms <= 90_000)
            );
            let rect = app.hitboxes.target(&HitAction::Volume).unwrap().rect;
            crate::ui::input::handle_event(
                &mut app,
                Event::Mouse(MouseEvent {
                    kind: MouseEventKind::Down(MouseButton::Left),
                    column: rect.right() - 1,
                    row: rect.y,
                    modifiers: KeyModifiers::NONE,
                }),
            );
            assert!(matches!(
                audio.try_recv().unwrap(),
                AudioCommand::SetVolume(1.0)
            ));
        }
    }
}
