use crate::board::*;


pub const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";


const PIECE_CHARS: &[u8; 7] = b".PNBRQK";


fn piece_from_char(c: u8) -> Option<u8> {
    let color = if c.is_ascii_uppercase() { WHITE } else { BLACK };
    let k = match c.to_ascii_uppercase() {
        b'P' => PAWN,
        b'N' => KNIGHT,
        b'B' => BISHOP,
        b'R' => ROOK,
        b'Q' => QUEEN,
        b'K' => KING,
        _ => return None,
    };
    Some(make_piece(color, k))
}


pub fn square_from_bytes(b: &[u8]) -> Option<u8> {
    if b.len() < 2 {
        return None;
    }
    let f = b[0].wrapping_sub(b'a');
    let r = b[1].wrapping_sub(b'1');
    if f < 8 && r < 8 {
        Some(r * 16 + f)
    } else {
        None
    }
}


pub struct Writer<'a> {
    pub buf: &'a mut [u8],
    pub n: usize,
}

impl<'a> Writer<'a> {
    pub fn new(buf: &'a mut [u8]) -> Writer<'a> {
        Writer { buf, n: 0 }
    }

    pub fn byte(&mut self, c: u8) {
        if self.n < self.buf.len() {
            self.buf[self.n] = c;
            self.n += 1;
        }
    }

    pub fn number(&mut self, mut v: u32) {
        let mut tmp = [0u8; 10];
        let mut i = 0;
        if v == 0 {
            self.byte(b'0');
            return;
        }
        while v > 0 && i < 10 {
            tmp[i] = b'0' + (v % 10) as u8;
            v /= 10;
            i += 1;
        }
        while i > 0 {
            i -= 1;
            self.byte(tmp[i]);
        }
    }

    pub fn square(&mut self, s: u8) {
        self.byte(b'a' + (s & 7));
        self.byte(b'1' + ((s >> 4) & 7));
    }
}


impl Board {
    pub fn set_fen(&mut self, fen: &str) -> bool {
        self.clear();
        let mut parts = fen.split(' ').filter(|p| !p.is_empty());
        let placement = match parts.next() {
            Some(p) => p,
            None => return false,
        };
        let mut r: i32 = 7;
        let mut f: i32 = 0;
        for c in placement.bytes() {
            if c == b'/' {
                r -= 1;
                f = 0;
                continue;
            }
            if r < 0 {
                return false;
            }
            if c.is_ascii_digit() {
                f += (c - b'0') as i32;
                continue;
            }
            match piece_from_char(c) {
                Some(p) if f < 8 => {
                    self.put((r * 16 + f) as u8, p);
                    f += 1;
                }
                _ => return false,
            }
        }
        let mut kings = [0u8; 2];
        for r in 0..8u8 {
            for f in 0..8u8 {
                let p = self.sq[(r * 16 + f) as usize];
                if kind(p) == KING {
                    kings[color_of(p) as usize] += 1;
                }
            }
        }
        if kings != [1, 1] {
            return false;
        }
        self.side = match parts.next() {
            Some("w") => WHITE,
            Some("b") => BLACK,
            _ => return false,
        };
        if let Some(c) = parts.next() {
            for ch in c.bytes() {
                self.castle |= match ch {
                    b'K' => CASTLE_WK,
                    b'Q' => CASTLE_WQ,
                    b'k' => CASTLE_BK,
                    b'q' => CASTLE_BQ,
                    _ => 0,
                };
            }
        }
        if let Some(e) = parts.next() {
            if let Some(s) = square_from_bytes(e.as_bytes()) {
                let ok = if self.side == WHITE {
                    s >> 4 == 5 && self.sq[s as usize - 16] == make_piece(BLACK, PAWN)
                } else {
                    s >> 4 == 2 && self.sq[s as usize + 16] == make_piece(WHITE, PAWN)
                };
                if ok {
                    self.ep = s;
                }
            }
        }
        if let Some(h) = parts.next() {
            self.half = h.parse::<u32>().unwrap_or(0).min(250) as u8;
        }
        if let Some(fm) = parts.next() {
            self.full = fm.parse::<u32>().unwrap_or(1).clamp(1, 9999) as u16;
        }
        self.finish_setup();
        let them = self.side ^ 1;
        !self.attacked(self.king[them as usize], self.side)
    }

