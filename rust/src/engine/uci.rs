use std::{
    fs::File,
    io::{self, BufWriter, Write},
    time::Instant,
};

use color_eyre::{self, eyre::bail, eyre::eyre};

use crate::{board::Board, engine::core::EngineCore};

const LOG_FILE_DIR: &str = "../log.txt";

pub fn uci_loop(should_log: bool) -> color_eyre::Result<()> {
    let lw =
        if should_log { &mut Some(BufWriter::new(File::create(LOG_FILE_DIR)?)) } else { &mut None };

    let mut core = EngineCore::new().map_err(|x| eyre!(x))?;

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
                send_uci("readyok", lw)?;
            }
            "ucinewgame" => {
                core.board.reset();
            }
            "position" => position_cmd(tokens, &mut core.board)?,
            "go" => go_cmd(tokens, &mut core, lw)?,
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
    core: &mut EngineCore,
    lw: &mut Option<BufWriter<File>>,
) -> color_eyre::Result<()> {
    if !tokens.is_empty() && tokens[0] == "perft" {
        if tokens.len() != 2 {
            bail!("Bad Command: go {}", tokens.join(" "));
        }
        let depth: i32 = tokens[1].parse()?;
        send_uci(&core.board.perft_divide(depth), lw)?;
        return Ok(());
    }

    if !tokens.is_empty() && tokens[0] == "bench" {
        if tokens.len() != 2 {
            bail!("Bad Command: go {}", tokens.join(" "));
        }
        let depth: i32 = tokens[1].parse()?;

        let start = Instant::now();
        let result = core.board.perft(depth);
        let dur = start.elapsed();

        let out = &format!(
            "Nodes searched: {}\nNodes per second: {}",
            result,
            to_pretty(result as f64 / dur.as_secs_f64())
        );
        send_uci(out, lw)?;
        return Ok(());
    }

    let m = core.best_move().map_err(|x| eyre!(x))?.encode();
    send_uci(&format!("bestmove {m}"), lw)?;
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

fn to_pretty(n: f64) -> String {
    if n >= 1e9 {
        format!("{:.2}B", n / 1e9)
    } else if n >= 1e6 {
        format!("{:.2}M", n / 1e6)
    } else if n >= 1e3 {
        format!("{:.2}K", n / 1e3)
    } else {
        format!("{:.2}", n)
    }
}
