use crate::board::*;
use crate::eval::{evaluate, VALUE_MG};


pub const INF: i32 = 32000;
pub const MATE: i32 = 30000;
pub const MAX_SEARCH_PLY: usize = 48;
pub const TT_SIZE: usize = 1 << 11;
pub const ARENA: usize = 3072;
pub const ROOT_MAX: usize = 160;

const FLAG_EXACT: u8 = 1;
const FLAG_LOWER: u8 = 2;
const FLAG_UPPER: u8 = 3;


#[derive(Clone, Copy)]
struct Entry {
    key: u32,
    mv: Move,
    score: i16,
    depth: i8,
    flag: u8,
}


#[derive(Clone, Copy)]
pub struct Limits {
    pub max_depth: i32,
    pub max_nodes: u32,
    pub deadline_ms: u64,
    pub margin: i32,
}


#[derive(Clone, Copy)]
pub struct Outcome {
    pub best: Move,
    pub score: i32,
    pub depth: i32,
    pub nodes: u32,
}


pub struct Searcher {
    tt: [Entry; TT_SIZE],
    moves: [Move; ARENA],
    scores: [i16; ARENA],
    killers: [[Move; 2]; MAX_SEARCH_PLY + 2],
    hist: [[i16; 64]; 16],
    pub root: [(Move, i32); ROOT_MAX],
    pub root_n: usize,
    pub nodes: u32,
    limit: u32,
    stop: bool,
    deadline: u64,
    clock: Option<fn() -> u64>,
    pub rng: u32,
}


fn to_tt(score: i32, ply: usize) -> i16 {
    let s = if score > MATE - 200 {
        score + ply as i32
    } else if score < -MATE + 200 {
        score - ply as i32
    } else {
        score
    };
    s.clamp(-32000, 32000) as i16
}


fn from_tt(score: i16, ply: usize) -> i32 {
    let s = score as i32;
    if s > MATE - 200 {
        s - ply as i32
    } else if s < -MATE + 200 {
        s + ply as i32
    } else {
        s
    }
}


fn sq64(s: u8) -> usize {
    ((s >> 4) as usize & 7) * 8 + (s as usize & 7)
}


impl Searcher {
    pub const fn new() -> Searcher {
        Searcher {
            tt: [Entry { key: 0, mv: 0, score: 0, depth: 0, flag: 0 }; TT_SIZE],
            moves: [0; ARENA],
            scores: [0; ARENA],
            killers: [[0; 2]; MAX_SEARCH_PLY + 2],
            hist: [[0; 64]; 16],
            root: [(0, 0); ROOT_MAX],
            root_n: 0,
            nodes: 0,
            limit: 0,
            stop: false,
            deadline: 0,
            clock: None,
            rng: 0,
        }
    }

    pub fn reset(&mut self) {
        for e in self.tt.iter_mut() {
            e.flag = 0;
            e.key = 0;
        }
        self.killers = [[0; 2]; MAX_SEARCH_PLY + 2];
        self.hist = [[0; 64]; 16];
    }

    pub fn set_clock(&mut self, f: fn() -> u64) {
        self.clock = Some(f);
    }

    pub fn seed(&mut self, s: u32) {
        self.rng = if s == 0 { 0x2545_F491 } else { s };
    }

    pub fn rand(&mut self) -> u32 {
        let mut x = if self.rng == 0 { 0x2545_F491 } else { self.rng };
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x
    }

    fn tick(&mut self) -> bool {
        self.nodes = self.nodes.wrapping_add(1);
        if self.nodes >= self.limit {
            self.stop = true;
        } else if self.nodes & 511 == 0 && self.deadline != 0 {
            if let Some(f) = self.clock {
                if f() >= self.deadline {
                    self.stop = true;
                }
            }
        }
        self.stop
    }

    fn score_move(&self, b: &Board, m: Move, tt_move: Move, ply: usize) -> i16 {
        if m == tt_move {
            return 30000;
        }
        let from = mv_from(m);
        let to = mv_to(m);
        let p = b.sq[from as usize & 127];
        let victim = b.sq[to as usize & 127];
        let k = kind(p);
        if k == PAWN && (to >> 4 == 0 || to >> 4 == 7) {
            return if mv_promo(m) == 3 { 12000 } else { 500 };
        }
        if victim != EMPTY {
            return 10000 + kind(victim) as i16 * 16 - k as i16;
        }
        if k == PAWN && to == b.ep {
            return 10000 + 16 - 1;
        }
        let kl = &self.killers[ply.min(MAX_SEARCH_PLY)];
        if kl[0] == m {
            return 9100;
        }
        if kl[1] == m {
            return 9000;
        }
        self.hist[p as usize & 15][sq64(to) & 63]
    }

