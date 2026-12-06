use crate::eval;


pub const EMPTY: u8 = 0;
pub const PAWN: u8 = 1;
pub const KNIGHT: u8 = 2;
pub const BISHOP: u8 = 3;
pub const ROOK: u8 = 4;
pub const QUEEN: u8 = 5;
pub const KING: u8 = 6;

pub const WHITE: u8 = 0;
pub const BLACK: u8 = 1;

pub const NO_EP: u8 = 0xFF;
pub const MAX_PLY: usize = 640;

pub const CASTLE_WK: u8 = 1;
pub const CASTLE_WQ: u8 = 2;
pub const CASTLE_BK: u8 = 4;
pub const CASTLE_BQ: u8 = 8;

pub const N_OFF: [i32; 8] = [31, 33, 14, 18, -31, -33, -14, -18];
pub const K_OFF: [i32; 8] = [1, -1, 16, -16, 15, 17, -15, -17];
pub const B_DIRS: [i32; 4] = [15, 17, -15, -17];
pub const R_DIRS: [i32; 4] = [1, -1, 16, -16];


pub type Move = u16;

pub const NO_MOVE: Move = 0;


pub fn mk(from: u8, to: u8, promo: u8) -> Move {
    (from as u16 & 0x7F) | ((to as u16 & 0x7F) << 7) | ((promo as u16 & 3) << 14)
}

pub fn mv_from(m: Move) -> u8 {
    (m & 0x7F) as u8
}

pub fn mv_to(m: Move) -> u8 {
    ((m >> 7) & 0x7F) as u8
}

pub fn mv_promo(m: Move) -> u8 {
    (m >> 14) as u8
}

pub fn color_of(p: u8) -> u8 {
    (p >> 3) & 1
}

pub fn kind(p: u8) -> u8 {
    p & 7
}

pub fn make_piece(color: u8, k: u8) -> u8 {
    (color << 3) | k
}

pub fn on_board(s: i32) -> bool {
    s & 0x88 == 0
}


fn mix(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    x ^= x >> 16;
    x
}

fn z_piece(p: u8, s: u8) -> u32 {
    mix((((p as u32) << 7) | s as u32) + 1)
}

fn z_castle(c: u8) -> u32 {
    mix(0x1000 + c as u32)
}

fn z_ep(ep: u8) -> u32 {
    if ep == NO_EP {
        0
    } else {
        mix(0x2000 + (ep & 7) as u32)
    }
}

const Z_SIDE: u32 = 0x9E37_79B9;


fn rights_mask(s: u8) -> u8 {
    match s {
        0x00 => !CASTLE_WQ,
        0x07 => !CASTLE_WK,
        0x04 => !(CASTLE_WK | CASTLE_WQ),
        0x70 => !CASTLE_BQ,
        0x77 => !CASTLE_BK,
        0x74 => !(CASTLE_BK | CASTLE_BQ),
        _ => 0xFF,
    }
}


#[derive(Clone, Copy)]
pub struct Undo {
    pub hash: u32,
    pub mv: Move,
    pub cap: u8,
    pub moved: u8,
    pub castle: u8,
    pub ep: u8,
    pub half: u8,
}

impl Undo {
    pub const ZERO: Undo = Undo {
        hash: 0,
        mv: 0,
        cap: 0,
        moved: 0,
        castle: 0,
        ep: 0,
        half: 0,
    };
}


#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Playing,
    Checkmate,
    Stalemate,
    DrawRepetition,
    DrawFifty,
    DrawMaterial,
    DrawLength,
}


#[derive(Clone)]
pub struct Board {
    pub sq: [u8; 128],
    pub side: u8,
    pub castle: u8,
    pub ep: u8,
    pub half: u8,
    pub full: u16,
    pub king: [u8; 2],
    pub hash: u32,
    pub mg: i32,
    pub eg: i32,
    pub phase: i32,
    pub bishops: [u8; 2],
    pub len: usize,
    pub hist: [Undo; MAX_PLY],
}


impl Board {
    pub const fn new() -> Board {
        Board {
            sq: [0; 128],
            side: WHITE,
            castle: 0,
            ep: 0,
            half: 0,
            full: 0,
            king: [0, 0],
            hash: 0,
            mg: 0,
            eg: 0,
            phase: 0,
            bishops: [0; 2],
            len: 0,
            hist: [Undo::ZERO; MAX_PLY],
        }
    }

    pub fn clear(&mut self) {
        self.sq = [0; 128];
        self.side = WHITE;
        self.castle = 0;
        self.ep = NO_EP;
        self.half = 0;
        self.full = 1;
        self.king = [0x04, 0x74];
        self.hash = 0;
        self.mg = 0;
        self.eg = 0;
        self.phase = 0;
        self.bishops = [0; 2];
        self.len = 0;
    }

