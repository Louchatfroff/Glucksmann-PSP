use super::{rgb, Game, Gfx, Key, Screen, Sys, ACCENT, CHECK_COLOR, DIM, INK, PANEL};
use crate::academy::{self, wrap, Block};
use crate::board::*;
use crate::notation::{square_from_bytes, Writer};


const GOOD: u16 = rgb(110, 210, 120);
const PASS_PERCENT: u32 = 70;
const MAX_LINE: usize = 48;


pub struct AcState {
    pub level: u8,
    pub lesson: u8,
    pub step: u8,
    pub list: u8,
    pub scroll: u8,
    pub phase: u8,
    pub kind: u8,
    pub ply: u8,
    pub nline: u8,
    pub errors: u8,
    pub off: u8,
    pub base: u8,
    pub rev: bool,
    pub revq: [u16; 10],
    pub right: u8,
    pub total: u8,
    pub verdict: u8,
    pub pct: u8,
    pub answer_len: u8,
    pub done: [u8; 32],
    pub line: [Move; MAX_LINE],
    pub san: [[u8; 8]; MAX_LINE],
    pub san_len: [u8; MAX_LINE],
    pub answer: [u8; 10],
}


impl AcState {
    pub const fn new() -> AcState {
        AcState {
            level: 0,
            lesson: 0,
            step: 0,
            list: 0,
            scroll: 0,
            phase: 0,
            kind: 0,
            ply: 0,
            nline: 0,
            errors: 0,
            off: 0,
            base: 0,
            rev: false,
            revq: [0; 10],
            right: 0,
            total: 0,
            verdict: 0,
            pct: 0,
            answer_len: 0,
            done: [0; 32],
            line: [0; MAX_LINE],
            san: [[0; 8]; MAX_LINE],
            san_len: [0; MAX_LINE],
            answer: [0; 10],
        }
    }
}


impl Game {
    pub(super) fn ac_enter(&mut self) {
        self.scr = Screen::AcLevels;
        self.ac.rev = false;
        self.ac.list = 0;
        self.ac.kind = 0;
        self.dirty = true;
    }

    pub(super) fn ac_cursor_on(&self) -> bool {
        (self.ac.kind == 3 && self.ac.phase == 0) || (self.ac.kind == 2 && self.ac.phase == 1)
    }

    fn ac_layout(&mut self) {
        self.bx = 4;
        self.by = 28;
        self.cell = 20;
    }

    fn ac_is_done(&self, flat: usize) -> bool {
        (self.ac.done[(flat >> 3) & 31] >> (flat & 7)) & 1 == 1
    }

    fn ac_set_done(&mut self, flat: usize) {
        self.ac.done[(flat >> 3) & 31] |= 1 << (flat & 7);
    }

    fn ac_level_progress(&self, l: usize) -> (u32, u32) {
        let n = academy::lesson_count(l);
        let mut d = 0;
        for i in 0..n {
            if self.ac_is_done(academy::lesson_flat(l, i)) {
                d += 1;
            }
        }
        (d, n as u32)
    }

    fn ac_text<G: Gfx>(&self, g: &mut G, text: &str, x: u16, y: u16, width: usize, rows: usize, fg: u16) {
        let skip = self.ac.scroll as usize;
        let mut i = 0usize;
        wrap(text, width, |ln| {
            if i >= skip && i < skip + rows && !ln.is_empty() {
                g.text(x, y + (i - skip) as u16 * 14, ln, fg, PANEL, false);
            }
            i += 1;
        });
    }

    fn ac_footer<G: Gfx>(&self, g: &mut G, s: &[u8]) {
        g.text(6, 222, s, DIM, PANEL, false);
    }

    pub(super) fn ac_draw<G: Gfx>(&mut self, g: &mut G) {
        g.fill(0, 0, 320, 240, PANEL);
        match self.scr {
            Screen::AcLevels => self.ac_draw_levels(g),
            Screen::AcLessons => self.ac_draw_lessons(g),
            Screen::AcStep => self.ac_draw_step(g),
            _ => self.ac_draw_bilan(g),
        }
    }

