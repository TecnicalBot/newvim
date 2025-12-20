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

    // Join source once (Tree-sitter works on full text)
    let source = editor.lines.join("\n");
    let highlights = if let Some(tree) = &editor.syntax_tree {
        crate::syntax::highlights(tree, &source)
    } else {
        Vec::new()
    };

    let vstart = editor.vscroll;
    let vend = (vstart + editor.view_height).min(editor.lines.len());

    // Split horizontally: line number gutter | text area
    let areas = Layout::horizontal([Constraint::Length(6), Constraint::Min(1)]).split(area);
    let gutter_area = areas[0];
    let text_area = areas[1];

    // ---------- Line number gutter ----------
    let mut numbers = Vec::new();
    for i in vstart..vend {
        let mut style = Style::default().fg(Color::DarkGray);

        if i == editor.row {
            style = style.bg(Color::Blue).fg(Color::White);
        }

        numbers.push(Line::from(Span::styled(format!("{:>4} ", i + 1), style)));
    }

    frame.render_widget(Paragraph::new(numbers), gutter_area);

    // ---------- Text area ----------
    let mut visible = Vec::new();

    for (line_idx, line) in editor.lines[vstart..vend].iter().enumerate() {
        let chars: Vec<char> = line.chars().collect();
        let hstart = editor.hscroll.min(chars.len());
        let hend = (hstart + editor.view_width).min(chars.len());

        // Compute byte offset where this line starts
        let line_start_byte: usize = editor.lines[..vstart + line_idx]
            .iter()
            .map(|l| l.len() + 1) // + '\n'
            .sum();

        let mut spans = Vec::new();
        let mut byte_offset_in_line = 0;

        for (i, ch) in chars.iter().enumerate() {
            let ch_len = ch.len_utf8();

            if i >= hstart && i < hend {
                let char_byte = line_start_byte + byte_offset_in_line;

                // Tree-sitter style
                let mut style = highlights
                    .iter()
                    .find(|h| char_byte >= h.start && char_byte < h.end)
                    .map(|h| h.style)
                    .unwrap_or_default();

                // Selection overrides syntax highlight
                if let Some(sel) = &editor.selected {
                    if line_idx + vstart == editor.row && sel.contains(&i) {
                        style = style.bg(Color::Blue).fg(Color::White);
                    }
                }

                spans.push(Span::styled(ch.to_string(), style));
            }

            byte_offset_in_line += ch_len;
        }

        visible.push(Line::from(spans));
    }

    let para = Paragraph::new(visible);

    frame.render_widget(para, text_area);

    // ---------- Cursor ----------
    if editor.mode == InputMode::Editing {
        frame.set_cursor_position((
            text_area.x + editor.col.saturating_sub(editor.hscroll) as u16,
            text_area.y + editor.row.saturating_sub(editor.vscroll) as u16,
        ));
    }
}
