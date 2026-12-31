use std::{
    io,
    sync::mpsc::{self, RecvError},
    time::Instant,
};

use color_eyre::eyre::eyre;

use crate::engine::{core::EngineCore, uci::UciHandler};

#[derive(Debug)]
pub enum EngineCmd {
    Bench(i32),
    Go,
    IsReady,
    PerftDivide(i32),
    Position(String, Vec<String>),
}

#[derive(Debug)]
pub enum EngineRaw {
    In(String, Vec<String>),
    Out(String),
}

impl EngineCore {
    pub fn poll(&mut self) -> color_eyre::Result<(), RecvError> {
        loop {
            let send_res = match self.rx.recv()? {
                EngineCmd::Bench(depth) => self.run_bench(depth),
                EngineCmd::Go => self.run_go(),
                EngineCmd::IsReady => self.run_ready(),
                EngineCmd::PerftDivide(depth) => self.run_perft(depth),
                EngineCmd::Position(fen, items) => self.run_pos(fen, items),
            };

            if send_res.is_err() {
                break Ok(());
            }
        }
    }

    fn run_bench(&mut self, depth: i32) -> color_eyre::Result<()> {
        let start = Instant::now();
        let result = self.board.perft(depth);
        let dur = start.elapsed();

        let out = format!(
            "Nodes searched: {}\nNodes per second: {}",
            result,
            to_pretty(result as f64 / dur.as_secs_f64())
        );

        self.tx.send(Ok(EngineRaw::Out(out)))?;
        Ok(())
    }

    fn run_go(&mut self) -> color_eyre::Result<()> {
        let m = self.best_move().map_err(|x| eyre!(x))?.encode();

        let out = format!("bestmove {m}");

        self.tx.send(Ok(EngineRaw::Out(out)))?;
        Ok(())
    }

    fn run_ready(&mut self) -> color_eyre::Result<()> {
        self.tx.send(Ok(EngineRaw::Out("readyok".to_owned())))?;
        Ok(())
    }

    fn run_perft(&mut self, depth: i32) -> color_eyre::Result<()> {
        let result = self.board.perft_divide(depth);

        self.tx.send(Ok(EngineRaw::Out(result)))?;
        Ok(())
    }

    fn run_pos(&mut self, fen: String, moves: Vec<String>) -> color_eyre::Result<()> {
        if let Err(err) = self.board.set_fen(&fen) {
            self.tx.send(Err(err))?;
            return Ok(());
        }
        for m_enc in moves {
            if let Err(err) = self.board.push_encoded(&m_enc) {
                self.tx.send(Err(err))?;
                return Ok(());
            }
        }

        Ok(())
    }
}

impl UciHandler {
    pub fn poll_stdin(tx: mpsc::Sender<color_eyre::Result<EngineRaw>>) -> color_eyre::Result<()> {
        loop {
            let mut input = String::new();
            if let Err(stdin_err) = io::stdin().read_line(&mut input)
                && tx.send(Err(stdin_err.into())).is_err()
            {
                break Ok(());
            };

            let lines: Vec<&str> = input.split_ascii_whitespace().collect();
            let Some((&cmd, tokens)) = lines.split_first() else {
                continue;
            };

            let tokens: Vec<String> = tokens.iter().map(|&x| x.to_owned()).collect();
            if tx.send(Ok(EngineRaw::In(cmd.to_owned(), tokens))).is_err() {
                break Ok(());
            }
        }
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
