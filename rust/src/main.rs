mod board;
mod engine;
mod movegen;
mod moves;
mod pieces;
mod tui;

mod consts;

fn main() -> color_eyre::Result<()> {
    #[cfg(debug_assertions)]
    unsafe {
        if std::env::var_os("RUST_BACKTRACE").is_none() {
            std::env::set_var("RUST_BACKTRACE", "full");
        }
    }

    color_eyre::install()?;

    let is_tui = std::env::args().skip(1).any(|arg| arg == "--tui");
    let should_log = std::env::args().skip(1).any(|arg| arg == "--log");

    if is_tui { tui::run() } else { engine::uci::UciHandler::start(should_log) }
}
