use std::error::Error;

use color_eyre::eyre::Result;
use tract::prelude::*;

use crate::{
    board::Board,
    engine::{
        mcts::MCTNode,
        translation::{board_to_tensor, sig_2xm1},
    },
    moves::Move,
};

pub const TENSOR_SIZE: usize = 14 * 8 * 8;
pub const IDXS_SIZE: usize = 73 * 8 * 8;
// const DEFAULT_BATCH_CAPACITY: usize = 128 * TENSOR_SIZE;

#[derive(Debug)]
pub struct EngineCore {
    pub board: Board,
    pub model: Runnable,
    pub mct: Vec<MCTNode>,
}

impl EngineCore {
    pub fn new() -> Result<Self, Box<dyn Error + Send + Sync>> {
        let model = tract::onnx()?
            .load("../networks/penguin.onnx")?
            .into_model()?
            .into_runnable()?;

        Ok(Self {
            board: Board::new(),
            mct: Vec::new(),
            model,
        })
    }

    pub fn best_move(&mut self) -> Result<Move, Box<dyn Error + Send + Sync>> {
        self.mct.clear();

        let moves = self.board.take_moves();
        if moves.is_empty() {
            return Ok(Move::NULL);
        }

        let mut best_val = f32::INFINITY;
        let mut best_move = Move::NULL;
        for m in moves {
            self.board.push(m);
            let val = if self.board.is_loss() {
                -f32::INFINITY
            } else if self.board.state.repetition >= 1 || self.board.is_draw() {
                0.0
            } else {
                let mut batch = [0.0; TENSOR_SIZE];
                board_to_tensor(&mut batch, &self.board);
                let input = Tensor::from_slice(&[1, 14, 8, 8], &batch)?;
                let run = self.model.run([input])?;
                run[0].as_slice::<f32>()?[0]
            };
            if val < best_val {
                best_val = val;
                best_move = m;
            }
            self.board.pop();
        }

        Ok(best_move)
    }

    /// Value, Actions
    fn evaluate(&mut self, moves: &[Move]) -> Result<(f32, &[f32]), Box<dyn Error + Send + Sync>> {
        let mut batch = [0.0; TENSOR_SIZE];
        board_to_tensor(&mut batch, &self.board);
        let input = Tensor::from_slice(&[1, 14, 8, 8], &batch)?;
        let run = self.model.run([input])?;
        let value = sig_2xm1(run[0].as_slice::<f32>()?[0]);
        let raw_policy = run[1].as_slice::<f32>()?;

        todo!()
    }
}