    pub fn put(&mut self, s: u8, p: u8) {
        self.sq[s as usize & 127] = p;
        self.hash ^= z_piece(p, s);
        let k = kind(p);
        let c = color_of(p);
        let (m, e) = eval::piece_square(k, c, s);
        self.mg += m;
        self.eg += e;
        self.phase += eval::phase_weight(k);
        if k == BISHOP {
            self.bishops[c as usize] += 1;
        }
        if k == KING {
            self.king[c as usize] = s;
        }
    }

    pub fn take(&mut self, s: u8) {
        let p = self.sq[s as usize & 127];
        if p == EMPTY {
            return;
        }
        self.sq[s as usize & 127] = EMPTY;
        self.hash ^= z_piece(p, s);
        let k = kind(p);
        let c = color_of(p);
        let (m, e) = eval::piece_square(k, c, s);
        self.mg -= m;
        self.eg -= e;
        self.phase -= eval::phase_weight(k);
        if k == BISHOP {
            self.bishops[c as usize] = self.bishops[c as usize].saturating_sub(1);
        }
    }

    pub fn finish_setup(&mut self) {
        self.hash ^= z_castle(self.castle) ^ z_ep(self.ep);
        if self.side == BLACK {
            self.hash ^= Z_SIDE;
        }
    }

    pub fn piece_at(&self, s: u8) -> u8 {
        self.sq[s as usize & 127]
    }

    pub fn attacked(&self, s: u8, by: u8) -> bool {
        let s = s as i32;
        let pawn = make_piece(by, PAWN);
        let dir = if by == WHITE { -16 } else { 16 };
        for dx in [-1i32, 1] {
            let t = s + dir + dx;
            if on_board(t) && self.sq[t as usize & 127] == pawn {
                return true;
            }
        }
        let knight = make_piece(by, KNIGHT);
        for o in N_OFF {
            let t = s + o;
            if on_board(t) && self.sq[t as usize & 127] == knight {
                return true;
            }
        }
        let king = make_piece(by, KING);
        for o in K_OFF {
            let t = s + o;
            if on_board(t) && self.sq[t as usize & 127] == king {
                return true;
            }
        }
        let bishop = make_piece(by, BISHOP);
        let rook = make_piece(by, ROOK);
        let queen = make_piece(by, QUEEN);
        for d in B_DIRS {
            let mut t = s + d;
            while on_board(t) {
                let p = self.sq[t as usize & 127];
                if p != EMPTY {
                    if p == bishop || p == queen {
                        return true;
                    }
                    break;
                }
                t += d;
            }
        }
        for d in R_DIRS {
            let mut t = s + d;
            while on_board(t) {
                let p = self.sq[t as usize & 127];
                if p != EMPTY {
                    if p == rook || p == queen {
                        return true;
                    }
                    break;
                }
                t += d;
            }
        }
        false
    }

    pub fn in_check(&self) -> bool {
        self.attacked(self.king[self.side as usize & 1], self.side ^ 1)
    }

    pub fn make(&mut self, m: Move) -> bool {
        if self.len >= MAX_PLY || m == NO_MOVE {
            return false;
        }
        let from = mv_from(m);
        let to = mv_to(m);
        if (from | to) & 0x88 != 0 {
            return false;
        }
        let p = self.sq[from as usize & 127];
        let cap = self.sq[to as usize & 127];
        let us = self.side;
        if p == EMPTY || color_of(p) != us {
            return false;
        }
        if cap != EMPTY && (color_of(cap) == us || kind(cap) == KING) {
            return false;
        }
        self.hist[self.len] = Undo {
            hash: self.hash,
            mv: m,
            cap,
            moved: p,
            castle: self.castle,
            ep: self.ep,
            half: self.half,
        };
        self.len += 1;
        self.hash ^= z_ep(self.ep) ^ z_castle(self.castle);
        let k = kind(p);
        let old_ep = self.ep;
        let mut new_ep = NO_EP;
        let mut reset_half = k == PAWN || cap != EMPTY;
        if cap != EMPTY {
            self.take(to);
        }
        self.take(from);
        let mut placed = p;
        if k == PAWN {
            if cap == EMPTY && to == old_ep && (from ^ to) & 15 != 0 {
                let victim = if us == WHITE { to.wrapping_sub(16) } else { to.wrapping_add(16) };
                self.take(victim);
                reset_half = true;
            }
            let diff = to as i32 - from as i32;
            if diff == 32 || diff == -32 {
                let mid = ((from as i32 + to as i32) / 2) as u8;
                let enemy_pawn = make_piece(us ^ 1, PAWN);
                let l = to as i32 - 1;
                let r = to as i32 + 1;
                if (on_board(l) && self.sq[l as usize & 127] == enemy_pawn)
                    || (on_board(r) && self.sq[r as usize & 127] == enemy_pawn)
                {
                    new_ep = mid;
                }
            }
            let last = if us == WHITE { 7 } else { 0 };
            if to >> 4 == last {
                placed = make_piece(us, KNIGHT + mv_promo(m));
            }
        }
        self.put(to, placed);
        if k == KING {
            let diff = to as i32 - from as i32;
            if diff == 2 {
                self.take(to + 1);
                self.put(to - 1, make_piece(us, ROOK));
            } else if diff == -2 {
                self.take(to.wrapping_sub(2));
                self.put(to + 1, make_piece(us, ROOK));
            }
        }
        self.castle &= rights_mask(from) & rights_mask(to);
        self.ep = new_ep;
        self.hash ^= z_castle(self.castle) ^ z_ep(new_ep) ^ Z_SIDE;
        self.side = us ^ 1;
        self.half = if reset_half { 0 } else { self.half.saturating_add(1) };
        if us == BLACK {
            self.full = self.full.saturating_add(1);
        }
        if self.attacked(self.king[us as usize & 1], us ^ 1) {
            self.unmake();
            return false;
        }
        true
    }

