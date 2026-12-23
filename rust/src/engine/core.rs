use std::error::Error;

use color_eyre::eyre::Result;
use tract::prelude::*;

use crate::{board::Board, moves::Move};

const TENSOR_SIZE: usize = 12 * 8 * 8;

#[derive(Debug)]
pub struct EngineCore {
    pub board: Board,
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
            model,
        })
    }

    pub fn best_move(&mut self) -> Result<Move, Box<dyn Error + Send + Sync>> {
        let zeros = vec![0.0_f32; TENSOR_SIZE];
        let input = Tensor::from_slice(&[1, 12, 8, 8], &zeros)?;
        let run = self.model.run([input])?;
        let eval: &[f32] = run[0].as_slice()?;
        println!("{}", eval[0]);
        Ok(Move::NULL)
    }
}
