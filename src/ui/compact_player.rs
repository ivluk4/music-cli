use crate::app::App;
use crate::core::types::{RepeatMode, TransportState, format_time_ms};
use crate::ui::hitboxes::HitAction;
use crate::ui::icons::{ControlIcons, cells, fit_cells};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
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
    const BTN_GAP: u16 = 2;

    let show_badge = area.width >= 32;
    let show_volume = area.width >= 44;
    let show_modes = area.width >= 54;
    let show_expand = app.showing_ytm() && area.width >= 66;

    let icons = ControlIcons::for_set(app.icon_set());
    let [max_shuf_w, max_rep_w, _] = icons.aux_widths();
    let max_play_w = cells(icons.play).max(cells(icons.pause));
    let max_vol_w = cells("♪ 100%");

    let prev_label = icons.previous.to_string();
    let play_label = if app.snapshot.state == TransportState::Playing {
        icons.pause
    } else {
        icons.play
    }
    .to_string();
    let next_label = icons.next.to_string();
    let shuf_label = icons.shuffle(app.config.shuffle).to_string();
    let rep_label = icons.repeat(app.config.repeat).to_string();
    let vol_label = format!("♪ {}%", (app.config.volume * 100.0).round());
    let expand_label = "Player ↗".to_string();

    let muted = Style::new().fg(Color::Rgb(153, 165, 187));
    let active = Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD);

    let mut controls: Vec<(String, u16, Alignment, HitAction, Style)> = vec![
        (
            prev_label.clone(),
            cells(&prev_label),
            Alignment::Center,
            HitAction::Previous,
            muted,
        ),
        (
            play_label,
            max_play_w,
            Alignment::Center,
            HitAction::PlayPause,
            muted,
        ),
        (
            next_label.clone(),
            cells(&next_label),
            Alignment::Center,
            HitAction::Next,
            muted,
        ),
    ];
    if show_modes {
        let shuf_style = if app.config.shuffle { active } else { muted };
        let rep_style = match app.config.repeat {
            RepeatMode::Off => muted,
            RepeatMode::All => active,
            RepeatMode::One => Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        };
        controls.push((
            shuf_label,
            max_shuf_w,
            Alignment::Center,
            HitAction::Shuffle,
            shuf_style,
        ));
        controls.push((
            rep_label,
            max_rep_w,
            Alignment::Center,
            HitAction::Repeat,
            rep_style,
        ));
    }
    if show_volume {
        controls.push((
            vol_label,
            max_vol_w,
            Alignment::Left,
            HitAction::Volume,
            muted,
        ));
    }
    if show_expand {
        let w = cells(&expand_label);
        controls.push((
            expand_label,
            w,
            Alignment::Center,
            HitAction::YtmPlayerView,
            muted,
        ));
    }

    let mut constraints = Vec::with_capacity(2 + controls.len() * 2);
    if show_badge {
        constraints.push(Constraint::Length(cells("※ ")));
    }
    constraints.push(Constraint::Min(1));
    for (idx, (_, width, _, _, _)) in controls.iter().enumerate() {
        constraints.push(Constraint::Length(*width));
        if idx + 1 < controls.len() {
            constraints.push(Constraint::Length(BTN_GAP));
        }
    }
    let cols = Layout::horizontal(constraints).split(rows[1]);
    let mut col = 0usize;

    frame.render_widget(
        Paragraph::new("─".repeat(usize::from(rows[0].width)))
            .style(Style::new().fg(Color::Rgb(56, 64, 82))),
        rows[0],
    );
    if show_badge {
        frame.render_widget(
            Paragraph::new("※ ").style(Style::new().fg(Color::LightRed)),
            cols[col],
        );
        col += 1;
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

    for (text, _, alignment, action, style) in controls {
        let rect = cols[col];
        frame.render_widget(
            Paragraph::new(text).style(style).alignment(alignment),
            rect,
        );
        app.hitboxes.add(rect, action);
        col += 2;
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

    #[test]
    fn button_positions_stay_fixed_across_all_toggle_states() {
        let mut cfg = AppConfig::default();
        cfg.compact_mode = true;
        let (mut app, _, _) = App::for_test(cfg);
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();

        let actions = [
            HitAction::Previous,
            HitAction::PlayPause,
            HitAction::Next,
            HitAction::Shuffle,
            HitAction::Repeat,
            HitAction::Volume,
        ];
        let snapshot_rects =
            |app: &App| actions.clone().map(|a| app.hitboxes.target(&a).unwrap().rect);

        terminal
            .draw(|frame| crate::ui::draw(frame, &mut app))
            .unwrap();
        let baseline = snapshot_rects(&app);

        for shuffle in [false, true] {
            for repeat in [RepeatMode::Off, RepeatMode::All, RepeatMode::One] {
                for volume in [0.0_f32, 0.6, 1.0] {
                    app.config.shuffle = shuffle;
                    app.config.repeat = repeat;
                    app.config.volume = volume;
                    terminal
                        .draw(|frame| crate::ui::draw(frame, &mut app))
                        .unwrap();
                    assert_eq!(
                        snapshot_rects(&app),
                        baseline,
                        "shifted at shuffle={shuffle} repeat={repeat:?} volume={volume}"
                    );
                }
            }
        }
    }
}
