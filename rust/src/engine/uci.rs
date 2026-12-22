use std::{
    fs::File,
    io::{self, BufWriter, Write},
};

use color_eyre::eyre::bail;

use crate::board::Board;

const LOG_FILE_DIR: &str = "../log.txt";

pub fn uci_loop(should_log: bool) -> color_eyre::Result<()> {
    let lw =
        if should_log { &mut Some(BufWriter::new(File::create(LOG_FILE_DIR)?)) } else { &mut None };

    let mut board = Board::new();

    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        let lines: Vec<&str> = input.split_ascii_whitespace().collect();
        let Some((&cmd, tokens)) = lines.split_first() else {
            continue;
        };

        match cmd {
            "uci" => {
                send_uci("id name little penguin", lw)?;
                send_uci("id author zachary heskett", lw)?;
                send_uci("uciok", lw)?;
            }
            "isready" => {
                send_uci("isready", lw)?;
            }
            "ucinewgame" => {
                board.reset();
            }
            "position" => position_cmd(tokens, &mut board)?,
            "go" => go_cmd(tokens, &mut board, lw)?,
            "quit" => break Ok(()),
            _ => continue,
        };
    }
}

fn position_cmd(tokens: &[&str], board: &mut Board) -> color_eyre::Result<()> {
    if tokens.is_empty() {
        bail!("Bad Command: position {}", tokens.join(" "));
    }

    let moves_pos = match tokens[0] {
        "startpos" => {
            board.reset();
            1
        }
        "fen" => {
            if tokens.len() - 1 < 6 {
                bail!("Bad Command: position {}", tokens.join(" "));
            }
            board.set_fen(&tokens[1..=6].join(" "))?;
            7
        }
        _ => bail!("Bad Command: position {}", tokens.join(" ")),
    };

    if tokens.len() <= moves_pos + 1 {
        return Ok(());
    }

    for m in &tokens[(moves_pos + 1)..] {
        board.push_encoded(m)?;
    }

    Ok(())
}

fn go_cmd(
    tokens: &[&str],
    board: &mut Board,
    lw: &mut Option<BufWriter<File>>,
) -> color_eyre::Result<()> {
    if tokens.is_empty() {
        todo!();
    }

    if tokens[0] == "perft" {
        if tokens.len() != 2 {
            bail!("Bad Command: go {}", tokens.join(" "));
        }
        let depth: i32 = tokens[1].parse()?;
        send_uci(&board.perft_divide(depth), lw)?;
    }
    Ok(())
}

fn send_uci(text: &str, lw: &mut Option<BufWriter<File>>) -> color_eyre::Result<()> {
    let mut stdout = io::stdout().lock();
    if let Some(lw) = lw {
        writeln!(lw, "{text}")?;
        lw.flush()?;
    }
    writeln!(stdout, "{text}")?;
    stdout.flush()?;
    Ok(())
}