    fn ac_row<G: Gfx>(&self, g: &mut G, y: u16, on: bool, mark: &[u8], num: u32, title: &str, tail: &[u8]) {
        let mut buf = [0u8; 48];
        let mut w = Writer::new(&mut buf);
        w.byte(if on { b'>' } else { b' ' });
        w.byte(b' ');
        for &c in mark {
            w.byte(c);
        }
        if num > 0 {
            w.number(num);
            w.byte(b'.');
            w.byte(b' ');
        }
        for &c in title.as_bytes().iter().take(30) {
            w.byte(c);
        }
        while w.n < 39 {
            w.byte(b' ');
        }
        for &c in tail {
            w.byte(c);
        }
        let len = w.n;
        g.text(6, y, &buf[..len], if on { INK } else { DIM }, PANEL, false);
    }

    fn ac_draw_levels<G: Gfx>(&self, g: &mut G) {
        g.text(10, 6, b"Academy", ACCENT, PANEL, true);
        let levels = academy::level_count();
        let n = levels + 1;
        let sel = self.ac.list as usize;
        let first = if sel >= 10 { sel - 9 } else { 0 };
        for k in first..n.min(first + 10) {
            if k == levels {
                self.ac_row(g, 32 + (k - first) as u16 * 18, k == sel, b"", 0, "Revision : 10 questions", b"");
                continue;
            }
            let (d, t) = self.ac_level_progress(k);
            let mut tail = [0u8; 10];
            let mut w = Writer::new(&mut tail);
            w.number(d);
            w.byte(b'/');
            w.number(t);
            let len = w.n;
            self.ac_row(g, 32 + (k - first) as u16 * 18, k == sel, b"", k as u32 + 1, academy::level_title(k), &tail[..len]);
        }
        self.ac_footer(g, b"Haut/Bas: niveau  OK: ouvrir  Back: menu");
    }

    fn ac_draw_lessons<G: Gfx>(&self, g: &mut G) {
        let l = self.ac.level as usize;
        let mut head = [0u8; 40];
        let mut w = Writer::new(&mut head);
        for &c in b"Niveau " {
            w.byte(c);
        }
        w.number(l as u32 + 1);
        let len = w.n;
        g.text(10, 6, &head[..len], ACCENT, PANEL, true);
        g.text(10, 28, academy::level_title(l).as_bytes(), DIM, PANEL, false);
        let n = academy::lesson_count(l);
        let sel = self.ac.list as usize;
        let first = if sel >= 9 { sel - 8 } else { 0 };
        for k in first..n.min(first + 9) {
            let done = self.ac_is_done(academy::lesson_flat(l, k));
            let mark: &[u8] = if done { b"[x] " } else { b"[ ] " };
            self.ac_row(g, 50 + (k - first) as u16 * 18, k == sel, mark, 0, academy::lesson_title(l, k), b"");
        }
        self.ac_footer(g, b"Haut/Bas: lecon  OK: ouvrir  Back: niveaux");
    }

    fn ac_view(&self) -> (&'static str, u16, usize, usize) {
        let st = match self.ac_block() {
            Some(x) => x,
            None => return ("", 28, 20, 10),
        };
        match self.ac.kind {
            0 => (st.body, 28, 42, 13),
            1 => (st.body, 28, 20, 12),
            2 => {
                let k = self.ac.ply as usize;
                if self.ac.phase == 0 && k > 0 {
                    (academy::line_moves(st.body).nth(k - 1).map(|x| x.1).unwrap_or(""), 48, 20, 10)
                } else if self.ac.phase == 1 && k > 0 && self.ac.verdict == 0 {
                    (academy::line_moves(st.body).nth(k - 1).map(|x| x.1).unwrap_or(""), 48, 20, 10)
                } else {
                    ("", 48, 20, 10)
                }
            }
            _ => {
                let (q, e) = academy::quiz_parts(st.body);
                if self.ac.phase == 0 {
                    (q, 28, 20, 12)
                } else {
                    (e, 62, 20, 10)
                }
            }
        }
    }

    fn ac_label(&self, k: usize, w: &mut Writer) {
        let t = k + self.ac.off as usize;
        w.number((t / 2 + 1) as u32);
        if t % 2 == 0 {
            w.byte(b'.');
            w.byte(b' ');
        } else {
            for &c in b"... " {
                w.byte(c);
            }
        }
        let n = self.ac.san_len[k.min(MAX_LINE - 1)] as usize;
        for &c in &self.ac.san[k.min(MAX_LINE - 1)][..n.min(8)] {
            w.byte(c);
        }
    }

