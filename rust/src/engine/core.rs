use std::{
    error::Error,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, RecvError},
    },
    thread,
    time::Instant,
};

use color_eyre::eyre::Result;
use tract::prelude::*;

use crate::{
    board::Board,
    engine::{
        command::{EngineCmd, EngineRaw},
        mcts::MCTNode,
        translation::{board_to_tensor, move_to_idx, sig_2xm1, softmax},
    },
    moves::Move,
    pieces::Side,
};

pub const IN_TENSOR_SIZE: usize = 14 * 8 * 8;
pub const IDXS_SIZE: usize = 73 * 8 * 8;
const MAX_MCTS_ITERS: usize = 16_384;
const TIME_DIVISOR: u32 = 20;
const INC_DIVISOR: u32 = 2;
const TIME_MARGIN: u32 = 5;

// const DEFAULT_BATCH_CAPACITY: usize = 128 * TENSOR_SIZE;

#[derive(Debug)]
pub struct EngineCore {
    pub tx: mpsc::Sender<color_eyre::Result<EngineRaw>>,
    pub rx: mpsc::Receiver<EngineCmd>,
    pub board: Board,
    pub stop: Arc<AtomicBool>,
    player: Side,
    nodes_searched: u32,
    model: Runnable,
    mct: Vec<MCTNode>,
}

impl EngineCore {
    pub fn start(
        tx: mpsc::Sender<color_eyre::Result<EngineRaw>>,
        rx: mpsc::Receiver<EngineCmd>,
        stop: Arc<AtomicBool>,
    ) -> Result<(), Box<dyn Error + Send + Sync>> {
        let model = tract::onnx()?
            .load("../networks/penguin.onnx")?
            .into_model()?
            .into_runnable()?;

        let mut new = Self {
            tx,
            rx,
            stop,
            board: Board::new(),
            player: Side::White,
            nodes_searched: 0,
            mct: Vec::new(),
            model,
        };

        thread::spawn(move || -> color_eyre::Result<(), RecvError> { new.poll() });

        Ok(())
    }

    pub fn best_move(
        &mut self,
        move_time: Option<u32>,
    ) -> Result<Move, Box<dyn Error + Send + Sync>> {
        let moves = self.board.take_moves();
        if moves.is_empty() {
            return Ok(Move::NULL);
        }

        self.player = self.board.state.turn;
        self.nodes_searched = 1;

        self.run_mcts(&moves, move_time)?;

        let root = &self.mct[0];
        let best = moves[self.best_mct(root)];

        debug_assert_ne!(best, Move::NULL);
        Ok(best)
    }

    fn run_mcts(
        &mut self,
        moves: &[Move],
        move_time: Option<u32>,
    ) -> Result<(), Box<dyn Error + Send + Sync>> {
        let start_time = Instant::now();
        self.mct.clear();

        self.mct.push(MCTNode::new(1.0, Move::NULL));
        let (value, priors) = self.evaluate(moves)?;
        MCTNode::expand(&mut self.mct, 0, moves, &priors);
        self.backpropagate(value, &[0]);

        let max_time = if let Some(time) = move_time {
            time
        } else {
            self.board.timers_ms[self.board.state.turn] / TIME_DIVISOR
                + self.board.incs_ms[self.board.state.turn] / INC_DIVISOR
        }
        .saturating_sub(TIME_MARGIN);

        let mut max_depth = 0;
        let mut trajectory: Vec<u32> = Vec::new();
        for _ in 0..MAX_MCTS_ITERS {
            trajectory.clear();
            let value = self.node_select_and_expand(&mut trajectory)?;
            self.backpropagate(value, &trajectory);

            max_depth = trajectory.len().max(max_depth);

            if start_time.elapsed().as_millis() as u32 >= max_time
                || self.stop.load(Ordering::Relaxed)
                || self.mct[0].mate_num != 0
            {
                break;
            }
        }

        log::debug!("Depth: {max_depth}");
        Ok(())
    }

