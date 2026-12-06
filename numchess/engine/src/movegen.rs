use crate::board::*;


fn push(out: &mut [Move], n: &mut usize, m: Move) {
    if *n < out.len() {
        out[*n] = m;
        *n += 1;
    }
}


impl Board {
    pub fn gen(&self, out: &mut [Move], caps: bool) -> usize {
        let mut n = 0usize;
        let us = self.side;
        for r in 0..8u8 {
            for f in 0..8u8 {
                let s = r * 16 + f;
                let p = self.sq[s as usize & 127];
                if p == EMPTY || color_of(p) != us {
                    continue;
                }
                match kind(p) {
                    PAWN => self.gen_pawn(out, &mut n, s, us, caps),
                    KNIGHT => self.gen_step(out, &mut n, s, us, &N_OFF, caps),
                    BISHOP => self.gen_slide(out, &mut n, s, us, &B_DIRS, caps),
                    ROOK => self.gen_slide(out, &mut n, s, us, &R_DIRS, caps),
                    QUEEN => {
                        self.gen_slide(out, &mut n, s, us, &B_DIRS, caps);
                        self.gen_slide(out, &mut n, s, us, &R_DIRS, caps);
                    }
                    KING => {
                        self.gen_step(out, &mut n, s, us, &K_OFF, caps);
                        if !caps {
                            self.gen_castle(out, &mut n, us);
                        }
                    }
                    _ => {}
                }
            }
        }
        n
    }

    fn gen_pawn(&self, out: &mut [Move], n: &mut usize, s: u8, us: u8, caps: bool) {
        let up: i32 = if us == WHITE { 16 } else { -16 };
        let start = if us == WHITE { 1 } else { 6 };
        let last = if us == WHITE { 7 } else { 0 };
        let (p_lo, p_hi) = if caps { (3u8, 4u8) } else { (0u8, 4u8) };
        let one = s as i32 + up;
        if on_board(one) {
            let o = one as u8;
            if self.sq[o as usize & 127] == EMPTY {
                if o >> 4 == last {
                    for pr in p_lo..p_hi {
                        push(out, n, mk(s, o, pr));
                    }
                } else if !caps {
                    push(out, n, mk(s, o, 0));
                    if s >> 4 == start {
                        let two = one + up;
                        if on_board(two) && self.sq[two as usize & 127] == EMPTY {
                            push(out, n, mk(s, two as u8, 0));
                        }
                    }
                }
            }
        }
        for dx in [-1i32, 1] {
            let t = s as i32 + up + dx;
            if !on_board(t) {
                continue;
            }
            let t8 = t as u8;
            let tp = self.sq[t8 as usize & 127];
            if tp != EMPTY {
                if color_of(tp) != us && kind(tp) != KING {
                    if t8 >> 4 == last {
                        for pr in p_lo..p_hi {
                            push(out, n, mk(s, t8, pr));
                        }
                    } else {
                        push(out, n, mk(s, t8, 0));
                    }
                }
            } else if self.ep != NO_EP && t8 == self.ep {
                push(out, n, mk(s, t8, 0));
            }
        }
    }

    fn gen_step(&self, out: &mut [Move], n: &mut usize, s: u8, us: u8, offs: &[i32; 8], caps: bool) {
        for o in offs {
            let t = s as i32 + o;
            if !on_board(t) {
                continue;
            }
            let tp = self.sq[t as usize & 127];
            if tp == EMPTY {
                if !caps {
                    push(out, n, mk(s, t as u8, 0));
                }
            } else if color_of(tp) != us && kind(tp) != KING {
                push(out, n, mk(s, t as u8, 0));
            }
        }
    }

    fn gen_slide(&self, out: &mut [Move], n: &mut usize, s: u8, us: u8, dirs: &[i32; 4], caps: bool) {
        for d in dirs {
            let mut t = s as i32 + d;
            while on_board(t) {
                let tp = self.sq[t as usize & 127];
                if tp == EMPTY {
                    if !caps {
                        push(out, n, mk(s, t as u8, 0));
                    }
                } else {
                    if color_of(tp) != us && kind(tp) != KING {
                        push(out, n, mk(s, t as u8, 0));
                    }
                    break;
                }
                t += d;
            }
        }
    }

    fn gen_castle(&self, out: &mut [Move], n: &mut usize, us: u8) {
        let (rk, rq, e) = if us == WHITE {
            (CASTLE_WK, CASTLE_WQ, 0x04u8)
        } else {
            (CASTLE_BK, CASTLE_BQ, 0x74u8)
        };
        if self.castle & (rk | rq) == 0 {
            return;
        }
        if self.sq[e as usize] != make_piece(us, KING) || self.attacked(e, us ^ 1) {
            return;
        }
        let rook = make_piece(us, ROOK);
        if self.castle & rk != 0
            && self.sq[e as usize + 3] == rook
            && self.sq[e as usize + 1] == EMPTY
            && self.sq[e as usize + 2] == EMPTY
            && !self.attacked(e + 1, us ^ 1)
        {
            push(out, n, mk(e, e + 2, 0));
        }
        if self.castle & rq != 0
            && self.sq[e as usize - 4] == rook
            && self.sq[e as usize - 1] == EMPTY
            && self.sq[e as usize - 2] == EMPTY
            && self.sq[e as usize - 3] == EMPTY
            && !self.attacked(e - 1, us ^ 1)
        {
            push(out, n, mk(e, e - 2, 0));
        }
    }

    pub fn legal_moves(&mut self, out: &mut [Move]) -> usize {
        let mut tmp = [NO_MOVE; 256];
        let n = self.gen(&mut tmp, false);
        let mut k = 0;
        for i in 0..n {
            if self.make(tmp[i]) {
                self.unmake();
                push(out, &mut k, tmp[i]);
            }
        }
        k
    }

    pub fn is_legal(&mut self, m: Move) -> bool {
        let mut tmp = [NO_MOVE; 256];
        let n = self.legal_moves(&mut tmp);
        tmp[..n].contains(&m)
    }

    pub fn perft(&mut self, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        let mut buf = [NO_MOVE; 256];
        let n = self.gen(&mut buf, false);
        let mut total = 0u64;
        for i in 0..n {
            if self.make(buf[i]) {
                total += if depth == 1 { 1 } else { self.perft(depth - 1) };
                self.unmake();
            }
        }
        total
    }
}
