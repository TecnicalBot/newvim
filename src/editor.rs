use crate::app::InputMode;
use arboard::Clipboard;
use std::fmt;
use std::fs;
use std::fs::File;
use std::io;
use std::io::Write;
use std::ops::Range;
use std::path::Path;
use tree_sitter::Parser;

pub struct Editor {
    pub mode: InputMode,
    pub lines: Vec<String>,
    pub undo_store: Vec<char>,
    pub row: usize,
    pub col: usize,
    pub selected: Option<Range<usize>>,
    pub clipboard: Option<Clipboard>,
    pub hscroll: usize,
    pub vscroll: usize,
    pub view_width: usize,
    pub parser: tree_sitter::Parser,
    pub syntax_tree: Option<tree_sitter::Tree>,
    pub file_path: Option<String>,
    pub view_height: usize,
}

impl fmt::Debug for Editor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Editor")
            .field("mode", &self.mode)
            .field("lines", &self.lines)
            .field("undo_store", &self.undo_store)
            .field("row", &self.row)
            .field("col", &self.col)
            .field("selected", &self.selected)
            // clipboard omitted as it does not implement debug trait
            .field("hscroll", &self.hscroll)
            .field("vscroll", &self.vscroll)
            .field("view_width", &self.view_width)
            .field("view_height", &self.view_height)
            .finish()
    }
}

impl Default for Editor {
    fn default() -> Self {
        let mut parser = Parser::new();
        parser.set_language(&tree_sitter_rust::language()).unwrap();
        Self {
            mode: InputMode::Normal,
            lines: vec![String::new()],
            undo_store: Vec::new(),
            row: 0,
            col: 0,
            selected: None,
            hscroll: 0,
            clipboard: Clipboard::new().ok(),
            vscroll: 0,
            view_width: 0,
            file_path: None,
            view_height: 0,
            parser,
            syntax_tree: None,
        }
    }
}

impl Editor {
    pub fn start_editing(&mut self) {
        self.mode = InputMode::Editing;
    }

    pub fn stop_editing(&mut self) {
        self.mode = InputMode::Normal;
    }

    pub fn undo_char(&mut self) {
        if let Some(ch) = self.undo_store.pop() {
            self.insert_char(ch);
        }
    }

    pub fn insert_char(&mut self, c: char) {
        self.lines[self.row].insert(self.col, c);
        self.col += 1;
        self.adjust_scroll();
        self.parse_syntax();
    }

    pub fn insert_newline(&mut self) {
        let current = self.lines[self.row].split_off(self.col);
        self.lines.insert(self.row + 1, current);
        self.row += 1;
        self.col = 0;
        self.adjust_scroll();
        self.parse_syntax();
    }

    pub fn copy_selection(&mut self) {
        let range = match &self.selected {
            Some(r) => r.clone(),
            None => return,
        };

        let mut start = range.start;
        let mut end = range.end;
        let mut result = String::new();

        for line in &self.lines {
            let line_len = line.chars().count();

            if start >= line_len {
                start -= line_len;
                end = end.saturating_sub(line_len);
                continue;
            }

            let take_start = start;
            let take_end = end.min(line_len);

            let part: String = line
                .chars()
                .skip(take_start)
                .take(take_end - take_start)
                .collect();

            result.push_str(&part);

            if end <= line_len {
                break;
            }

            start = 0;
            end -= line_len;
        }

        if let Some(clipboard) = &mut self.clipboard {
            let _ = clipboard.set_text(result);
        }
    }

    pub fn paste_clipboard(&mut self) {
        let clipboard = match &mut self.clipboard {
            Some(c) => c,
            None => return,
        };

        let text = match clipboard.get_text() {
            Ok(t) => t,
            Err(_) => return,
        };

        if text.is_empty() {
            return;
        }

        for ch in text.chars() {
            match ch {
                '\n' => self.insert_newline(),
                _ => self.insert_char(ch),
            }
        }
    }

