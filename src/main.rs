use std::env;
use std::io;

mod app;
mod editor;
mod syntax;
mod ui;

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();

    let args: Vec<String> = env::args().collect();

    let app = if args.len() > 1 {
        app::App::with_file(&args[1])?
    } else {
        app::App::default()
    };

    let result = app.run(&mut terminal);

    ratatui::restore();
    result
}
