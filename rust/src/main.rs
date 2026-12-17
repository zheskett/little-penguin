mod board;
mod pieces;
mod tui;
mod uci;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let is_tui = std::env::args().skip(1).any(|arg| arg == "--tui");
    let should_log = std::env::args().skip(1).any(|arg| arg == "--log");

    if is_tui { tui::run() } else { uci::uci_loop(should_log) }
}