    fn qsearch(&mut self, b: &mut Board, mut alpha: i32, beta: i32, ply: usize, base: usize) -> i32 {
        if self.tick() {
            return 0;
        }
        let stand = evaluate(b);
        if ply >= MAX_SEARCH_PLY || base + 96 > ARENA {
            return stand;
        }
        if stand >= beta {
            return stand;
        }
        if stand > alpha {
            alpha = stand;
        }
        let n = b.gen(&mut self.moves[base..], true);
        let end = base + n;
        for i in base..end {
            self.scores[i] = self.score_move(b, self.moves[i], NO_MOVE, ply);
        }
        for i in base..end {
            let mut bi = i;
            for j in i + 1..end {
                if self.scores[j] > self.scores[bi] {
                    bi = j;
                }
            }
            self.moves.swap(i, bi);
            self.scores.swap(i, bi);
            let m = self.moves[i];
            let victim = b.sq[mv_to(m) as usize & 127];
            let gain = VALUE_MG[kind(victim) as usize % 7];
            if stand + gain + 200 < alpha && mv_promo(m) != 3 && self.scores[i] < 12000 {
                continue;
            }
            if !b.make(m) {
                continue;
            }
            let score = -self.qsearch(b, -beta, -alpha, ply + 1, end);
            b.unmake();
            if self.stop {
                return 0;
            }
            if score >= beta {
                return score;
            }
            if score > alpha {
                alpha = score;
            }
        }
        alpha
    }

    fn negamax(
        &mut self,
        b: &mut Board,
        mut depth: i32,
        mut alpha: i32,
        beta: i32,
        ply: usize,
        base: usize,
        null_ok: bool,
    ) -> i32 {
        if self.tick() {
            return 0;
        }
        if ply > 0 && (b.half >= 100 || b.repetitions() >= 1) {
            return 0;
        }
        if ply >= MAX_SEARCH_PLY || base + 96 > ARENA {
            return evaluate(b);
        }
        let in_check = b.in_check();
        if in_check {
            depth += 1;
        }
        if depth <= 0 {
            return self.qsearch(b, alpha, beta, ply, base);
        }
        let pv_node = beta - alpha > 1;
        let key = b.hash;
        let slot = key as usize & (TT_SIZE - 1);
        let e = self.tt[slot];
        let mut tt_move = NO_MOVE;
        if e.flag != 0 && e.key == key {
            tt_move = e.mv;
            if ply > 0 && e.depth as i32 >= depth {
                let s = from_tt(e.score, ply);
                if e.flag == FLAG_EXACT
                    || (e.flag == FLAG_LOWER && s >= beta)
                    || (e.flag == FLAG_UPPER && s <= alpha)
                {
                    return s;
                }
            }
        }
        if !pv_node && !in_check && null_ok && depth >= 3 && b.phase >= 2 && evaluate(b) >= beta {
            if b.make_null() {
                let r = 2 + depth / 4;
                let s = -self.negamax(b, depth - 1 - r, -beta, -beta + 1, ply + 1, base, false);
                b.unmake();
                if self.stop {
                    return 0;
                }
                if s >= beta {
                    return if s > MATE - 200 { beta } else { s };
                }
            }
        }
        let n = b.gen(&mut self.moves[base..], false);
        let end = base + n;
        for i in base..end {
            self.scores[i] = self.score_move(b, self.moves[i], tt_move, ply);
        }
        let orig_alpha = alpha;
        let mut best = -INF;
        let mut best_mv = NO_MOVE;
        let mut legal = 0;
        for i in base..end {
            let mut bi = i;
            for j in i + 1..end {
                if self.scores[j] > self.scores[bi] {
                    bi = j;
                }
            }
            self.moves.swap(i, bi);
            self.scores.swap(i, bi);
            let m = self.moves[i];
            let from = mv_from(m);
            let to = mv_to(m);
            let mover = b.sq[from as usize & 127];
            let quiet = b.sq[to as usize & 127] == EMPTY
                && !(kind(mover) == PAWN && (to >> 4 == 0 || to >> 4 == 7 || to == b.ep));
            if !b.make(m) {
                continue;
            }
            legal += 1;
            let gives_check = b.in_check();
            let score;
            if legal == 1 {
                score = -self.negamax(b, depth - 1, -beta, -alpha, ply + 1, end, true);
            } else {
                let mut r = 0;
                if depth >= 3 && legal > 3 && quiet && !in_check && !gives_check {
                    r = if legal > 8 { 2 } else { 1 };
                }
                let mut s = -self.negamax(b, depth - 1 - r, -alpha - 1, -alpha, ply + 1, end, true);
                if s > alpha && (r > 0 || s < beta) {
                    s = -self.negamax(b, depth - 1, -beta, -alpha, ply + 1, end, true);
                }
                score = s;
            }
            b.unmake();
            if self.stop {
                return 0;
            }
            if score > best {
                best = score;
                best_mv = m;
                if score > alpha {
                    alpha = score;
                    if alpha >= beta {
                        if quiet {
                            let kl = &mut self.killers[ply.min(MAX_SEARCH_PLY)];
                            if kl[0] != m {
                                kl[1] = kl[0];
                                kl[0] = m;
                            }
                            let h = &mut self.hist[mover as usize & 15][sq64(to) & 63];
                            *h = (*h as i32 + depth * depth).min(8000) as i16;
                        }
                        break;
                    }
                }
            }
        }
        if legal == 0 {
            return if in_check { -MATE + ply as i32 } else { 0 };
        }
        let flag = if best <= orig_alpha {
            FLAG_UPPER
        } else if best >= beta {
            FLAG_LOWER
        } else {
            FLAG_EXACT
        };
        self.tt[slot] = Entry {
            key,
            mv: best_mv,
            score: to_tt(best, ply),
            depth: depth.clamp(0, 100) as i8,
            flag,
        };
        best
    }

