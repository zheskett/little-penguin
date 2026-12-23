use std::error::Error;

use argminmax::ArgMinMax;
use color_eyre::eyre::Result;
use tract::prelude::*;

use crate::{board::Board, engine::translation::board_to_tensor, moves::Move};

pub const TENSOR_SIZE: usize = 12 * 8 * 8;
const DEFAULT_BATCH_CAPACITY: usize = 128 * TENSOR_SIZE;

#[derive(Debug)]
pub struct EngineCore {
    pub board: Board,
    pub batch: Vec<f32>,
    pub model: Runnable,
}

impl EngineCore {
    pub fn new() -> Result<Self, Box<dyn Error + Send + Sync>> {
        let model = tract::onnx()?
            .load("../networks/penguin.onnx")?
            .into_model()?
            .into_runnable()?;

        Ok(Self {
            board: Board::new(),
            batch: Vec::with_capacity(DEFAULT_BATCH_CAPACITY),
            model,
        })
    }

    pub fn best_move(&mut self) -> Result<Move, Box<dyn Error + Send + Sync>> {
        let moves = self.board.gen_moves();
        if moves.is_empty() {
            return Ok(Move::NULL);
        }

        let mini_max_tensor = self.mini_max(&moves)?;
        let eval = mini_max_tensor.as_slice::<f32>()?;
        let best_idx = eval.argmin();

        Ok(moves[best_idx])
    }

    fn mini_max(&mut self, moves: &[Move]) -> Result<Tensor, Box<dyn Error + Send + Sync>> {
        self.batch.fill(0.0);
        if moves.len() * TENSOR_SIZE > self.batch.len() {
            self.batch.resize(moves.len() * TENSOR_SIZE, 0.0);
        }

        for (i, &m) in moves.iter().enumerate() {
            let start = i * TENSOR_SIZE;
            let end = start + TENSOR_SIZE;

            self.board.push(m);
            board_to_tensor(&mut self.batch[start..end], &self.board);
            self.board.pop();
        }

        let input = Tensor::from_slice(
            &[moves.len(), 12, 8, 8],
            &self.batch[0..moves.len() * TENSOR_SIZE],
        )?;
        let mut run = self.model.run([input])?;
        Ok(run.remove(0))
    }
}
