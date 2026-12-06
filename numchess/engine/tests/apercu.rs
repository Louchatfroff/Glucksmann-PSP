mod common;

use common::png;
use numchess_engine::academy;
use numchess_engine::board::*;
use numchess_engine::notation::square_from_bytes;
use numchess_engine::ui::*;
use std::collections::VecDeque;


struct Screen320 {
    px: Vec<u16>,
}

impl Screen320 {
    fn new() -> Screen320 {
        Screen320 { px: vec![0; 320 * 240] }
    }

    fn rgb(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(320 * 240 * 3);
        for &c in &self.px {
            out.push((((c >> 11) & 31) << 3) as u8);
            out.push((((c >> 5) & 63) << 2) as u8);
            out.push(((c & 31) << 3) as u8);
        }
        out
    }
}

impl Gfx for Screen320 {
    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, c: u16) {
        for j in y..(y + h).min(240) {
            for i in x..(x + w).min(320) {
                self.px[j as usize * 320 + i as usize] = c;
            }
        }
    }

    fn blit(&mut self, x: u16, y: u16, w: u16, h: u16, px: &[u16]) {
        assert_eq!(px.len(), w as usize * h as usize);
        for j in 0..h {
            for i in 0..w {
                let (tx, ty) = (x + i, y + j);
                if tx < 320 && ty < 240 {
                    self.px[ty as usize * 320 + tx as usize] = px[(j * w + i) as usize];
                }
            }
        }
    }

    fn text(&mut self, x: u16, y: u16, s: &[u8], fg: u16, bg: u16, large: bool) {
        let (cw, ch) = if large { (10, 18) } else { (7, 14) };
        self.fill(x, y, s.len() as u16 * cw, ch, bg);
        for (k, &c) in s.iter().enumerate() {
            if c != b' ' {
                self.fill(x + k as u16 * cw + 1, y + 3, cw - 2, ch - 6, fg);
            }
        }
    }
}


struct FakeSys {
    keys: VecDeque<Key>,
    now: u64,
    seed: u32,
}

impl Sys for FakeSys {
    fn millis(&mut self) -> u64 {
        self.now += 1;
        self.now
    }

    fn random(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed
    }

    fn key(&mut self, _t: u32) -> Key {
        self.keys.pop_front().unwrap_or(Key::None)
    }
}


fn shot(g: &Screen320, name: &str) {
    if let Ok(dir) = std::env::var("NC_OUT") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(format!("{dir}/{name}.png"), png(320, 240, &g.rgb(), 2)).unwrap();
    }
}


fn feed(game: &mut Game, g: &mut Screen320, sys: &mut FakeSys, keys: &[Key]) {
    for &k in keys {
        sys.keys.push_back(k);
        assert!(game.step(g, sys));
    }
}


#[test]
fn parcours_complet_de_l_interface() {
    let mut game = Box::new(Game::new());
    game.init(12345);
    let mut g = Screen320::new();
    let mut sys = FakeSys { keys: VecDeque::new(), now: 0, seed: 99 };
    assert!(game.step(&mut g, &mut sys));
    shot(&g, "1-titre");
    feed(&mut game, &mut g, &mut sys, &[Key::Ok]);
    assert!(game.step(&mut g, &mut sys));
    feed(&mut game, &mut g, &mut sys, &[Key::Right, Key::Right, Key::Right]);
    assert!(game.step(&mut g, &mut sys));
    shot(&g, "2-adversaire");
    feed(&mut game, &mut g, &mut sys, &[Key::Left, Key::Left, Key::Left, Key::Left, Key::Left, Key::Ok]);
    assert!(game.step(&mut g, &mut sys));
    shot(&g, "3-camp");
    feed(&mut game, &mut g, &mut sys, &[Key::Ok]);
    assert!(game.step(&mut g, &mut sys));
    assert_eq!(game.scr, Screen::Play);
    shot(&g, "4-depart");
    feed(&mut game, &mut g, &mut sys, &[Key::Ok]);
    assert!(game.step(&mut g, &mut sys));
    shot(&g, "5-selection");
    feed(&mut game, &mut g, &mut sys, &[Key::Up, Key::Up, Key::Ok]);
    for _ in 0..3 {
        game.step(&mut g, &mut sys);
    }
    shot(&g, "6-apres-coup");
    assert_eq!(game.b.len, 2);
    assert_eq!(game.b.side, WHITE);
    feed(&mut game, &mut g, &mut sys, &[Key::Back]);
    assert!(game.step(&mut g, &mut sys));
    assert_eq!(game.scr, Screen::Pause);
    shot(&g, "7-pause");
    feed(&mut game, &mut g, &mut sys, &[Key::Down, Key::Ok]);
    assert!(game.step(&mut g, &mut sys));
    assert_eq!(game.scr, Screen::Play);
    assert_eq!(game.b.len, 0);
    shot(&g, "8-apres-annulation");
}


