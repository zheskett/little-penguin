use crate::{moves::Move, pieces::Side};

const C_PUCT: f32 = 1.5;

#[derive(Debug, Default)]
pub struct MCTNode {
    pub prior: f32,
    pub turn: Side,
    pub action: Move,
    pub children_idx: u32,
    pub num_children: u8,
    pub visits: u32,
    pub value_sum: f32,
}

impl MCTNode {
    pub fn new(prior: f32, turn: Side, action: Move) -> Self {
        MCTNode {
            prior,
            turn,
            action,
            ..Default::default()
        }
    }

    pub fn expand(nodes: &mut Vec<MCTNode>, idx: usize, moves: &[Move], priors: &[f32]) {
        debug_assert_eq!(moves.len(), priors.len());

        let move_priors = moves.iter().zip(priors);
        nodes[idx].children_idx = nodes.len() as u32;
        nodes[idx].num_children = move_priors.len() as u8;
        nodes.reserve(move_priors.len());
        let turn = nodes[idx].turn.other();
        for (&m, &p) in move_priors {
            nodes.push(Self::new(p, turn, m));
        }
    }

    pub fn select(&self, nodes: &[Self]) -> Option<u32> {
        let child_val = nodes
            [self.children_idx as usize..(self.children_idx as usize + self.num_children as usize)]
            .iter()
            .map(|x| self.puct_value(x))
            .enumerate()
            .max_by(|(_, x), (_, y)| x.total_cmp(y));

        child_val.map(|(i, _)| i as u32 + self.children_idx)
    }

    fn puct_value(&self, child: &Self) -> f32 {
        let exploration_value =
            C_PUCT * child.prior * ((self.visits as f32).sqrt() / (1.0 + child.visits as f32));

        child.value() + exploration_value
    }

    #[inline]
    fn visited(&self) -> bool {
        self.visits > 0
    }

    #[inline]
    /// Q value
    fn value(&self) -> f32 {
        if self.visited() { self.value_sum / self.visits as f32 } else { 0.0 }
    }
}