    fn ac_draw_step<G: Gfx>(&self, g: &mut G) {
        let s = self.ac.step as usize;
        let mut bar = [0u8; 48];
        let mut w = Writer::new(&mut bar);
        for &c in self.ac_title().as_bytes().iter().take(34) {
            w.byte(c);
        }
        w.byte(b' ');
        w.number(s as u32 + 1);
        w.byte(b'/');
        w.number(self.ac_steps() as u32);
        let len = w.n;
        g.text(6, 6, &bar[..len], ACCENT, PANEL, false);
        let st = match self.ac_block() {
            Some(x) => x,
            None => return,
        };
        let (text, y, width, rows) = self.ac_view();
        match self.ac.kind {
            0 => {
                self.ac_text(g, text, 10, y, width, rows, INK);
                self.ac_footer(g, b"Haut/Bas: lire  Droite: suite  Back: liste");
            }
            1 => {
                self.draw_board(g);
                self.ac_text(g, text, 172, y, width, rows, INK);
                self.ac_footer(g, b"Haut/Bas: lire  Droite: suite  Back: liste");
            }
            2 => self.ac_draw_line(g, st, text, y, width, rows),
            _ => self.ac_draw_quiz(g, text, y, width, rows),
        }
    }

    fn ac_draw_line<G: Gfx>(&self, g: &mut G, _st: Block, text: &str, y: u16, width: usize, rows: usize) {
        self.draw_board(g);
        let k = self.ac.ply as usize;
        let mut head = [0u8; 24];
        let mut w = Writer::new(&mut head);
        match self.ac.phase {
            0 => {
                if k > 0 {
                    self.ac_label(k - 1, &mut w);
                } else {
                    for &c in b"Etude" {
                        w.byte(c);
                    }
                }
            }
            1 => {
                if self.ac.verdict >= 2 {
                    for &c in b"Non" {
                        w.byte(c);
                    }
                } else if k > 0 {
                    self.ac_label(k - 1, &mut w);
                } else {
                    for &c in b"A vous" {
                        w.byte(c);
                    }
                }
            }
            _ => {
                for &c in b"Ligne finie" {
                    w.byte(c);
                }
            }
        }
        let len = w.n;
        g.text(172, 28, &head[..len], ACCENT, PANEL, false);
        match self.ac.phase {
            0 => {
                if k == 0 {
                    self.ac_text(g, "Droite: jouer le premier coup de la ligne.", 172, y, width, rows, INK);
                } else {
                    self.ac_text(g, text, 172, y, width, rows, INK);
                }
                self.ac_footer(g, b"Droite: coup suivant  Gauche: precedent");
            }
            1 => {
                if self.ac.verdict == 2 {
                    self.ac_text(g, "Ce n'est pas le coup de la ligne. Essayez encore.", 172, y, width, rows, CHECK_COLOR);
                } else if self.ac.verdict == 3 {
                    let k = self.ac.ply as usize;
                    let mut hint = [0u8; 24];
                    let mut w = Writer::new(&mut hint);
                    for &c in b"Indice: " {
                        w.byte(c);
                    }
                    let n = self.ac.san_len[k.min(MAX_LINE - 1)] as usize;
                    for &c in &self.ac.san[k.min(MAX_LINE - 1)][..n.min(8)] {
                        w.byte(c);
                    }
                    let len = w.n;
                    g.text(172, y, &hint[..len], CHECK_COLOR, PANEL, false);
                } else if k == 0 {
                    self.ac_text(g, "Rejouez la ligne de memoire. Votre camp commence en bas.", 172, y, width, rows, INK);
                } else {
                    self.ac_text(g, text, 172, y, width, rows, INK);
                }
                self.ac_footer(g, b"Fleches: curseur  OK: jouer le coup");
            }
            _ => {
                let mut msg = [0u8; 40];
                let mut w = Writer::new(&mut msg);
                for &c in b"Erreurs: " {
                    w.byte(c);
                }
                w.number(self.ac.errors as u32);
                let len = w.n;
                g.text(172, y, &msg[..len], INK, PANEL, false);
                self.ac_text(g, "OK: suite. Gauche: rejouer la ligne.", 172, y + 24, width, rows, DIM);
                self.ac_footer(g, b"OK: suite  Gauche: recommencer");
            }
        }
    }

