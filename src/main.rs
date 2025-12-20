use std::env;
use std::io;

mod app;
mod editor;
mod syntax;
mod ui;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return Ok(());
    }

    let mut terminal = ratatui::init();

    let app = if args.len() > 1 {
        app::App::with_file(&args[1])?
    } else {
        app::App::default()
    };

    let result = app.run(&mut terminal);

    ratatui::restore();
    result
}

fn print_help() {
    println!(
        r#"My Editor

USAGE:
    my_editor [FILE]

KEYBINDINGS:

Normal mode:
    e              Enter editing mode
    q              Quit
    Alt + c         Copy selection
    Alt + p         Paste clipboard
    Alt + s         Save file
    Alt + z         Undo
    Alt + l         Select line
    Arrow keys      Move cursor

Editing mode:
    Type chars      Insert text
    Enter           New line
    Backspace       Delete char
    Alt + Backspace Delete previous word
    Esc             Return to normal mode
"#
    );
}
