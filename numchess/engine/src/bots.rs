use crate::board::*;
use crate::search::{Limits, Searcher};


#[derive(Clone, Copy)]
pub struct Level {
    pub elo: u16,
    pub depth: u8,
    pub nodes: u32,
    pub sigma: u16,
    pub random_pm: u16,
    pub ms: u16,
}


pub const LEVELS: [Level; 19] = [
    Level { elo: 100, depth: 2, nodes: 50, sigma: 441, random_pm: 607, ms: 300 },
    Level { elo: 200, depth: 3, nodes: 107, sigma: 355, random_pm: 312, ms: 300 },
    Level { elo: 300, depth: 3, nodes: 146, sigma: 323, random_pm: 193, ms: 300 },
    Level { elo: 400, depth: 3, nodes: 190, sigma: 296, random_pm: 92, ms: 300 },
    Level { elo: 500, depth: 4, nodes: 239, sigma: 273, random_pm: 2, ms: 400 },
    Level { elo: 600, depth: 4, nodes: 304, sigma: 250, random_pm: 0, ms: 400 },
    Level { elo: 700, depth: 4, nodes: 390, sigma: 226, random_pm: 0, ms: 400 },
    Level { elo: 800, depth: 4, nodes: 461, sigma: 211, random_pm: 0, ms: 500 },
    Level { elo: 900, depth: 5, nodes: 537, sigma: 198, random_pm: 0, ms: 500 },
    Level { elo: 1000, depth: 5, nodes: 625, sigma: 184, random_pm: 0, ms: 600 },
    Level { elo: 1200, depth: 5, nodes: 1078, sigma: 139, random_pm: 0, ms: 800 },
    Level { elo: 1400, depth: 6, nodes: 1668, sigma: 107, random_pm: 0, ms: 1000 },
    Level { elo: 1600, depth: 6, nodes: 2450, sigma: 80, random_pm: 0, ms: 1200 },
    Level { elo: 1800, depth: 7, nodes: 3961, sigma: 51, random_pm: 0, ms: 1500 },
    Level { elo: 2000, depth: 8, nodes: 6072, sigma: 29, random_pm: 0, ms: 2000 },
    Level { elo: 2200, depth: 8, nodes: 9435, sigma: 11, random_pm: 0, ms: 2500 },
    Level { elo: 2400, depth: 9, nodes: 14896, sigma: 0, random_pm: 0, ms: 3000 },
    Level { elo: 2600, depth: 11, nodes: 90533, sigma: 0, random_pm: 0, ms: 5000 },
    Level { elo: 2800, depth: 14, nodes: 1000000, sigma: 0, random_pm: 0, ms: 8000 },
];


pub fn level_for_elo(elo: u16) -> usize {
    let mut best = 0;
    for (i, l) in LEVELS.iter().enumerate() {
        if l.elo <= elo {
            best = i;
        }
    }
    best
}


pub fn pick_move(s: &mut Searcher, b: &mut Board, lvl: &Level, deadline_ms: u64) -> Move {
    let mut list = [NO_MOVE; 256];
    let total = b.legal_moves(&mut list);
    if total == 0 {
        return NO_MOVE;
    }
    if lvl.random_pm > 0 && s.rand() % 1000 < lvl.random_pm as u32 {
        return list[s.rand() as usize % total];
    }
    let sigma = lvl.sigma as i32;
    let margin = (sigma * 3).min(700);
    let lim = Limits {
        max_depth: lvl.depth as i32,
        max_nodes: lvl.nodes,
        deadline_ms,
        margin,
    };
    let out = s.search_root(b, &lim);
    if sigma == 0 || s.root_n < 2 {
        return out.best;
    }
    let best_score = s.root[0].1;
    let mut chosen = s.root[0].0;
    let mut chosen_value = i32::MIN;
    let span = (2 * sigma + 1) as u32;
    for i in 0..s.root_n {
        let (m, sc) = s.root[i];
        if i > 0 && sc <= best_score - margin {
            continue;
        }
        let noise = (s.rand() % span) as i32 + (s.rand() % span) as i32 - 2 * sigma;
        let v = sc + noise;
        if v > chosen_value {
            chosen_value = v;
            chosen = m;
        }
    }
    chosen
}
