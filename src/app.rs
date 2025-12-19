use crate::editor::Editor;
use crate::ui;
use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyCode, KeyModifiers},
};
use std::io;

#[derive(Debug, Default)]
pub struct App {
    pub editor: Editor,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    #[default]
    Normal,
    Editing,
}

impl App {
    pub fn run(mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        loop {
            let size = terminal.size()?;
            self.editor.view_width = size.width as usize;
            self.editor.view_height = size.height as usize - 1; // leave 1 for footer

            terminal.draw(|f| ui::render(f, &self))?;

            let event = event::read()?;
            if let Event::Key(key) = event {
                match self.editor.mode {
                    InputMode::Normal => match key.code {
                        KeyCode::Char('e') => self.editor.start_editing(),
                        KeyCode::Char('q') => return Ok(()),
                        KeyCode::Char('c') if key.modifiers == KeyModifiers::ALT => {
                            self.editor.copy_selection();
                        }
                        KeyCode::Char('p') if key.modifiers == KeyModifiers::ALT => {
                            self.editor.paste_clipboard();
                        }
                        KeyCode::Char('z') if key.modifiers == KeyModifiers::ALT => {
                            self.editor.undo_char();
                        }
                        KeyCode::Char('l') if key.modifiers == KeyModifiers::ALT => {
                            self.editor.select_line();
                        }
                        KeyCode::Left => self.editor.move_left(),
                        KeyCode::Right => self.editor.move_right(),
                        KeyCode::Up => self.editor.move_up(),
                        KeyCode::Down => self.editor.move_down(),
                        _ => {}
                    },

                    InputMode::Editing => match key.code {
                        KeyCode::Char(c) => self.editor.insert_char(c),
                        KeyCode::Enter => self.editor.insert_newline(),
                        KeyCode::Backspace if key.modifiers == KeyModifiers::ALT => {
                            self.editor.delete_prev_word();
                        }
                        KeyCode::Backspace => self.editor.backspace(),
                        KeyCode::Esc => self.editor.stop_editing(),
                        KeyCode::Left => self.editor.move_left(),
                        KeyCode::Right => self.editor.move_right(),
                        KeyCode::Up => self.editor.move_up(),
                        KeyCode::Down => self.editor.move_down(),
                        _ => {}
                    },
                }
            }
        }
    }
}
