use std::{
    fs::File,
    io::{self, BufWriter, Write},
};

use crate::board::Board;

const LOG_FILE_DIR: &str = "../log.txt";

pub fn uci_loop(should_log: bool) -> color_eyre::Result<()> {
    let lw =
        &mut if should_log { Some(BufWriter::new(File::create(LOG_FILE_DIR)?)) } else { None };

    let mut board = Board::new();

    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let tokens: Vec<&str> = input.split_ascii_whitespace().collect();

        if tokens[0] == "quit" {
            break Ok(());
        } else if tokens[0] == "uci" {
            send_uci("id name little penguin", lw)?;
            send_uci("id author zachary heskett", lw)?;
            send_uci("uciok", lw)?;
        } else if tokens[0] == "isready" {
            send_uci("isready", lw)?;
        }
    }
}

fn send_uci(text: &str, lw: &mut Option<impl Write>) -> color_eyre::Result<()> {
    if let Some(lw) = lw {
        writeln!(lw, "{text}")?;
        lw.flush()?;
    }
    writeln!(io::stdout(), "{text}")?;
    Ok(())
}
