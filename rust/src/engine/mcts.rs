use crate::moves::Move;

const C_PUCT: f32 = 1.5;
const FPU_MODIFIER: f32 = 0.33;

#[derive(Debug, Default)]
pub struct MCTNode {
    pub prior: f32,
    pub action: Move,
    pub children_idx: u32,
    pub num_children: u8,
    pub visits: u32,
    pub value_sum: f32,
    pub mate_num: i8,
}

impl MCTNode {
    pub fn new(prior: f32, action: Move) -> Self {
        MCTNode {
            prior,
            action,
            ..Default::default()
        }
    }

    pub fn expand(nodes: &mut Vec<MCTNode>, idx: u32, moves: &[Move], priors: &[f32]) {
        debug_assert_eq!(moves.len(), priors.len());

        let move_priors = moves.iter().zip(priors);
        nodes[idx as usize].children_idx = nodes.len() as u32;
        nodes[idx as usize].num_children = move_priors.len() as u8;
        nodes.reserve(move_priors.len());
        for (&m, &p) in move_priors {
            nodes.push(Self::new(p, m));
        }
    }

    pub fn select(&self, nodes: &[Self], invert: bool) -> Option<u32> {
        if !self.visited() {
            return None;
        }

        let fpu = self.fpu_value(nodes, invert);
        let child_val = nodes
            [self.children_idx as usize..(self.children_idx as usize + self.num_children as usize)]
            .iter()
            .enumerate()
            .filter(|(_, x)| x.mate_num == 0)
            .map(|(i, x)| (i, self.puct_value(x, fpu, invert)))
            .max_by(|(_, x), (_, y)| x.total_cmp(y));

        child_val.map(|(i, _)| i as u32 + self.children_idx)
    }

    pub fn iter_children<'a>(&self, nodes: &'a [Self]) -> impl Iterator<Item = &'a Self> {
        nodes[self.children_idx as usize..(self.children_idx as usize + self.num_children as usize)]
            .iter()
    }

    #[inline]
    pub fn is_terminal(&self) -> bool {
        self.visited() && self.num_children == 0
    }

    #[inline]
    /// Q value
    pub fn value(&self) -> f32 {
        if self.visited() { self.value_sum / self.visits as f32 } else { 0.0 }
    }

    fn puct_value(&self, child: &Self, fpu: f32, invert: bool) -> f32 {
        let exploration_value =
            C_PUCT * child.prior * ((self.visits as f32).sqrt() / (1.0 + child.visits as f32));

        let c_val =
            if child.visited() { if invert { -child.value() } else { child.value() } } else { fpu };

        c_val + exploration_value
    }

    fn fpu_value(&self, nodes: &[Self], invert: bool) -> f32 {
        let priors: f32 = self
            .iter_children(nodes)
            .filter(|x| x.visited())
            .map(|x| x.prior)
            .sum();

        let val = if invert { -self.value() } else { self.value() };
        val - FPU_MODIFIER * priors.sqrt()
    }

    #[inline]
    fn visited(&self) -> bool {
        self.visits > 0
    }
}