    fn ac_draw_quiz<G: Gfx>(&self, g: &mut G, text: &str, y: u16, width: usize, rows: usize) {
        self.draw_board(g);
        if self.ac.phase == 0 {
            self.ac_text(g, text, 172, y, width, rows, INK);
            self.ac_footer(g, b"Fleches: curseur  OK: jouer le coup");
        } else {
            if self.ac.verdict == 1 {
                g.text(172, 28, b"Correct", GOOD, PANEL, false);
            } else {
                g.text(172, 28, b"Pas ce coup", CHECK_COLOR, PANEL, false);
                let mut ans = [0u8; 24];
                let mut w = Writer::new(&mut ans);
                for &c in b"Reponse: " {
                    w.byte(c);
                }
                for &c in &self.ac.answer[..(self.ac.answer_len as usize).min(10)] {
                    w.byte(c);
                }
                let len = w.n;
                g.text(172, 44, &ans[..len], INK, PANEL, false);
            }
            self.ac_text(g, text, 172, y, width, rows, INK);
            self.ac_footer(g, b"Haut/Bas: lire  OK: suite  Back: liste");
        }
    }

    fn ac_draw_bilan<G: Gfx>(&self, g: &mut G) {
        let exam = academy::is_exam(self.ac_title());
        g.text(10, 10, self.ac_title().as_bytes(), ACCENT, PANEL, true);
        let mut y = 60;
        if self.ac.total > 0 {
            let mut buf = [0u8; 40];
            let mut w = Writer::new(&mut buf);
            for &c in b"Score: " {
                w.byte(c);
            }
            w.number(self.ac.right as u32);
            w.byte(b'/');
            w.number(self.ac.total as u32);
            for &c in b"  (" {
                w.byte(c);
            }
            w.number(self.ac.pct as u32);
            for &c in b"%)" {
                w.byte(c);
            }
            let len = w.n;
            g.text(10, y, &buf[..len], INK, PANEL, true);
            y += 36;
        }
        let ok = !exam || self.ac.pct as u32 >= PASS_PERCENT;
        let msg: &[u8] = if exam {
            if ok {
                b"Examen reussi"
            } else {
                b"A refaire : 70% requis"
            }
        } else if self.ac.total > 0 && (self.ac.pct as u32) < PASS_PERCENT {
            b"Lecon vue. A revoir plus tard."
        } else {
            b"Lecon terminee"
        };
        g.text(10, y, msg, if ok { GOOD } else { CHECK_COLOR }, PANEL, false);
        self.ac_footer(g, b"OK: retour a la liste");
    }

    pub(super) fn ac_handle<S: Sys>(&mut self, k: Key, _sys: &mut S) {
        match self.scr {
            Screen::AcLevels => {
                let n = academy::level_count() + 1;
                let cur = self.ac.list as usize;
                match k {
                    Key::Up => self.ac.list = ((cur + n - 1) % n) as u8,
                    Key::Down => self.ac.list = ((cur + 1) % n) as u8,
                    Key::Ok | Key::Exe | Key::Right => {
                        if self.ac.list as usize == academy::level_count() {
                            self.ac_start_revision();
                        } else {
                            self.ac.level = self.ac.list;
                            self.ac.list = 0;
                            self.scr = Screen::AcLessons;
                        }
                    }
                    Key::Back => {
                        self.menu = 0;
                        self.scr = Screen::Title;
                    }
                    _ => {}
                }
            }
            Screen::AcLessons => {
                let n = academy::lesson_count(self.ac.level as usize).max(1);
                let cur = self.ac.list as usize;
                match k {
                    Key::Up => self.ac.list = ((cur + n - 1) % n) as u8,
                    Key::Down => self.ac.list = ((cur + 1) % n) as u8,
                    Key::Ok | Key::Exe | Key::Right => self.ac_start_lesson(),
                    Key::Back | Key::Left => {
                        self.ac.list = self.ac.level;
                        self.scr = Screen::AcLevels;
                    }
                    _ => {}
                }
            }
            Screen::AcStep => self.ac_step_key(k),
            _ => {
                if matches!(k, Key::Ok | Key::Exe | Key::Back | Key::Right) {
                    if self.ac.rev {
                        self.ac_leave();
                    } else {
                        let n = academy::lesson_count(self.ac.level as usize);
                        self.ac.list = (self.ac.lesson as usize + 1).min(n.saturating_sub(1)) as u8;
                        self.scr = Screen::AcLessons;
                    }
                }
            }
        }
        self.dirty = true;
    }

