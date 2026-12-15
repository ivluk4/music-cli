use crate::app::App;
use crate::core::art::Rgb;
use crate::core::types::{RepeatMode, TransportState, format_time_ms};
use crate::ui::art_widget::WaveformWidget;
use crate::ui::hitboxes::HitAction;
use crate::ui::icons::{ControlIcons, cells, fit_cells};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

pub fn draw(frame: &mut Frame, app: &mut App, area: Rect) {
    let spacer = u16::from(area.height >= 24);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),            // Top breathing space
            Constraint::Min(8),               // Audio waveform visualizer
            Constraint::Length(spacer),       // Spacer
            Constraint::Length(1),            // Artist
            Constraint::Length(1),            // Title + quality badge
            Constraint::Length(spacer),       // Spacer
            Constraint::Length(1),            // Transport controls: -10  |◀  ▶/||  ▶|  +10
            Constraint::Length(spacer),       // Spacer
            Constraint::Length(1),            // Shuffle, repeat, volume
            Constraint::Length(spacer),       // Spacer
            Constraint::Length(1),            // Progress bar: 0:00 ━━●━━ 1:50
            Constraint::Length(1),            // Bottom breathing space
        ])
        .split(area);

    draw_visualizer(frame, app, chunks[1]);
    draw_track_info(frame, app, chunks[3], chunks[4]);
    draw_controls(frame, app, chunks[6], chunks[8]);
    draw_progress(frame, app, chunks[10]);
}

fn draw_visualizer(frame: &mut Frame, app: &App, area: Rect) {
    if area.width < 8 || area.height < 4 {
        return;
    }
    let analysis = app.analyzer.frame();
    let has_signal = app.snapshot.state == TransportState::Playing
        && (analysis.energy > 0.002
            || analysis
                .wave
                .iter()
                .any(|&(mn, mx)| mn.abs() > 0.004 || mx.abs() > 0.004));
    let pad = u16::from(area.width >= 16) * 2;
    let wave_area = Rect::new(
        area.x + pad,
        area.y,
        area.width.saturating_sub(pad * 2),
        area.height,
    );
    frame.render_widget(
        WaveformWidget {
            analysis,
            accent1: Rgb::new(0, 210, 225),
            accent2: Rgb::new(90, 140, 255),
            active: has_signal,
        },
        wave_area,
    );
}

fn draw_track_info(frame: &mut Frame, app: &App, artist_area: Rect, title_area: Rect) {
    let (artist, title, badge) = match app.current_track() {
        Some(t) => (t.artist.as_str(), t.title.as_str(), t.quality_badge()),
        None => ("Nothing playing", "Pick a track on the right", String::new()),
    };

    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            fit_cells(artist, artist_area.width),
            Style::default().fg(Color::Rgb(135, 145, 165)),
        )))
        .alignment(Alignment::Center),
        artist_area,
    );

    let show_badge = !badge.is_empty() && cells(&badge).saturating_add(6) <= title_area.width;
    let title_width = if show_badge {
        title_area.width - cells(&badge) - 2
    } else {
        title_area.width
    };
    let mut spans = vec![Span::styled(
        fit_cells(title, title_width),
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    )];
    if show_badge {
        spans.push(Span::raw("  "));
        spans.push(Span::styled(
            badge,
            Style::default().fg(Color::Rgb(110, 130, 155)),
        ));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)).alignment(Alignment::Center),
        title_area,
    );
}

fn draw_controls(frame: &mut Frame, app: &mut App, btn_area: Rect, aux_area: Rect) {
    let icons = ControlIcons::for_set(app.icon_set());
    let is_playing = app.snapshot.state == TransportState::Playing;
    let play_label = format!(
        "[ {} ]",
        if is_playing { icons.pause } else { icons.play }
    );

    // Clean borderless transport controls with a subtle bracketed Play/Pause focal point
    let w_seek = cells("-10") + 2;
    let w_prev = cells(icons.previous) + 2;
    let w_next = cells(icons.next) + 2;
    let w_play = cells(&play_label).max(6);
    let gap: u16 = 2;
    let total_w = 2 * w_seek + w_prev + w_play + w_next + 4 * gap;
    let left_pad = btn_area.width.saturating_sub(total_w) / 2;

    let btns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(left_pad),
            Constraint::Length(w_seek), // -10
            Constraint::Length(gap),
            Constraint::Length(w_prev), // |◀
            Constraint::Length(gap),
            Constraint::Length(w_play), // ▶ / ||
            Constraint::Length(gap),
            Constraint::Length(w_next), // ▶|
            Constraint::Length(gap),
            Constraint::Length(w_seek), // +10
            Constraint::Min(0),
        ])
        .split(btn_area);

    app.hitboxes.add(btns[1], HitAction::Back10);
    app.hitboxes.add(btns[3], HitAction::Previous);
    app.hitboxes.add(btns[5], HitAction::PlayPause);
    app.hitboxes.add(btns[7], HitAction::Next);
    app.hitboxes.add(btns[9], HitAction::Forward10);

    let normal = Style::default().fg(Color::Rgb(195, 205, 222));
    let primary = if is_playing {
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD)
    };

    frame.render_widget(
        Paragraph::new("-10")
            .style(normal)
            .alignment(Alignment::Center),
        btns[1],
    );
    frame.render_widget(
        Paragraph::new(icons.previous)
            .style(normal)
            .alignment(Alignment::Center),
        btns[3],
    );
    frame.render_widget(
        Paragraph::new(play_label)
            .style(primary)
            .alignment(Alignment::Center),
        btns[5],
    );
    frame.render_widget(
        Paragraph::new(icons.next)
            .style(normal)
            .alignment(Alignment::Center),
        btns[7],
    );
    frame.render_widget(
        Paragraph::new("+10")
            .style(normal)
            .alignment(Alignment::Center),
        btns[9],
    );

    draw_aux_controls(frame, app, aux_area, &icons);
}