#[test]
fn promotion_par_le_clavier() {
    let mut game = Box::new(Game::new());
    game.init(7);
    let mut g = Screen320::new();
    let mut sys = FakeSys { keys: VecDeque::new(), now: 0, seed: 5 };
    game.step(&mut g, &mut sys);
    feed(&mut game, &mut g, &mut sys, &[Key::Ok, Key::Ok, Key::Ok]);
    game.step(&mut g, &mut sys);
    assert_eq!(game.scr, Screen::Play);
    assert!(game.b.set_fen("8/4P2k/8/8/8/8/8/K7 w - - 0 1"));
    feed(&mut game, &mut g, &mut sys, &[Key::Up, Key::Up, Key::Up, Key::Up, Key::Up]);
    feed(&mut game, &mut g, &mut sys, &[Key::Ok, Key::Up, Key::Ok]);
    game.step(&mut g, &mut sys);
    assert_eq!(game.scr, Screen::Promote);
    shot(&g, "9-promotion");
    feed(&mut game, &mut g, &mut sys, &[Key::Down, Key::Ok]);
    game.step(&mut g, &mut sys);
    let q = game.b.sq[0x74];
    assert_eq!(kind(q), ROOK);
}

fn goto_cell(game: &mut Game, g: &mut Screen320, sys: &mut FakeSys, col: u8, row: u8) {
    loop {
        let (cx, cy) = game.cursor();
        let k = if cx < col {
            Key::Right
        } else if cx > col {
            Key::Left
        } else if cy < row {
            Key::Down
        } else if cy > row {
            Key::Up
        } else {
            break;
        };
        feed(game, g, sys, &[k]);
    }
}


fn play_uci(game: &mut Game, g: &mut Screen320, sys: &mut FakeSys, uci: &str) {
    let from = square_from_bytes(uci[0..2].as_bytes()).unwrap();
    let to = square_from_bytes(uci[2..4].as_bytes()).unwrap();
    let (c, r) = game.cell_of(from);
    goto_cell(game, g, sys, c, r);
    feed(game, g, sys, &[Key::Ok]);
    let (c, r) = game.cell_of(to);
    goto_cell(game, g, sys, c, r);
    feed(game, g, sys, &[Key::Ok]);
}


#[test]
fn academy_parcours_et_pratique() {
    let mut game = Box::new(Game::new());
    game.init(4242);
    let mut g = Screen320::new();
    let mut sys = FakeSys { keys: VecDeque::new(), now: 0, seed: 77 };
    game.step(&mut g, &mut sys);
    feed(&mut game, &mut g, &mut sys, &[Key::Down, Key::Ok]);
    game.step(&mut g, &mut sys);
    assert_eq!(game.scr, Screen::AcLevels);
    shot(&g, "10-academy-niveaux");
    feed(&mut game, &mut g, &mut sys, &[Key::Ok]);
    game.step(&mut g, &mut sys);
    assert_eq!(game.scr, Screen::AcLessons);
    shot(&g, "11-academy-lecons");
    feed(&mut game, &mut g, &mut sys, &[Key::Ok]);
    game.step(&mut g, &mut sys);
    assert_eq!(game.scr, Screen::AcStep);
    shot(&g, "12-academy-page");
    feed(&mut game, &mut g, &mut sys, &[Key::Right, Key::Right]);
    game.step(&mut g, &mut sys);
    shot(&g, "13-academy-quiz");
    play_uci(&mut game, &mut g, &mut sys, "c3d5");
    game.step(&mut g, &mut sys);
    assert_eq!(game.academy_score(), (1, 1));
    shot(&g, "14-academy-quiz-juste");
    feed(&mut game, &mut g, &mut sys, &[Key::Ok]);
    game.step(&mut g, &mut sys);
    assert_eq!(game.scr, Screen::AcBilan);
    shot(&g, "15-academy-bilan");
    feed(&mut game, &mut g, &mut sys, &[Key::Ok]);
    game.step(&mut g, &mut sys);
    assert_eq!(game.scr, Screen::AcLessons);
    assert_eq!(game.academy_progress(), 1);

    feed(&mut game, &mut g, &mut sys, &[Key::Down, Key::Down, Key::Down, Key::Down]);
    feed(&mut game, &mut g, &mut sys, &[Key::Ok, Key::Right]);
    game.step(&mut g, &mut sys);
    assert_eq!(game.scr, Screen::AcStep);
    let moves: Vec<&str> = academy::step(0, 5, 1).unwrap().body.lines().filter(|l| !l.trim().is_empty()).map(|l| l.split('|').next().unwrap().trim()).collect();
    assert_eq!(moves.len(), 13);
    for _ in 0..3 {
        feed(&mut game, &mut g, &mut sys, &[Key::Right]);
    }
    game.step(&mut g, &mut sys);
    shot(&g, "16-academy-ligne-etude");
    for _ in 0..10 {
        feed(&mut game, &mut g, &mut sys, &[Key::Right]);
    }
    assert_eq!(game.b.len, 13);
    feed(&mut game, &mut g, &mut sys, &[Key::Right]);
    game.step(&mut g, &mut sys);
    assert_eq!(game.b.len, 0);
    play_uci(&mut game, &mut g, &mut sys, "d2d4");
    assert_eq!(game.b.len, 0);
    game.step(&mut g, &mut sys);
    shot(&g, "17-academy-ligne-erreur");
    for (i, m) in moves.iter().enumerate() {
        if i % 2 == 0 {
            play_uci(&mut game, &mut g, &mut sys, m);
        }
    }
    game.step(&mut g, &mut sys);
    assert_eq!(game.b.len, 13);
    shot(&g, "18-academy-ligne-finie");
    feed(&mut game, &mut g, &mut sys, &[Key::Ok]);
    game.step(&mut g, &mut sys);
    assert_eq!(game.scr, Screen::AcStep);
}


