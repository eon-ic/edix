mod app;
mod buffers;
mod command;
mod error;
mod utils;
use std::process;

fn main() {
    let mut app = app::App::new().unwrap();
    if let Err(err) = app.run() {
        eprintln!("Error: {err}");
        process::exit(1);
    }
}
