use std::{
    fs::File,
    io::{self, BufWriter, Write},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};

use color_eyre::{self, eyre::bail, eyre::eyre};
use log::info;
use log4rs::Handle;

use crate::{
    build_log4rs,
    engine::{
        command::{EngineCmd, EngineRaw, GoInfo},
        core::EngineCore,
    },
};

const LOG_FILE_DIR: &str = "../log.txt";

#[derive(Debug)]
pub struct UciHandler {
    lw: Option<BufWriter<File>>,
    pub tx: mpsc::Sender<EngineCmd>,
    rx: mpsc::Receiver<color_eyre::Result<EngineRaw>>,
    stop_flag: Arc<AtomicBool>,
    handle: Handle,
}

impl UciHandler {
    pub fn start(handle: Handle, should_log: bool) -> color_eyre::Result<()> {
        let lw = if should_log { Some(BufWriter::new(File::create(LOG_FILE_DIR)?)) } else { None };
        let (tx_cmd, rx_cmd) = mpsc::channel::<EngineCmd>();
        let (tx_raw, rx_raw) = mpsc::channel::<color_eyre::Result<EngineRaw>>();
        let stop = Arc::new(AtomicBool::new(false));

        EngineCore::start(tx_raw.clone(), rx_cmd, stop.clone()).map_err(|x| eyre!(x))?;
        thread::spawn(move || Self::poll_stdin(tx_raw));

        Self {
            lw,
            tx: tx_cmd,
            rx: rx_raw,
            stop_flag: stop,
            handle,
        }
        .uci_loop()
    }

    fn uci_loop(&mut self) -> color_eyre::Result<()> {
        loop {
            let recv = self.rx.recv()??;
            if let EngineRaw::Out(text) = recv {
                self.send_uci(&text)?;
                continue;
            }

            let EngineRaw::In(cmd, tokens) = recv else { continue };
            info!("Received: {} {}", cmd, tokens.join(" "));

            match cmd.as_str() {
                "uci" => {
                    self.send_uci("id name Little Penguin")?;
                    self.send_uci("id author Zachary Heskett")?;
                    self.send_uci("uciok")?;
                }
                "isready" => {
                    self.tx.send(EngineCmd::IsReady)?;
                }
                "ucinewgame" => {
                    self.position_cmd(&["startpos".to_owned()])?;
                }
                "position" => self.position_cmd(&tokens)?,
                "go" => self.go_cmd(&tokens)?,
                "stop" => self.stop_flag.store(true, Ordering::Relaxed),
                "quit" => break Ok(()),
                "setoption" => self.option_cmd(&tokens)?,
                _ => continue,
            };
        }
    }

    fn position_cmd(&mut self, tokens: &[String]) -> color_eyre::Result<()> {
        if tokens.is_empty() {
            bail!("Bad Command: position {}", tokens.join(" "));
        }
        let mut fen = String::from("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        let mut moves: Vec<String> = Vec::new();
        let moves_pos = match tokens[0].as_str() {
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
            self.tx.send(EngineCmd::Position(fen, moves))?;
            return Ok(());
        }

        for m in &tokens[(moves_pos + 1)..] {
            moves.push(m.to_owned());
        }

        self.tx.send(EngineCmd::Position(fen, moves))?;

        Ok(())
    }

    fn go_cmd(&mut self, tokens: &[String]) -> color_eyre::Result<()> {
        if !tokens.is_empty() && tokens[0] == "perft" {
            if tokens.len() != 2 {
                bail!("Bad Command: go {}", tokens.join(" "));
            }
            let depth: i32 = tokens[1].parse()?;
            self.tx.send(EngineCmd::PerftDivide(depth))?;
            return Ok(());
        }

        if !tokens.is_empty() && tokens[0] == "bench" {
            if tokens.len() != 2 {
                bail!("Bad Command: go {}", tokens.join(" "));
            }
            let depth: i32 = tokens[1].parse()?;
            self.tx.send(EngineCmd::Bench(depth))?;

            return Ok(());
        }

        let mut info: GoInfo = GoInfo::default();
        let to_find = [
            ("wtime", &mut info.wtime),
            ("btime", &mut info.btime),
            ("winc", &mut info.winc),
            ("binc", &mut info.binc),
            ("movetime", &mut info.movetime),
        ];
        for item in to_find {
            let Some(pos) = tokens.iter().position(|x| x == item.0) else {
                continue;
            };

            if pos + 1 >= tokens.len() {
                bail!("Bad command: go {}", tokens.join(" "));
            }

            let parsed: i64 = tokens[pos + 1].parse()?;
            *item.1 = Some(parsed.max(0) as u32);
        }

        self.stop_flag.store(false, Ordering::Relaxed);
        self.tx.send(EngineCmd::Go(info))?;
        Ok(())
    }

    fn option_cmd(&mut self, tokens: &[String]) -> color_eyre::Result<()> {
        if tokens[0] != "name" || tokens.len() < 4 {
            return Ok(());
        }

        match tokens[1].as_str() {
            "Debug" if tokens[2] == "value" => self
                .handle
                .set_config(build_log4rs(tokens[3].parse::<bool>()?)),
            _ => (),
        }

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