    fn ac_block(&self) -> Option<Block> {
        if self.ac.rev {
            academy::nth_quiz(self.ac.revq[(self.ac.step as usize).min(9)] as usize)
        } else {
            academy::step(self.ac.level as usize, self.ac.lesson as usize, self.ac.step as usize)
        }
    }

    fn ac_title(&self) -> &'static str {
        if self.ac.rev {
            "Revision"
        } else {
            academy::lesson_title(self.ac.level as usize, self.ac.lesson as usize)
        }
    }

    fn ac_steps(&self) -> usize {
        if self.ac.rev {
            10
        } else {
            academy::step_count(self.ac.level as usize, self.ac.lesson as usize)
        }
    }

    fn ac_leave(&mut self) {
        if self.ac.rev {
            self.ac.rev = false;
            self.ac.list = academy::level_count() as u8;
            self.scr = Screen::AcLevels;
        } else {
            self.scr = Screen::AcLessons;
        }
    }

    fn ac_start_revision(&mut self) {
        let total = academy::quiz_count().min(65535);
        if total < 10 {
            return;
        }
        let mut n = 0usize;
        while n < 10 {
            let r = (self.s.rand() as usize % total) as u16;
            if !self.ac.revq[..n].contains(&r) {
                self.ac.revq[n] = r;
                n += 1;
            }
        }
        self.ac.rev = true;
        self.ac.step = 0;
        self.ac.right = 0;
        self.ac.total = 0;
        self.scr = Screen::AcStep;
        self.ac_load_step();
    }

    fn ac_start_lesson(&mut self) {
        self.ac.rev = false;
        self.ac.lesson = self.ac.list;
        self.ac.step = 0;
        self.ac.right = 0;
        self.ac.total = 0;
        self.scr = Screen::AcStep;
        self.ac_load_step();
    }

    fn ac_load_step(&mut self) {
        self.ac.scroll = 0;
        self.ac.phase = 0;
        self.ac.ply = 0;
        self.ac.errors = 0;
        self.ac.verdict = 0;
        self.ac.nline = 0;
        self.ac.off = 0;
        self.sel = 0xFF;
        self.targets = [false; 128];
        self.last = NO_MOVE;
        self.ac_layout();
        self.dirty = true;
        let st = match self.ac_block() {
            Some(x) => x,
            None => {
                self.ac.kind = 0;
                return;
            }
        };
        self.ac.kind = match st.kind {
            "page" => 0,
            "diag" => 1,
            "line" => 2,
            _ => 3,
        };
        match self.ac.kind {
            1 => {
                let mut parts = st.head.split('|');
                if !self.b.set_spec(parts.next().unwrap_or("")) {
                    self.b.start();
                }
                self.human = self.b.side;
                for m in parts.next().unwrap_or("").split(' ') {
                    if let Some(sq) = square_from_bytes(m.as_bytes()) {
                        self.targets[sq as usize & 127] = true;
                    }
                }
            }
            2 => {
                let mut parts = st.head.split('|');
                let side = parts.next().unwrap_or("w");
                match parts.next() {
                    Some(spec) if self.b.set_spec(spec) => {}
                    _ => self.b.start(),
                }
                self.ac.base = self.b.len.min(255) as u8;
                self.ac.off = ((self.b.full as usize).saturating_sub(1) * 2 + (self.b.side == BLACK) as usize).min(255) as u8;
                self.human = if side == "b" { BLACK } else { WHITE };
                let mut n = 0usize;
                for (uci, _) in academy::line_moves(st.body) {
                    if n >= MAX_LINE {
                        break;
                    }
                    let m = match self.b.parse_uci(uci) {
                        Some(m) => m,
                        None => break,
                    };
                    let mut buf = [0u8; 8];
                    let len = self.b.write_san(m, &mut buf);
                    self.ac.line[n] = m;
                    self.ac.san[n] = buf;
                    self.ac.san_len[n] = len as u8;
                    self.b.make(m);
                    n += 1;
                }
                for _ in 0..n {
                    self.b.unmake();
                }
                self.ac.nline = n as u8;
            }
            3 => {
                let mut parts = st.head.split('|');
                if !self.b.set_spec(parts.next().unwrap_or("")) {
                    self.b.start();
                }
                self.human = self.b.side;
            }
            _ => {}
        }
        self.cx = 4;
        self.cy = if self.human == WHITE { 6 } else { 1 };
    }

    fn ac_next(&mut self) {
        if self.ac.step as usize + 1 >= self.ac_steps() {
            self.ac_finish();
        } else {
            self.ac.step += 1;
            self.ac_load_step();
        }
    }

    fn ac_prev(&mut self) {
        if self.ac.step > 0 {
            self.ac.step -= 1;
            self.ac_load_step();
        }
    }

    fn ac_finish(&mut self) {
        let (l, i) = (self.ac.level as usize, self.ac.lesson as usize);
        let exam = academy::is_exam(self.ac_title());
        let pct = if self.ac.total > 0 {
            self.ac.right as u32 * 100 / self.ac.total as u32
        } else {
            100
        };
        self.ac.pct = pct as u8;
        if !self.ac.rev && (!exam || pct >= PASS_PERCENT) {
            self.ac_set_done(academy::lesson_flat(l, i));
        }
        self.scr = Screen::AcBilan;
    }

    fn ac_scroll(&mut self, k: Key) {
        let (text, _, width, rows) = self.ac_view();
        let total = academy::count_lines(text, width);
        let max = total.saturating_sub(rows) as u8;
        match k {
            Key::Up => self.ac.scroll = self.ac.scroll.saturating_sub(1),
            Key::Down => self.ac.scroll = (self.ac.scroll + 1).min(max),
            _ => {}
        }
    }

    fn ac_step_key(&mut self, k: Key) {
        match self.ac.kind {
            0 | 1 => match k {
                Key::Up | Key::Down => self.ac_scroll(k),
                Key::Right | Key::Ok | Key::Exe => self.ac_next(),
                Key::Left => self.ac_prev(),
                Key::Back => self.ac_leave(),
                _ => {}
            },
            2 => self.ac_line_key(k),
            _ => self.ac_quiz_key(k),
        }
        self.dirty = true;
    }

    fn ac_board_key(&mut self, k: Key) -> Option<Move> {
        match k {
            Key::Left => self.cx = self.cx.saturating_sub(1),
            Key::Right => self.cx = (self.cx + 1).min(7),
            Key::Up => self.cy = self.cy.saturating_sub(1),
            Key::Down => self.cy = (self.cy + 1).min(7),
            Key::Ok | Key::Exe => {
                let s = self.square_at(self.cx, self.cy);
                let p = self.b.sq[s as usize & 127];
                if self.sel != 0xFF && self.targets[s as usize & 127] {
                    let from = self.sel;
                    let pawn = kind(self.b.sq[from as usize & 127]) == PAWN && (s >> 4 == 0 || s >> 4 == 7);
                    self.sel = 0xFF;
                    self.targets = [false; 128];
                    return Some(mk(from, s, if pawn { 3 } else { 0 }));
                } else if p != EMPTY && color_of(p) == self.b.side {
                    self.select(s);
                } else {
                    self.sel = 0xFF;
                    self.targets = [false; 128];
                }
            }
            Key::Back => {
                self.sel = 0xFF;
                self.targets = [false; 128];
            }
            _ => {}
        }
        None
    }

    fn ac_line_key(&mut self, k: Key) {
        let n = self.ac.nline as usize;
        match self.ac.phase {
            0 => match k {
                Key::Right | Key::Ok | Key::Exe => {
                    let p = self.ac.ply as usize;
                    if p < n {
                        let m = self.ac.line[p];
                        self.b.make(m);
                        self.last = m;
                        self.ac.ply += 1;
                        self.ac.scroll = 0;
                    } else if n > 0 {
                        self.ac_line_practice();
                    } else {
                        self.ac_next();
                    }
                }
                Key::Left => {
                    if self.ac.ply > 0 {
                        self.b.unmake();
                        self.ac.ply -= 1;
                        let p = self.ac.ply as usize;
                        self.last = if p > 0 { self.ac.line[p - 1] } else { NO_MOVE };
                        self.ac.scroll = 0;
                    } else {
                        self.ac_prev();
                    }
                }
                Key::Up | Key::Down => self.ac_scroll(k),
                Key::Back => self.ac_leave(),
                _ => {}
            },
            1 => {
                if k == Key::Back && self.sel == 0xFF {
                    self.ac_leave();
                } else if let Some(m) = self.ac_board_key(k) {
                    self.ac_line_try(m);
                }
            }
            _ => match k {
                Key::Ok | Key::Exe | Key::Right => self.ac_next(),
                Key::Left => self.ac_line_practice(),
                Key::Back => self.ac_leave(),
                _ => {}
            },
        }
    }

    fn ac_line_practice(&mut self) {
        while self.b.len > self.ac.base as usize {
            self.b.unmake();
        }
        self.ac.ply = 0;
        self.ac.phase = 1;
        self.ac.verdict = 0;
        self.ac.errors = 0;
        self.ac.scroll = 0;
        self.last = NO_MOVE;
        self.sel = 0xFF;
        self.targets = [false; 128];
        self.ac_line_auto();
    }

    fn ac_line_auto(&mut self) {
        while (self.ac.ply as usize) < self.ac.nline as usize && self.b.side != self.human {
            let m = self.ac.line[self.ac.ply as usize];
            if !self.b.make(m) {
                break;
            }
            self.last = m;
            self.ac.ply += 1;
        }
        if self.ac.ply >= self.ac.nline {
            self.ac.phase = 2;
        }
    }

    fn ac_line_try(&mut self, m: Move) {
        let p = self.ac.ply as usize;
        if p >= self.ac.nline as usize {
            return;
        }
        if m == self.ac.line[p] {
            self.b.make(m);
            self.last = m;
            self.ac.ply += 1;
            self.ac.verdict = 0;
            self.ac.scroll = 0;
            self.ac_line_auto();
        } else {
            self.ac.errors = self.ac.errors.saturating_add(1);
            self.ac.verdict = if self.ac.errors >= 2 { 3 } else { 2 };
        }
    }

    fn ac_quiz_key(&mut self, k: Key) {
        if self.ac.phase == 0 {
            if k == Key::Back && self.sel == 0xFF {
                self.ac_leave();
            } else if let Some(m) = self.ac_board_key(k) {
                self.ac_quiz_answer(m);
            }
        } else {
            match k {
                Key::Ok | Key::Exe | Key::Right => self.ac_next(),
                Key::Up | Key::Down => self.ac_scroll(k),
                Key::Back => self.ac_leave(),
                _ => {}
            }
        }
    }

    fn ac_quiz_answer(&mut self, m: Move) {
        let st = match self.ac_block() {
            Some(x) => x,
            None => return,
        };
        let mut parts = st.head.split('|');
        parts.next();
        let mut good = false;
        let mut first = NO_MOVE;
        for u in parts.next().unwrap_or("").split(' ') {
            if let Some(c) = self.b.parse_uci(u) {
                if first == NO_MOVE {
                    first = c;
                }
                if c == m {
                    good = true;
                }
            }
        }
        self.ac.total = self.ac.total.saturating_add(1);
        self.ac.phase = 1;
        self.ac.scroll = 0;
        if good {
            self.ac.right = self.ac.right.saturating_add(1);
            self.ac.verdict = 1;
            self.b.make(m);
            self.last = m;
        } else {
            self.ac.verdict = 2;
            let mut buf = [0u8; 10];
            let len = if first == NO_MOVE { 0 } else { self.b.write_san(first, &mut buf) };
            self.ac.answer = buf;
            self.ac.answer_len = len as u8;
            if first != NO_MOVE && self.b.make(first) {
                self.last = first;
            }
        }
    }
}