    pub fn unmake(&mut self) {
        if self.len == 0 {
            return;
        }
        self.len -= 1;
        let u = self.hist[self.len];
        self.side ^= 1;
        let us = self.side;
        if u.mv == NO_MOVE {
            self.ep = u.ep;
            self.half = u.half;
            self.hash = u.hash;
            return;
        }
        let from = mv_from(u.mv);
        let to = mv_to(u.mv);
        self.take(to);
        self.put(from, u.moved);
        if u.cap != EMPTY {
            self.put(to, u.cap);
        }
        let k = kind(u.moved);
        if k == PAWN && u.cap == EMPTY && to == u.ep && (from ^ to) & 15 != 0 {
            let victim = if us == WHITE { to.wrapping_sub(16) } else { to.wrapping_add(16) };
            self.put(victim, make_piece(us ^ 1, PAWN));
        }
        if k == KING {
            let diff = to as i32 - from as i32;
            if diff == 2 {
                self.take(to - 1);
                self.put(to + 1, make_piece(us, ROOK));
            } else if diff == -2 {
                self.take(to + 1);
                self.put(to.wrapping_sub(2), make_piece(us, ROOK));
            }
        }
        self.castle = u.castle;
        self.ep = u.ep;
        self.half = u.half;
        self.hash = u.hash;
        if us == BLACK {
            self.full = self.full.saturating_sub(1);
        }
    }

    pub fn make_null(&mut self) -> bool {
        if self.len >= MAX_PLY {
            return false;
        }
        self.hist[self.len] = Undo {
            hash: self.hash,
            mv: NO_MOVE,
            cap: EMPTY,
            moved: EMPTY,
            castle: self.castle,
            ep: self.ep,
            half: self.half,
        };
        self.len += 1;
        self.hash ^= z_ep(self.ep) ^ Z_SIDE;
        self.ep = NO_EP;
        self.side ^= 1;
        self.half = self.half.saturating_add(1);
        true
    }

    pub fn repetitions(&self) -> u32 {
        let mut n = 0;
        let mut back = 2usize;
        let lim = self.half as usize;
        while back <= lim && back <= self.len {
            if self.hist[self.len - back].hash == self.hash {
                n += 1;
            }
            back += 2;
        }
        n
    }

    pub fn insufficient_material(&self) -> bool {
        let mut knights = 0;
        let mut bishops = 0;
        let mut colors = 0u8;
        for r in 0..8u8 {
            for f in 0..8u8 {
                let p = self.sq[(r * 16 + f) as usize & 127];
                match kind(p) {
                    PAWN | ROOK | QUEEN => return false,
                    KNIGHT => knights += 1,
                    BISHOP => {
                        bishops += 1;
                        colors |= 1 << ((r + f) & 1);
                    }
                    _ => {}
                }
            }
        }
        knights + bishops <= 1 || (knights == 0 && colors != 3)
    }

    pub fn status(&mut self) -> Status {
        let mut buf = [NO_MOVE; 256];
        let n = self.gen(&mut buf, false);
        let mut any = false;
        for i in 0..n {
            if self.make(buf[i]) {
                self.unmake();
                any = true;
                break;
            }
        }
        if !any {
            return if self.in_check() { Status::Checkmate } else { Status::Stalemate };
        }
        if self.insufficient_material() {
            return Status::DrawMaterial;
        }
        if self.repetitions() >= 2 {
            return Status::DrawRepetition;
        }
        if self.half >= 100 {
            return Status::DrawFifty;
        }
        if self.len + 2 >= MAX_PLY {
            return Status::DrawLength;
        }
        Status::Playing
    }
}
