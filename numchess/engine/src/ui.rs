use crate::board::*;
use crate::bots::{pick_move, LEVELS};
use crate::notation::Writer;
use crate::search::Searcher;


mod acad;


pub trait Gfx {
    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, c: u16);
    fn blit(&mut self, x: u16, y: u16, w: u16, h: u16, px: &[u16]);
    fn text(&mut self, x: u16, y: u16, s: &[u8], fg: u16, bg: u16, large: bool);
}


#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    Ok,
    Back,
    Exe,
    None,
}


pub trait Sys {
    fn millis(&mut self) -> u64;
    fn random(&mut self) -> u32;
    fn key(&mut self, timeout_ms: u32) -> Key;
}


pub const fn rgb(r: u32, g: u32, b: u32) -> u16 {
    (((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)) as u16
}

const LIGHT: u16 = rgb(240, 217, 181);
const DARK: u16 = rgb(181, 136, 99);
const LAST_LIGHT: u16 = rgb(205, 210, 106);
const LAST_DARK: u16 = rgb(170, 162, 58);
const SEL_COLOR: u16 = rgb(110, 170, 90);
const CHECK_COLOR: u16 = rgb(214, 70, 60);
const DOT: u16 = rgb(70, 120, 70);
const CURSOR: u16 = rgb(40, 110, 220);
const PANEL: u16 = rgb(36, 34, 32);
const INK: u16 = rgb(238, 238, 238);
const DIM: u16 = rgb(150, 150, 150);
const ACCENT: u16 = rgb(255, 200, 60);
const WHITE_FILL: u16 = rgb(255, 255, 255);
const WHITE_EDGE: u16 = rgb(25, 25, 25);
const BLACK_FILL: u16 = rgb(45, 45, 48);
const BLACK_EDGE: u16 = rgb(235, 235, 235);

const SQ: u16 = 28;
const BX: u16 = 4;
const BY: u16 = 8;


enum Prim {
    Poly(&'static [(i32, i32)]),
    Circle(i32, i32, i32),
}


const BASE: Prim = Prim::Poly(&[(11, 38), (37, 38), (37, 44), (11, 44)]);

const PAWN_S: [Prim; 3] = [
    Prim::Circle(24, 14, 8),
    Prim::Poly(&[(18, 22), (30, 22), (34, 38), (14, 38)]),
    BASE,
];

const ROOK_S: [Prim; 1] = [Prim::Poly(&[
    (10, 6), (18, 6), (18, 12), (21, 12), (21, 6), (27, 6), (27, 12), (30, 12), (30, 6), (38, 6),
    (38, 18), (34, 22), (34, 38), (38, 40), (38, 44), (10, 44), (10, 40), (14, 38), (14, 22), (10, 18),
])];

const BISHOP_S: [Prim; 4] = [
    Prim::Circle(24, 6, 3),
    Prim::Poly(&[(24, 8), (31, 15), (32, 23), (28, 28), (20, 28), (16, 23), (17, 15)]),
    Prim::Poly(&[(18, 27), (30, 27), (35, 38), (13, 38)]),
    BASE,
];

const KNIGHT_S: [Prim; 1] = [Prim::Poly(&[
    (12, 44), (12, 38), (15, 31), (19, 25), (14, 23), (8, 28), (5, 25), (10, 17), (15, 9), (17, 4),
    (22, 7), (27, 5), (31, 11), (37, 21), (38, 33), (37, 44),
])];

const QUEEN_S: [Prim; 7] = [
    Prim::Circle(8, 8, 3),
    Prim::Circle(16, 6, 3),
    Prim::Circle(24, 5, 3),
    Prim::Circle(32, 6, 3),
    Prim::Circle(40, 8, 3),
    Prim::Poly(&[
        (7, 10), (14, 26), (16, 10), (22, 26), (24, 8), (26, 26), (32, 10), (34, 26), (41, 10), (36, 38), (12, 38),
    ]),
    BASE,
];

const KING_S: [Prim; 3] = [
    Prim::Poly(&[
        (21, 1), (27, 1), (27, 5), (32, 5), (32, 10), (27, 10), (27, 15), (21, 15), (21, 10), (16, 10), (16, 5), (21, 5),
    ]),
    Prim::Poly(&[(14, 15), (34, 15), (40, 24), (36, 38), (12, 38), (8, 24)]),
    BASE,
];


fn inside(p: &Prim, px: i32, py: i32) -> bool {
    match p {
        Prim::Circle(cx, cy, r) => {
            let dx = px - cx * 10;
            let dy = py - cy * 10;
            dx * dx + dy * dy <= r * r * 100
        }
        Prim::Poly(pts) => {
            let mut hit = false;
            let n = pts.len();
            for i in 0..n {
                let (x1, y1) = (pts[i].0 * 10, pts[i].1 * 10);
                let (x2, y2) = (pts[(i + 1) % n].0 * 10, pts[(i + 1) % n].1 * 10);
                if (y1 > py) != (y2 > py) {
                    let xi = x1 + (py - y1) * (x2 - x1) / (y2 - y1);
                    if px < xi {
                        hit = !hit;
                    }
                }
            }
            hit
        }
    }
}

fn shape_of(k: u8) -> &'static [Prim] {
    match k {
        PAWN => &PAWN_S,
        ROOK => &ROOK_S,
        BISHOP => &BISHOP_S,
        KNIGHT => &KNIGHT_S,
        QUEEN => &QUEEN_S,
        _ => &KING_S,
    }
}


pub struct Sprites {
    big: [[u8; 24 * 24]; 6],
    small: [[u8; 20 * 20]; 6],
}

fn raster(k: u8, size: usize, out: &mut [u8]) {
    let shape = shape_of(k);
    let mut solid = [false; 24 * 24];
    for y in 0..size {
        for x in 0..size {
            let px = (2 * x as i32 + 1) * 240 / size as i32;
            let py = (2 * y as i32 + 1) * 240 / size as i32;
            solid[y * size + x] = shape.iter().any(|p| inside(p, px, py));
        }
    }
    for y in 0..size {
        for x in 0..size {
            if !solid[y * size + x] {
                continue;
            }
            let edge = x == 0
                || y == 0
                || x == size - 1
                || y == size - 1
                || !solid[y * size + x - 1]
                || !solid[y * size + x + 1]
                || !solid[(y - 1) * size + x]
                || !solid[(y + 1) * size + x];
            out[y * size + x] = if edge { 2 } else { 1 };
        }
    }
}

impl Sprites {
    pub const fn new() -> Sprites {
        Sprites { big: [[0; 24 * 24]; 6], small: [[0; 20 * 20]; 6] }
    }

    pub fn build(&mut self) {
        for k in 1..=6u8 {
            raster(k, 24, &mut self.big[k as usize - 1]);
            raster(k, 20, &mut self.small[k as usize - 1]);
        }
    }

    pub fn paint(&self, buf: &mut [u16], n: usize, piece: u8) {
        let k = kind(piece);
        if k == 0 || k > 6 {
            return;
        }
        let (fill, edge) = if color_of(piece) == WHITE {
            (WHITE_FILL, WHITE_EDGE)
        } else {
            (BLACK_FILL, BLACK_EDGE)
        };
        let (m, size): (&[u8], usize) = if n >= 24 {
            (&self.big[k as usize - 1], 24)
        } else {
            (&self.small[k as usize - 1], 20)
        };
        let off = n.saturating_sub(size) / 2;
        for y in 0..size {
            for x in 0..size {
                let v = m[y * size + x];
                if v != 0 {
                    let i = (off + y) * n + off + x;
                    if i < buf.len() {
                        buf[i] = if v == 2 { edge } else { fill };
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Title,
    PickBot,
    PickSide,
    Play,
    Promote,
    Pause,
    Over,
    AcLevels,
    AcLessons,
    AcStep,
    AcBilan,
    Quit,
}


pub const BOT_NAMES: [&str; 19] = [
    "Pion perdu",
    "Apprenti",
    "Curieux",
    "Novice",
    "Amateur",
    "Cafe du coin",
    "Club junior",
    "Club local",
    "Tournoi",
    "Regional",
    "Candidat",
    "Expert",
    "Maitre club",
    "Maitre ligue",
    "Maitre",
    "Maitre FIDE",
    "Maitre Intl",
    "Grand Maitre",
    "Super GM",
];


const PAUSE_ITEMS: [&str; 4] = ["Reprendre", "Annuler coup", "Abandonner", "Quitter"];


pub struct Game {
    pub b: Board,
    pub s: Searcher,
    spr: Sprites,
    pub scr: Screen,
    menu: u8,
    level: u8,
    side_pick: u8,
    human: u8,
    cx: u8,
    cy: u8,
    sel: u8,
    targets: [bool; 128],
    last: Move,
    bx: u16,
    by: u16,
    cell: u16,
    ac: acad::AcState,
    promo_to: u8,
    promo_from: u8,
    promo_pick: u8,
    over: Status,
    resigned: bool,
    start_len: usize,
    thinking: bool,
    dirty: bool,
}


impl Game {
    pub const fn new() -> Game {
        Game {
            b: Board::new(),
            s: Searcher::new(),
            spr: Sprites::new(),
            scr: Screen::Title,
            menu: 0,
            level: 0,
            side_pick: 0,
            human: WHITE,
            cx: 0,
            cy: 0,
            sel: 0,
            targets: [false; 128],
            last: NO_MOVE,
            bx: 0,
            by: 0,
            cell: 0,
            ac: acad::AcState::new(),
            promo_to: 0,
            promo_from: 0,
            promo_pick: 0,
            over: Status::Playing,
            resigned: false,
            start_len: 0,
            thinking: false,
            dirty: false,
        }
    }

    pub fn init(&mut self, seed: u32) {
        self.spr.build();
        self.sel = 0xFF;
        self.level = 6;
        self.cx = 4;
        self.cy = 6;
        self.s.seed(seed);
        self.play_layout();
        self.b.start();
        self.scr = Screen::Title;
        self.dirty = true;
    }

    fn square_at(&self, col: u8, row: u8) -> u8 {
        if self.human == WHITE {
            (7 - row) * 16 + col
        } else {
            row * 16 + (7 - col)
        }
    }

    pub fn cursor(&self) -> (u8, u8) {
        (self.cx, self.cy)
    }

    pub fn cell_of(&self, s: u8) -> (u8, u8) {
        let f = s & 7;
        let r = (s >> 4) & 7;
        if self.human == WHITE {
            (f, 7 - r)
        } else {
            (7 - f, r)
        }
    }

    pub fn academy_score(&self) -> (u8, u8) {
        (self.ac.right, self.ac.total)
    }

    pub fn academy_progress(&self) -> u32 {
        self.ac.done.iter().map(|b| b.count_ones()).sum()
    }

    fn play_layout(&mut self) {
        self.bx = BX;
        self.by = BY;
        self.cell = SQ;
    }

    fn cursor_on(&self) -> bool {
        self.scr == Screen::Play || (self.scr == Screen::AcStep && self.ac_cursor_on())
    }

    fn draw_square<G: Gfx>(&self, g: &mut G, col: u8, row: u8) {
        let s = self.square_at(col, row);
        let n = self.cell as usize;
        let light = ((s >> 4) + (s & 7)) & 1 == 1;
        let mut c = if light { LIGHT } else { DARK };
        if self.last != NO_MOVE && (s == mv_from(self.last) || s == mv_to(self.last)) {
            c = if light { LAST_LIGHT } else { LAST_DARK };
        }
        if s == self.sel {
            c = SEL_COLOR;
        }
        let p = self.b.sq[s as usize & 127];
        if kind(p) == KING && color_of(p) == self.b.side && self.b.in_check() {
            c = CHECK_COLOR;
        }
        let mut full = [c; (SQ * SQ) as usize];
        let buf = &mut full[..n * n];
        self.spr.paint(buf, n, p);
        if self.targets[s as usize & 127] {
            if p == EMPTY {
                let d = n / 5;
                let o = (n - d) / 2;
                for y in o..o + d {
                    for x in o..o + d {
                        buf[y * n + x] = DOT;
                    }
                }
            } else {
                for i in 0..n {
                    buf[i] = CHECK_COLOR;
                    buf[(n - 1) * n + i] = CHECK_COLOR;
                    buf[i * n] = CHECK_COLOR;
                    buf[i * n + n - 1] = CHECK_COLOR;
                }
            }
        }
        if self.cursor_on() && col == self.cx && row == self.cy {
            for i in 0..n {
                for t in 0..2 {
                    buf[t * n + i] = CURSOR;
                    buf[(n - 1 - t) * n + i] = CURSOR;
                    buf[i * n + t] = CURSOR;
                    buf[i * n + n - 1 - t] = CURSOR;
                }
            }
        }
        g.blit(self.bx + col as u16 * self.cell, self.by + row as u16 * self.cell, self.cell, self.cell, buf);
    }

    fn draw_board<G: Gfx>(&self, g: &mut G) {
        for row in 0..8 {
            for col in 0..8 {
                self.draw_square(g, col, row);
            }
        }
    }
    fn line<G: Gfx>(&self, g: &mut G, y: u16, s: &[u8], fg: u16) {
        g.text(238, y, s, fg, PANEL, false);
    }

    fn draw_panel<G: Gfx>(&self, g: &mut G, think: bool) {
        g.fill(232, 0, 88, 240, PANEL);
        let mut buf = [0u8; 24];
        let lv = &LEVELS[self.level as usize];
        let mut w = Writer::new(&mut buf);
        w.number(lv.elo as u32);
        w.byte(b' ');
        for &c in b"Elo" {
            w.byte(c);
        }
        let n = w.n;
        g.text(238, 8, &buf[..n], ACCENT, PANEL, false);
        let name = BOT_NAMES[self.level as usize].as_bytes();
        let cut = name.len().min(12);
        self.line(g, 26, &name[..cut], DIM);
        let who: &[u8] = if self.b.side == self.human { b"A vous" } else { b"Bot joue" };
        self.line(g, 60, who, INK);
        if think {
            self.line(g, 80, b"Reflexion", ACCENT);
            self.line(g, 98, b"Back: stop", DIM);
        } else if self.b.in_check() && self.over == Status::Playing {
            self.line(g, 80, b"Echec", CHECK_COLOR);
        }
        let mut cb = [0u8; 4];
        let s = self.square_at(self.cx, self.cy);
        let mut w = Writer::new(&mut cb);
        w.square(s);
        let n = w.n;
        self.line(g, 150, &cb[..n], INK);
        if self.last != NO_MOVE {
            let mut lb = [0u8; 12];
            let mut w = Writer::new(&mut lb);
            w.square(mv_from(self.last));
            w.byte(b'-');
            w.square(mv_to(self.last));
            let n = w.n;
            self.line(g, 172, b"Dernier", DIM);
            self.line(g, 190, &lb[..n], INK);
        }
        self.line(g, 214, b"Back: menu", DIM);
    }

    fn draw_play<G: Gfx>(&self, g: &mut G, think: bool) {
        g.fill(0, 0, 232, 240, PANEL);
        self.draw_board(g);
        self.draw_panel(g, think);
    }

    fn center<G: Gfx>(&self, g: &mut G, y: u16, s: &[u8], fg: u16, large: bool) {
        let cw: u16 = if large { 10 } else { 7 };
        let w = s.len() as u16 * cw;
        let x = 160u16.saturating_sub(w / 2);
        g.text(x, y, s, fg, PANEL, large);
    }

    fn draw_menu<G: Gfx>(&self, g: &mut G, title: &[u8], items: &[&str], sel: u8) {
        g.fill(0, 0, 320, 240, PANEL);
        self.center(g, 24, title, ACCENT, true);
        for (i, it) in items.iter().enumerate() {
            let on = i as u8 == sel;
            let y = 80 + i as u16 * 28;
            let mut buf = [0u8; 28];
            let mut w = Writer::new(&mut buf);
            if on {
                w.byte(b'>');
                w.byte(b' ');
            }
            for &c in it.as_bytes() {
                w.byte(c);
            }
            let n = w.n;
            self.center(g, y, &buf[..n], if on { INK } else { DIM }, false);
        }
    }

    fn draw_pick_bot<G: Gfx>(&self, g: &mut G) {
        g.fill(0, 0, 320, 240, PANEL);
        self.center(g, 20, b"Choisir un adversaire", ACCENT, false);
        let lv = &LEVELS[self.level as usize];
        let mut buf = [0u8; 12];
        let mut w = Writer::new(&mut buf);
        w.number(lv.elo as u32);
        let n = w.n;
        self.center(g, 70, &buf[..n], INK, true);
        self.center(g, 100, b"Elo", DIM, false);
        self.center(g, 130, BOT_NAMES[self.level as usize].as_bytes(), INK, true);
        let mut bar = [0u8; 40];
        let mut w = Writer::new(&mut bar);
        for i in 0..LEVELS.len() {
            w.byte(if i as u8 == self.level { b'#' } else { b'.' });
        }
        let n = w.n;
        self.center(g, 175, &bar[..n], ACCENT, false);
        self.center(g, 205, b"Gauche/Droite: niveau  OK: choisir", DIM, false);
    }

    fn draw_side<G: Gfx>(&self, g: &mut G) {
        let items = ["Blancs", "Noirs", "Au hasard"];
        self.draw_menu(g, b"Votre camp", &items, self.side_pick);
    }

    fn draw_promote<G: Gfx>(&self, g: &mut G) {
        g.fill(232, 0, 88, 240, PANEL);
        self.line(g, 20, b"Promotion", ACCENT);
        let names: [&[u8]; 4] = [b"Dame", b"Tour", b"Fou", b"Cavalier"];
        for (i, n) in names.iter().enumerate() {
            let on = i as u8 == self.promo_pick;
            self.line(g, 50 + i as u16 * 22, n, if on { INK } else { DIM });
            if on {
                g.text(238, 50 + i as u16 * 22, b">", ACCENT, PANEL, false);
            }
        }
    }

    fn draw_over<G: Gfx>(&self, g: &mut G) {
        g.fill(232, 0, 88, 240, PANEL);
        let (msg, why): (&[u8], &[u8]) = if self.resigned {
            (b"Abandon", b"")
        } else {
            match self.over {
                Status::Checkmate => {
                    if self.b.side == self.human {
                        (b"Vous perdez", b"Echec et mat")
                    } else {
                        (b"Vous gagnez", b"Echec et mat")
                    }
                }
                Status::Stalemate => (b"Nulle", b"Pat"),
                Status::DrawRepetition => (b"Nulle", b"Repetition"),
                Status::DrawFifty => (b"Nulle", b"50 coups"),
                Status::DrawMaterial => (b"Nulle", b"Materiel"),
                _ => (b"Nulle", b"Longueur"),
            }
        };
        self.line(g, 20, b"Fin", ACCENT);
        self.line(g, 44, msg, INK);
        self.line(g, 64, why, DIM);
        self.line(g, 120, b"OK: menu", DIM);
    }

    fn redraw<G: Gfx>(&mut self, g: &mut G) {
        match self.scr {
            Screen::Title => {
                let items = ["Jouer contre un bot", "Academy"];
                self.draw_menu(g, b"NumChess", &items, self.menu.min(1));
            }
            Screen::PickBot => self.draw_pick_bot(g),
            Screen::PickSide => self.draw_side(g),
            Screen::Play => self.draw_play(g, self.thinking),
            Screen::Promote => {
                self.draw_board(g);
                self.draw_promote(g);
            }
            Screen::Pause => {
                self.draw_board(g);
                g.fill(232, 0, 88, 240, PANEL);
                for (i, it) in PAUSE_ITEMS.iter().enumerate() {
                    let on = i as u8 == self.menu;
                    g.text(238, 20 + i as u16 * 36, it.as_bytes(), if on { INK } else { DIM }, PANEL, false);
                    if on {
                        g.text(238, 36 + i as u16 * 36, b"<<", ACCENT, PANEL, false);
                    }
                }
            }
            Screen::Over => {
                self.draw_board(g);
                self.draw_over(g);
            }
            Screen::AcLevels | Screen::AcLessons | Screen::AcStep | Screen::AcBilan => self.ac_draw(g),
            Screen::Quit => {}
        }
        self.dirty = false;
    }

    fn begin_game(&mut self, sys: &mut impl Sys) {
        self.human = match self.side_pick {
            0 => WHITE,
            1 => BLACK,
            _ => (sys.random() & 1) as u8,
        };
        self.b.start();
        self.s.reset();
        self.last = NO_MOVE;
        self.sel = 0xFF;
        self.targets = [false; 128];
        self.over = Status::Playing;
        self.resigned = false;
        self.start_len = self.b.len;
        self.cx = 4;
        self.cy = if self.human == WHITE { 6 } else { 1 };
        self.thinking = false;
        self.play_layout();
        self.scr = Screen::Play;
        self.dirty = true;
    }

    fn after_move(&mut self) {
        self.sel = 0xFF;
        self.targets = [false; 128];
        self.over = self.b.status();
        if self.over != Status::Playing {
            self.scr = Screen::Over;
        }
        self.dirty = true;
    }

    fn select(&mut self, s: u8) {
        self.sel = s;
        self.targets = [false; 128];
        let mut list = [NO_MOVE; 256];
        let n = self.b.legal_moves(&mut list);
        for &m in &list[..n] {
            if mv_from(m) == s {
                self.targets[mv_to(m) as usize & 127] = true;
            }
        }
        self.dirty = true;
    }

    fn try_move(&mut self, to: u8) {
        let from = self.sel;
        let p = self.b.sq[from as usize & 127];
        if kind(p) == PAWN && (to >> 4 == 0 || to >> 4 == 7) {
            let m = mk(from, to, 3);
            if self.b.is_legal(m) {
                self.promo_from = from;
                self.promo_to = to;
                self.promo_pick = 0;
                self.scr = Screen::Promote;
                self.dirty = true;
            }
            return;
        }
        let m = mk(from, to, 0);
        if self.b.is_legal(m) && self.b.make(m) {
            self.last = m;
            self.after_move();
        }
    }

    fn bot_turn<G: Gfx, S: Sys>(&mut self, g: &mut G, sys: &mut S) {
        self.thinking = true;
        self.draw_play(g, true);
        let lv = LEVELS[self.level as usize];
        let deadline = sys.millis() + lv.ms as u64;
        let m = pick_move(&mut self.s, &mut self.b, &lv, deadline);
        self.thinking = false;
        if m == NO_MOVE || !self.b.make(m) {
            self.over = self.b.status();
            self.scr = Screen::Over;
            self.dirty = true;
            return;
        }
        self.last = m;
        self.after_move();
    }

    pub fn step<G: Gfx, S: Sys>(&mut self, g: &mut G, sys: &mut S) -> bool {
        if self.dirty {
            self.redraw(g);
        }
        if self.scr == Screen::Quit {
            return false;
        }
        if self.scr == Screen::Play && self.b.side != self.human {
            self.bot_turn(g, sys);
            return true;
        }
        let k = sys.key(200);
        if k == Key::None {
            return true;
        }
        self.handle(k, sys);
        true
    }

    fn handle(&mut self, k: Key, sys: &mut impl Sys) {
        match self.scr {
            Screen::Title => {
                match k {
                    Key::Up | Key::Down => self.menu = 1 - self.menu.min(1),
                    Key::Ok | Key::Exe => {
                        if self.menu.min(1) == 0 {
                            self.scr = Screen::PickBot;
                        } else {
                            self.ac_enter();
                        }
                    }
                    Key::Back => self.scr = Screen::Quit,
                    _ => {}
                }
                self.dirty = true;
            }
            Screen::AcLevels | Screen::AcLessons | Screen::AcStep | Screen::AcBilan => self.ac_handle(k, sys),
            Screen::PickBot => {
                let n = LEVELS.len() as u8;
                match k {
                    Key::Left | Key::Down => self.level = if self.level == 0 { n - 1 } else { self.level - 1 },
                    Key::Right | Key::Up => self.level = (self.level + 1) % n,
                    Key::Ok | Key::Exe => self.scr = Screen::PickSide,
                    Key::Back => self.scr = Screen::Title,
                    _ => {}
                }
                self.dirty = true;
            }
            Screen::PickSide => {
                match k {
                    Key::Up => self.side_pick = (self.side_pick + 2) % 3,
                    Key::Down => self.side_pick = (self.side_pick + 1) % 3,
                    Key::Ok | Key::Exe => {
                        self.begin_game(sys);
                        return;
                    }
                    Key::Back => self.scr = Screen::PickBot,
                    _ => {}
                }
                self.dirty = true;
            }
            Screen::Play => self.handle_play(k),
            Screen::Promote => {
                match k {
                    Key::Up | Key::Left => self.promo_pick = (self.promo_pick + 3) % 4,
                    Key::Down | Key::Right => self.promo_pick = (self.promo_pick + 1) % 4,
                    Key::Ok | Key::Exe => {
                        let code = [3u8, 2, 1, 0][self.promo_pick as usize & 3];
                        let m = mk(self.promo_from, self.promo_to, code);
                        self.scr = Screen::Play;
                        if self.b.is_legal(m) && self.b.make(m) {
                            self.last = m;
                            self.after_move();
                        }
                    }
                    Key::Back => {
                        self.scr = Screen::Play;
                    }
                    _ => {}
                }
                self.dirty = true;
            }
            Screen::Pause => {
                match k {
                    Key::Up => self.menu = (self.menu + 3) % 4,
                    Key::Down => self.menu = (self.menu + 1) % 4,
                    Key::Back => self.scr = Screen::Play,
                    Key::Ok | Key::Exe => match self.menu {
                        0 => self.scr = Screen::Play,
                        1 => {
                            if self.b.len > self.start_len {
                                self.b.unmake();
                                if self.b.side != self.human && self.b.len > self.start_len {
                                    self.b.unmake();
                                }
                                self.last = if self.b.len > 0 { self.b.hist[self.b.len - 1].mv } else { NO_MOVE };
                                self.over = Status::Playing;
                            }
                            self.sel = 0xFF;
                            self.targets = [false; 128];
                            self.scr = Screen::Play;
                        }
                        2 => {
                            self.resigned = true;
                            self.scr = Screen::Over;
                        }
                        _ => self.scr = Screen::Title,
                    },
                    _ => {}
                }
                self.dirty = true;
            }
            Screen::Over => {
                if k == Key::Ok || k == Key::Exe || k == Key::Back {
                    self.scr = Screen::Title;
                    self.dirty = true;
                }
            }
            Screen::Quit => {}
        }
    }

    fn handle_play(&mut self, k: Key) {
        let (ox, oy) = (self.cx, self.cy);
        match k {
            Key::Left => self.cx = self.cx.saturating_sub(1),
            Key::Right => self.cx = (self.cx + 1).min(7),
            Key::Up => self.cy = self.cy.saturating_sub(1),
            Key::Down => self.cy = (self.cy + 1).min(7),
            Key::Ok | Key::Exe => {
                let s = self.square_at(self.cx, self.cy);
                let p = self.b.sq[s as usize & 127];
                if self.sel != 0xFF && self.targets[s as usize & 127] {
                    self.try_move(s);
                } else if p != EMPTY && color_of(p) == self.human {
                    self.select(s);
                } else if self.sel != 0xFF {
                    self.sel = 0xFF;
                    self.targets = [false; 128];
                    self.dirty = true;
                }
                return;
            }
            Key::Back => {
                if self.sel != 0xFF {
                    self.sel = 0xFF;
                    self.targets = [false; 128];
                    self.dirty = true;
                } else {
                    self.menu = 0;
                    self.scr = Screen::Pause;
                    self.dirty = true;
                }
                return;
            }
            Key::None => return,
        }
        if (ox, oy) != (self.cx, self.cy) {
            self.dirty = true;
        }
    }

}