    pub fn write_fen(&self, buf: &mut [u8]) -> usize {
        let mut w = Writer::new(buf);
        for r in (0..8u8).rev() {
            let mut empty = 0;
            for f in 0..8u8 {
                let p = self.sq[(r * 16 + f) as usize];
                if p == EMPTY {
                    empty += 1;
                    continue;
                }
                if empty > 0 {
                    w.number(empty);
                    empty = 0;
                }
                let c = PIECE_CHARS[kind(p) as usize % 7];
                w.byte(if color_of(p) == WHITE { c } else { c.to_ascii_lowercase() });
            }
            if empty > 0 {
                w.number(empty);
            }
            if r > 0 {
                w.byte(b'/');
            }
        }
        w.byte(b' ');
        w.byte(if self.side == WHITE { b'w' } else { b'b' });
        w.byte(b' ');
        if self.castle == 0 {
            w.byte(b'-');
        } else {
            for (bit, ch) in [(CASTLE_WK, b'K'), (CASTLE_WQ, b'Q'), (CASTLE_BK, b'k'), (CASTLE_BQ, b'q')] {
                if self.castle & bit != 0 {
                    w.byte(ch);
                }
            }
        }
        w.byte(b' ');
        if self.ep == NO_EP {
            w.byte(b'-');
        } else {
            w.square(self.ep);
        }
        w.byte(b' ');
        w.number(self.half as u32);
        w.byte(b' ');
        w.number(self.full as u32);
        w.n
    }

    pub fn start(&mut self) {
        self.set_fen(START_FEN);
    }

    pub fn set_spec(&mut self, spec: &str) -> bool {
        let spec = spec.trim();
        if let Some(rest) = spec.strip_prefix("startpos") {
            self.start();
            for u in rest.split(' ').filter(|x| !x.is_empty()) {
                match self.parse_uci(u) {
                    Some(m) if self.make(m) => {}
                    _ => return false,
                }
            }
            true
        } else {
            self.set_fen(spec)
        }
    }
    pub fn write_uci(&self, m: Move, buf: &mut [u8]) -> usize {
        let mut w = Writer::new(buf);
        w.square(mv_from(m));
        w.square(mv_to(m));
        let p = self.sq[mv_from(m) as usize & 127];
        if kind(p) == PAWN && (mv_to(m) >> 4 == 0 || mv_to(m) >> 4 == 7) {
            w.byte(b"nbrq"[mv_promo(m) as usize & 3]);
        }
        w.n
    }

    pub fn parse_uci(&mut self, s: &str) -> Option<Move> {
        let b = s.as_bytes();
        let from = square_from_bytes(b)?;
        let to = square_from_bytes(b.get(2..)?)?;
        let promo = match b.get(4) {
            Some(b'n') => 0,
            Some(b'b') => 1,
            Some(b'r') => 2,
            _ => 3,
        };
        let mut list = [NO_MOVE; 256];
        let n = self.legal_moves(&mut list);
        for &m in &list[..n] {
            if mv_from(m) == from && mv_to(m) == to {
                let p = self.sq[from as usize];
                let is_promo = kind(p) == PAWN && (to >> 4 == 0 || to >> 4 == 7);
                if !is_promo || mv_promo(m) == promo {
                    return Some(m);
                }
            }
        }
        None
    }

    pub fn write_san(&mut self, m: Move, buf: &mut [u8]) -> usize {
        let from = mv_from(m);
        let to = mv_to(m);
        let p = self.sq[from as usize & 127];
        let k = kind(p);
        let target = self.sq[to as usize & 127];
        let mut w = Writer::new(buf);
        let diff = to as i32 - from as i32;
        if k == KING && (diff == 2 || diff == -2) {
            let text: &[u8] = if diff == 2 { b"O-O" } else { b"O-O-O" };
            for &c in text {
                w.byte(c);
            }
        } else {
            let capture = target != EMPTY || (k == PAWN && (from ^ to) & 15 != 0);
            if k == PAWN {
                if capture {
                    w.byte(b'a' + (from & 7));
                }
            } else {
                w.byte(PIECE_CHARS[k as usize % 7]);
                let mut list = [NO_MOVE; 256];
                let n = self.legal_moves(&mut list);
                let mut same = false;
                let mut same_file = false;
                let mut same_rank = false;
                for &o in &list[..n] {
                    let of = mv_from(o);
                    if o != m && mv_to(o) == to && of != from && self.sq[of as usize & 127] == p {
                        same = true;
                        same_file |= of & 7 == from & 7;
                        same_rank |= of >> 4 == from >> 4;
                    }
                }
                if same {
                    if !same_file {
                        w.byte(b'a' + (from & 7));
                    } else if !same_rank {
                        w.byte(b'1' + (from >> 4));
                    } else {
                        w.byte(b'a' + (from & 7));
                        w.byte(b'1' + (from >> 4));
                    }
                }
            }
            if capture {
                w.byte(b'x');
            }
            w.square(to);
            if k == PAWN && (to >> 4 == 0 || to >> 4 == 7) {
                w.byte(b'=');
                w.byte(b"NBRQ"[mv_promo(m) as usize & 3]);
            }
        }
        if self.make(m) {
            if self.in_check() {
                let mut list = [NO_MOVE; 256];
                let n = self.legal_moves(&mut list);
                w.byte(if n == 0 { b'#' } else { b'+' });
            }
            self.unmake();
        }
        w.n
    }
}