const AUX_GAP: u16 = 3;

pub fn draw_aux_controls(frame: &mut Frame, app: &mut App, aux_area: Rect, icons: &ControlIcons) {
    if aux_area.height == 0 {
        return;
    }
    let vol_pct = (app.config.volume.clamp(0.0, 1.0) * 100.0).round() as u32;
    let vol_label = icons.volume(vol_pct);
    let verbose = aux_area.width >= 30;
    let shuf_label = if verbose {
        format!("{} Shuf", icons.shuffle(app.config.shuffle))
    } else {
        icons.shuffle(app.config.shuffle).to_string()
    };
    let rep_label = if verbose {
        match app.config.repeat {
            RepeatMode::Off => format!("{} Rep", icons.repeat(RepeatMode::Off)),
            RepeatMode::All => format!("{} All", icons.repeat(RepeatMode::All)),
            RepeatMode::One => format!("{} One", icons.repeat(RepeatMode::One)),
        }
    } else {
        icons.repeat(app.config.repeat).to_string()
    };

    let shuf_w = cells(&shuf_label);
    let rep_w = cells(&rep_label);
    let vol_w = cells(&vol_label);
    let aux_total = shuf_w + rep_w + vol_w + 2 * AUX_GAP;
    if aux_area.width < aux_total {
        return;
    }
    let aux_pad = aux_area.width.saturating_sub(aux_total) / 2;

    let aux = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(aux_pad),
            Constraint::Length(shuf_w),
            Constraint::Length(AUX_GAP),
            Constraint::Length(rep_w),
            Constraint::Length(AUX_GAP),
            Constraint::Length(vol_w),
            Constraint::Min(0),
        ])
        .split(aux_area);

    app.hitboxes.add(aux[1], HitAction::Shuffle);
    app.hitboxes.add(aux[3], HitAction::Repeat);
    app.hitboxes.add(aux[5], HitAction::Volume);

    let dim = Style::default().fg(Color::Rgb(115, 125, 145));
    let active = Style::default()
        .fg(Color::Cyan)
        .add_modifier(Modifier::BOLD);

    let shuf_style = if app.config.shuffle { active } else { dim };
    let rep_style = match app.config.repeat {
        RepeatMode::Off => dim,
        RepeatMode::All => active,
        RepeatMode::One => Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    };

    frame.render_widget(
        Paragraph::new(shuf_label)
            .style(shuf_style)
            .alignment(Alignment::Center),
        aux[1],
    );
    frame.render_widget(
        Paragraph::new(rep_label)
            .style(rep_style)
            .alignment(Alignment::Center),
        aux[3],
    );
    frame.render_widget(
        Paragraph::new(vol_label)
            .style(Style::default().fg(Color::Rgb(175, 185, 204)))
            .alignment(Alignment::Center),
        aux[5],
    );
}

fn draw_progress(frame: &mut Frame, app: &mut App, area: Rect) {
    let pos_ms = app.snapshot.position_ms;
    let dur_ms = app.snapshot.duration_ms.unwrap_or(0);
    let left_txt = format!("{} ", format_time_ms(pos_ms));
    let right_txt = format!(" {}", format_time_ms(dur_ms));

    let lw = cells(&left_txt);
    let rw = cells(&right_txt);
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(lw),
            Constraint::Min(4),
            Constraint::Length(rw),
        ])
        .split(area);

    app.hitboxes.add(chunks[1], HitAction::Progress);

    let time_style = Style::default().fg(Color::Rgb(175, 185, 204));
    frame.render_widget(Paragraph::new(left_txt).style(time_style), chunks[0]);
    frame.render_widget(Paragraph::new(right_txt).style(time_style), chunks[2]);

    let bar_w = chunks[1].width as usize;
    if bar_w == 0 {
        return;
    }
    let ratio = if dur_ms > 0 {
        (pos_ms as f64 / dur_ms as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let knob = ((bar_w.saturating_sub(1)) as f64 * ratio).round() as usize;
    let filled = "━".repeat(knob);
    let rest = "─".repeat(bar_w.saturating_sub(knob + 1));

    let line = Line::from(vec![
        Span::styled(filled, Style::default().fg(Color::Cyan)),
        Span::styled(
            "●",
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(rest, Style::default().fg(Color::Rgb(55, 62, 76))),
    ]);
    frame.render_widget(Paragraph::new(line), chunks[1]);
}