    pub fn search_root(&mut self, b: &mut Board, lim: &Limits) -> Outcome {
        let mut tmp = [NO_MOVE; 256];
        let total = b.legal_moves(&mut tmp);
        let n = total.min(ROOT_MAX);
        for i in 0..n {
            self.root[i] = (tmp[i], 0);
        }
        self.root_n = n;
        self.nodes = 0;
        self.stop = false;
        self.limit = lim.max_nodes.max(1);
        self.deadline = lim.deadline_ms;
        if n == 0 {
            return Outcome { best: NO_MOVE, score: 0, depth: 0, nodes: 0 };
        }
        let mut out = Outcome { best: self.root[0].0, score: 0, depth: 0, nodes: 0 };
        if n == 1 {
            return out;
        }
        let mut cur = [0i32; ROOT_MAX];
        for d in 1..=lim.max_depth.max(1) {
            let mut best_score = -INF;
            let mut finished = true;
            for i in 0..n {
                let m = self.root[i].0;
                if !b.make(m) {
                    cur[i] = -INF;
                    continue;
                }
                let lo = if i == 0 { -INF } else { best_score - lim.margin };
                let mut s;
                if i == 0 {
                    s = -self.negamax(b, d - 1, -INF, INF, 1, 0, true);
                } else if lim.margin == 0 {
                    s = -self.negamax(b, d - 1, -lo - 1, -lo, 1, 0, true);
                    if s > lo && !self.stop {
                        s = -self.negamax(b, d - 1, -INF, -lo, 1, 0, true);
                    }
                } else {
                    s = -self.negamax(b, d - 1, -INF, -lo, 1, 0, true);
                }
                b.unmake();
                if self.stop {
                    finished = false;
                    break;
                }
                if s <= lo {
                    s = lo;
                }
                cur[i] = s;
                if s > best_score {
                    best_score = s;
                }
            }
            if !finished {
                break;
            }
            for i in 0..n {
                self.root[i].1 = cur[i];
            }
            for i in 0..n {
                let mut bi = i;
                for j in i + 1..n {
                    if self.root[j].1 > self.root[bi].1 {
                        bi = j;
                    }
                }
                self.root.swap(i, bi);
            }
            out = Outcome { best: self.root[0].0, score: self.root[0].1, depth: d, nodes: self.nodes };
            if self.root[0].1.abs() > MATE - 200 {
                break;
            }
        }
        out.nodes = self.nodes;
        self.stop = false;
        out
    }
}