    pub fn select_line(&mut self) {
        self.selected = Some(self.row..self.view_width);
    }

    pub fn backspace(&mut self) {
        if self.col > 0 {
            self.col -= 1;
            let char_to_push = self.lines[self.row].remove(self.col);
            self.undo_store.push(char_to_push);
        } else if self.row > 0 {
            let removed = self.lines.remove(self.row);
            self.row -= 1;
            self.col = self.lines[self.row].len();
            self.lines[self.row].push_str(&removed);
        }
        self.adjust_scroll();
        self.parse_syntax();
    }

    pub fn delete_prev_word(&mut self) {
        if self.col == 0 && self.row == 0 {
            return;
        }

        if self.col == 0 {
            self.row -= 1;
            self.col = self.lines[self.row].len();
        }

        let line = &mut self.lines[self.row];
        let mut idx = self.col;
        while idx > 0 && line.as_bytes()[idx - 1].is_ascii_whitespace() {
            idx -= 1;
        }
        while idx > 0 && !line.as_bytes()[idx - 1].is_ascii_whitespace() {
            idx -= 1;
        }

        line.replace_range(idx..self.col, "");
        self.col = idx;
        self.adjust_scroll();
        self.parse_syntax();
    }

    pub fn move_left(&mut self) {
        if self.col > 0 {
            self.col -= 1;
        } else if self.row > 0 {
            self.row -= 1;
            self.col = self.lines[self.row].len();
        }
        self.adjust_scroll();
    }

    pub fn move_right(&mut self) {
        if self.col < self.lines[self.row].len() {
            self.col += 1;
        } else if self.row + 1 < self.lines.len() {
            self.row += 1;
            self.col = 0;
        }
        self.adjust_scroll();
    }

    pub fn move_up(&mut self) {
        if self.row > 0 {
            self.row -= 1;
            self.col = self.col.min(self.lines[self.row].len());
        }
        self.adjust_scroll();
    }

    pub fn move_down(&mut self) {
        if self.row + 1 < self.lines.len() {
            self.row += 1;
            self.col = self.col.min(self.lines[self.row].len());
        }
        self.adjust_scroll();
    }

    pub fn adjust_scroll(&mut self) {
        let w = self.view_width.max(1);
        let h = self.view_height.max(1);

        if self.col < self.hscroll {
            self.hscroll = self.col;
        } else if self.col >= self.hscroll + w {
            self.hscroll = self.col - w + 1;
        }

        if self.row < self.vscroll {
            self.vscroll = self.row;
        } else if self.row >= self.vscroll + h {
            self.vscroll = self.row - h + 1;
        }
    }

    pub fn load_file<P: AsRef<Path>>(&mut self, path: P) -> io::Result<()> {
        let contents = fs::read_to_string(&path)?;

        self.lines = contents
            .split('\n')
            .map(|l| l.trim_end_matches('\r').to_string())
            .collect();

        if self.lines.is_empty() {
            self.lines.push(String::new());
        }

        self.row = 0;
        self.col = 0;
        self.hscroll = 0;
        self.vscroll = 0;
        self.selected = None;
        self.undo_store.clear();
        self.file_path = Some(path.as_ref().to_string_lossy().to_string());

        Ok(())
    }

    pub fn save_file<P: AsRef<Path>>(&self, path: P) -> io::Result<()> {
        let mut file = File::create(path)?;
        for line in &self.lines {
            writeln!(file, "{}", line)?;
        }
        Ok(())
    }
    pub fn save(&self) -> io::Result<()> {
        if let Some(path) = &self.file_path {
            self.save_file(path)
        } else {
            Err(io::Error::new(
                io::ErrorKind::Other,
                "No file path specified",
            ))
        }
    }

    pub fn parse_syntax(&mut self) {
        let source = self.lines.join("\n");
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_rust::language()).unwrap();
        self.syntax_tree = parser.parse(&source, None);
    }
}
