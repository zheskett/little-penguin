use std::sync::mpsc::RecvError;

use crate::engine::core::EngineCore;

#[derive(Debug)]
pub enum EngineCmd {
    Bench(u8),
    Go,
    Perft(u8),
    Position(String, Vec<String>),
}

#[derive(Debug)]
pub enum EngineRaw {
    In(String),
    Out(String),
}

impl EngineCore {
    pub fn poll(&mut self) -> color_eyre::Result<(), RecvError> {
        loop {
            match self.rx.recv()? {
                EngineCmd::Bench(_) => todo!(),
                EngineCmd::Go => self.run_go(),
                EngineCmd::Perft(_) => todo!(),
                EngineCmd::Position(fen, items) => self.run_pos(fen, items),
            }
        }
    }

    fn run_pos(&mut self, fen: String, moves: Vec<String>) {}

    fn run_go(&mut self) {}
}
