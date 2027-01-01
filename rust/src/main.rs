use log::LevelFilter;
use log4rs::{
    Config,
    append::console::{ConsoleAppender, Target},
    config::{Appender, Logger, Root},
    encode::pattern::PatternEncoder,
};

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
    let should_debug = std::env::args().skip(1).any(|arg| arg == "--debug");

    if is_tui {
        tui::run()
    } else {
        engine::uci::UciHandler::start(
            log4rs::init_config(build_log4rs(should_debug)).unwrap(),
            should_log,
        )
    }
}

fn build_log4rs(should_debug: bool) -> Config {
    let level = if should_debug { LevelFilter::Debug } else { LevelFilter::Off };

    let appender = ConsoleAppender::builder()
        .target(Target::Stderr)
        .encoder(Box::new(PatternEncoder::new("[{h({l})}] - {m}{n}")))
        .build();

    Config::builder()
        .appender(Appender::builder().build("stderr", Box::new(appender)))
        .logger(Logger::builder().build("rust", level))
        .build(Root::builder().appender("stderr").build(LevelFilter::Off))
        .unwrap()
}