    fn node_select_and_expand(
        &mut self,
        trajectory: &mut Vec<u32>,
    ) -> Result<f32, Box<dyn Error + Send + Sync>> {
        let mut node_idx: u32 = 0;
        trajectory.push(node_idx);
        let mut invert = false;

        while let Some(child_idx) = self.mct[node_idx as usize].select(&self.mct, invert) {
            let child = &self.mct[child_idx as usize];
            trajectory.push(child_idx);
            self.board.push(child.action);
            if child.is_terminal() {
                return Ok(child.value());
            }

            node_idx = child_idx;
            invert = !invert;
        }

        self.nodes_searched += 1;

        if self.board.is_draw() {
            return Ok(0.0);
        }
        if self.board.is_loss() {
            self.mct[node_idx as usize].mate_num =
                if self.board.state.turn == self.player { -1 } else { 1 };
            return Ok(if self.board.state.turn == self.player { -1.0 } else { 1.0 });
        }

        let moves = self.board.take_moves();
        let (mut value, priors) = self.evaluate(&moves)?;
        value = if self.board.state.turn == self.player { value } else { -value };

        MCTNode::expand(&mut self.mct, node_idx, &moves, &priors);

        Ok(value)
    }

    fn backpropagate(&mut self, value: f32, trajectory: &[u32]) {
        let mut has_mate = true;
        let mut prev_mate: Option<i8> = None;
        let mut player =
            if trajectory.len().is_multiple_of(2) { self.player.other() } else { self.player };

        for &node_idx in trajectory.iter().rev() {
            let node = &mut self.mct[node_idx as usize];
            node.value_sum += value;
            node.visits += 1;

            if has_mate && let Some(prev_mate) = prev_mate {
                let invert: i8 = if player == self.player { 1 } else { -1 };
                let adj_mate = prev_mate * invert;

                if adj_mate > 0 {
                    node.mate_num = if node.mate_num == 0 {
                        (adj_mate.saturating_add(1)) * invert
                    } else {
                        (node.mate_num * invert).min(adj_mate.saturating_add(1)) * invert
                    }
                } else if adj_mate < 0 && node.mate_num * invert <= 0 {
                    let node = &self.mct[node_idx as usize];
                    let mut best = i8::MAX;
                    for c in node.iter_children(&self.mct) {
                        if c.mate_num == 0 {
                            // will get -1
                            best = 1;
                            break;
                        }
                        best = (c.mate_num * invert).min(best);
                    }

                    self.mct[node_idx as usize].mate_num = (best.max(-i8::MAX + 1) - 1) * invert;
                }
            }

            let node = &self.mct[node_idx as usize];
            has_mate = node.mate_num != 0;
            prev_mate = Some(node.mate_num);
            player = player.other();
        }

        for _ in 1..trajectory.len() {
            self.board.pop();
        }
    }

    fn best_mct(&self, node: &MCTNode) -> usize {
        log::debug!("Nodes Searched: {}", self.nodes_searched);

        if node.mate_num != 0 {
            log::debug!("Found: mate in {}", node.mate_num / 2);
            return node
                .iter_children(&self.mct)
                .enumerate()
                .filter(|(_, x)| x.mate_num.signum() == node.mate_num.signum())
                .min_by(|(_, a), (_, b)| a.mate_num.cmp(&b.mate_num))
                .unwrap()
                .0;
        }

        let found = node
            .iter_children(&self.mct)
            .enumerate()
            .filter(|(_, x)| x.mate_num == 0)
            .max_by(|(_, a), (_, b)| a.visits.cmp(&b.visits))
            .unwrap();

        log::debug!("Selected Value: {}", found.1.value());
        log::debug!("Selected Visits: {}", found.1.visits);

        found.0
    }

    /// Value, Actions
    fn evaluate(
        &mut self,
        moves: &[Move],
    ) -> Result<(f32, Vec<f32>), Box<dyn Error + Send + Sync>> {
        let mut batch = [0.0; IN_TENSOR_SIZE];
        board_to_tensor(&mut batch, &self.board);
        let input = Tensor::from_slice(&[1, 14, 8, 8], &batch)?;
        let run = self.model.run([input])?;
        let value = sig_2xm1(run[0].as_slice::<f32>()?[0]);
        let raw_policy = run[1].as_slice::<f32>()?;
        let mut options: Vec<f32> = moves
            .iter()
            .map(|&m| raw_policy[move_to_idx(m, self.board.state.turn)])
            .collect();
        softmax(&mut options);

        Ok((value, options))
    }
}
