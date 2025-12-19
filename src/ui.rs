use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::app::{App, InputMode};

pub fn render(frame: &mut Frame, app: &App) {
    let [editor_area, footer] =
        Layout::vertical([Constraint::Min(3), Constraint::Length(1)]).areas(frame.area());

    render_help(frame, footer, app.editor.mode);
    render_editor(frame, editor_area, app);
}

fn render_help(frame: &mut Frame, area: Rect, mode: InputMode) {
    let line = match mode {
        InputMode::Normal => Line::from(vec![
            Span::raw(" Press "),
            Span::styled("q", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" to quit, "),
            Span::styled("e", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" to edit "),
        ]),
        InputMode::Editing => Line::from(vec![
            Span::raw(" Press "),
            Span::styled("Esc", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" / "),
            Span::styled("Enter", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" "),
        ]),
    };

    let bar = Paragraph::new(line).style(Style::default().bg(Color::White).fg(Color::Black));
    frame.render_widget(bar, area);
}

fn render_editor(frame: &mut Frame, area: Rect, app: &App) {
    let editor = &app.editor;

    let vstart = editor.vscroll;
    let vend = (vstart + editor.view_height).min(editor.lines.len());

    // Split horizontally: line number gutter | text area
    let areas = Layout::horizontal([Constraint::Length(6), Constraint::Min(1)]).split(area);
    let gutter_area = areas[0];
    let text_area = areas[1];

    // --- Line number gutter ---
    let mut numbers = Vec::new();
    for i in vstart..vend {
        let mut style = Style::default().fg(Color::DarkGray);

        // Highlight current line number
        if i == editor.row {
            style = style.bg(Color::Blue).fg(Color::White);
        }

        numbers.push(Line::from(Span::styled(format!("{:>4} ", i + 1), style)));
    }
    let gutter = Paragraph::new(numbers);
    frame.render_widget(gutter, gutter_area);

    // --- Text area ---
    let mut visible = Vec::new();
    for (line_idx, line) in editor.lines[vstart..vend].iter().enumerate() {
        let chars: Vec<char> = line.chars().collect();
        let hstart = editor.hscroll.min(chars.len());
        let hend = (hstart + editor.view_width).min(chars.len());

        let mut spans = Vec::new();

        for i in hstart..hend {
            let ch = chars[i];
            let mut style = Style::default();

            // Highlight selection for current line
            if let Some(sel) = &editor.selected {
                if line_idx + vstart == editor.row && sel.contains(&i) {
                    style = style.bg(Color::Blue).fg(Color::White);
                }
            }

            spans.push(Span::styled(ch.to_string(), style));
        }

        visible.push(Line::from(spans));
    }

    let para = Paragraph::new(visible).style(match editor.mode {
        InputMode::Normal => Style::default(),
        InputMode::Editing => Style::default().fg(Color::Yellow),
    });

    frame.render_widget(para, text_area);

    // --- Cursor position ---
    if editor.mode == InputMode::Editing {
        frame.set_cursor_position((
            text_area.x + editor.col.saturating_sub(editor.hscroll) as u16,
            text_area.y + editor.row.saturating_sub(editor.vscroll) as u16,
        ));
    }
}
