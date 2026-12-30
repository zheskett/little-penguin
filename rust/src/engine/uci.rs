use std::{
    fs::File,
    io::{self, BufWriter, Write},
    sync::{Arc, atomic::AtomicBool, mpsc},
    time::Instant,
};

use color_eyre::{self, eyre::bail, eyre::eyre};

use crate::engine::{
    command::{EngineCmd, EngineRaw},
    core::EngineCore,
};

const LOG_FILE_DIR: &str = "../log.txt";

#[derive(Debug)]
pub struct UciHandler {
    lw: Option<BufWriter<File>>,
    tx: mpsc::Sender<EngineCmd>,
    rx: mpsc::Receiver<color_eyre::Result<EngineRaw>>,
    stop_flag: Arc<AtomicBool>,
}

impl UciHandler {
    pub fn start(should_log: bool) -> color_eyre::Result<()> {
        let lw = if should_log { Some(BufWriter::new(File::create(LOG_FILE_DIR)?)) } else { None };
        let (tx_cmd, rx_cmd) = mpsc::channel::<EngineCmd>();
        let (tx_raw, rx_raw) = mpsc::channel::<color_eyre::Result<EngineRaw>>();
        let stop = Arc::new(AtomicBool::new(false));

        EngineCore::start(tx_raw, rx_cmd, stop.clone()).map_err(|x| eyre!(x))?;

        Self {
            lw,
            tx: tx_cmd,
            rx: rx_raw,
            stop_flag: stop,
        }
        .uci_loop()
    }
    fn uci_loop(&mut self) -> color_eyre::Result<()> {
        loop {
            let mut input = String::new();
            io::stdin().read_line(&mut input)?;

            let lines: Vec<&str> = input.split_ascii_whitespace().collect();
            let Some((&cmd, tokens)) = lines.split_first() else {
                continue;
            };

            match cmd {
                "uci" => {
                    self.send_uci("id name Little Penguin")?;
                    self.send_uci("id author Zachary Heskett")?;
                    self.send_uci("uciok")?;
                }
                "isready" => {
                    self.send_uci("readyok")?;
                }
                "ucinewgame" => {
                    self.position_cmd(&["startpos"]);
                }
                "position" => self.position_cmd(tokens)?,
                "go" => self.go_cmd(tokens)?,
                "quit" => break Ok(()),
                _ => continue,
            };
        }
    }

    fn position_cmd(&mut self, tokens: &[&str]) -> color_eyre::Result<()> {
        if tokens.is_empty() {
            bail!("Bad Command: position {}", tokens.join(" "));
        }
        let mut fen = String::from("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        let mut moves: Vec<String> = Vec::new();
        let moves_pos = match tokens[0] {
            "startpos" => 1,
            "fen" => {
                if tokens.len() - 1 < 6 {
                    bail!("Bad Command: position {}", tokens.join(" "));
                }
                fen = tokens[1..=6].join(" ");
                7
            }
            _ => bail!("Bad Command: position {}", tokens.join(" ")),
        };

        if tokens.len() <= moves_pos + 1 {
            return Ok(());
        }

        for &m in &tokens[(moves_pos + 1)..] {
            moves.push(m.to_owned());
        }

        self.tx.send(EngineCmd::Position(fen, moves))?;

        Ok(())
    }

    fn go_cmd(&mut self, tokens: &[&str]) -> color_eyre::Result<()> {
        if !tokens.is_empty() && tokens[0] == "perft" {
            if tokens.len() != 2 {
                bail!("Bad Command: go {}", tokens.join(" "));
            }
            let depth: i32 = tokens[1].parse()?;
            self.send_uci(&core.board.perft_divide(depth))?;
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
            self.send_uci(out)?;
            return Ok(());
        }

        let m = core.best_move().map_err(|x| eyre!(x))?.encode();
        self.send_uci(&format!("bestmove {m}"))?;
        Ok(())
    }

    fn send_uci(&mut self, text: &str) -> color_eyre::Result<()> {
        let mut stdout = io::stdout().lock();
        if let Some(lw) = &mut self.lw {
            writeln!(lw, "{text}")?;
            lw.flush()?;
        }
        writeln!(stdout, "{text}")?;
        stdout.flush()?;
        Ok(())
    }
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