#[test]
fn academy_quiz_faux_montre_la_reponse() {
    let mut game = Box::new(Game::new());
    game.init(5);
    let mut g = Screen320::new();
    let mut sys = FakeSys { keys: VecDeque::new(), now: 0, seed: 3 };
    game.step(&mut g, &mut sys);
    feed(&mut game, &mut g, &mut sys, &[Key::Down, Key::Ok, Key::Ok, Key::Ok, Key::Right, Key::Right]);
    game.step(&mut g, &mut sys);
    play_uci(&mut game, &mut g, &mut sys, "c3b5");
    game.step(&mut g, &mut sys);
    assert_eq!(game.academy_score(), (0, 1));
    assert_eq!(game.b.len, 1);
    shot(&g, "19-academy-quiz-faux");
}

#[test]
fn academy_revision_tire_dix_questions() {
    let mut game = Box::new(Game::new());
    game.init(2024);
    let mut g = Screen320::new();
    let mut sys = FakeSys { keys: VecDeque::new(), now: 0, seed: 11 };
    game.step(&mut g, &mut sys);
    feed(&mut game, &mut g, &mut sys, &[Key::Down, Key::Ok]);
    game.step(&mut g, &mut sys);
    assert_eq!(game.scr, Screen::AcLevels);
    for _ in 0..academy::level_count() {
        feed(&mut game, &mut g, &mut sys, &[Key::Down]);
    }
    game.step(&mut g, &mut sys);
    shot(&g, "20-academy-liste-revision");
    feed(&mut game, &mut g, &mut sys, &[Key::Ok]);
    game.step(&mut g, &mut sys);
    assert_eq!(game.scr, Screen::AcStep);
    for _ in 0..10 {
        assert_eq!(game.scr, Screen::AcStep);
        let mut list = [NO_MOVE; 256];
        let n = game.b.legal_moves(&mut list);
        assert!(n > 0);
        let mut buf = [0u8; 8];
        let len = game.b.write_uci(list[0], &mut buf);
        let uci = String::from_utf8_lossy(&buf[..len]).to_string();
        play_uci(&mut game, &mut g, &mut sys, &uci[..4]);
        game.step(&mut g, &mut sys);
        feed(&mut game, &mut g, &mut sys, &[Key::Ok]);
        game.step(&mut g, &mut sys);
    }
    assert_eq!(game.scr, Screen::AcBilan);
    assert_eq!(game.academy_score().1, 10);
    shot(&g, "21-academy-bilan-revision");
    assert_eq!(game.academy_progress(), 0);
    feed(&mut game, &mut g, &mut sys, &[Key::Ok]);
    game.step(&mut g, &mut sys);
    assert_eq!(game.scr, Screen::AcLevels);
}

#[test]
fn le_cours_a_assez_de_questions_pour_la_revision() {
    assert!(academy::quiz_count() >= 10 && academy::quiz_count() <= 65535);
    assert!(academy::level_count() >= 12);
}