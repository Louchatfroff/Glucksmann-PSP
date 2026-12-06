use numchess_engine::academy::*;
use numchess_engine::board::*;
use numchess_engine::notation::square_from_bytes;
use numchess_engine::search::{Limits, Searcher};


fn all_blocks() -> Vec<Block> {
    blocks().collect()
}


fn short(s: &str) -> String {
    s.trim().chars().take(50).collect()
}


fn finish(errors: Vec<String>) {
    if !errors.is_empty() {
        panic!("{} erreur(s) :\n{}", errors.len(), errors.join("\n"));
    }
}


#[test]
fn structure_du_cours() {
    let n = level_count();
    assert!(n >= 1);
    assert!(lesson_total() <= 256, "plus de 256 lecons : agrandir AcState.done");
    let mut errors = Vec::new();
    for l in 0..n {
        if level_title(l).len() > 30 {
            errors.push(format!("titre de niveau trop long : {}", level_title(l)));
        }
        if lesson_count(l) == 0 {
            errors.push(format!("niveau {} vide", l + 1));
        }
        for i in 0..lesson_count(l) {
            let t = lesson_title(l, i);
            if t.is_empty() || t.len() > 30 {
                errors.push(format!("titre de lecon : {t}"));
            }
            if step_count(l, i) == 0 {
                errors.push(format!("lecon vide : {t}"));
            }
        }
    }
    for b in all_blocks() {
        if !["level", "lesson", "page", "diag", "line", "quiz"].contains(&b.kind) {
            errors.push(format!("bloc inconnu : @{}", b.kind));
        }
    }
    finish(errors);
}


#[test]
fn textes_ascii_et_tailles() {
    assert!(DATA.is_ascii(), "caracteres non ASCII dans le cours");
    assert!(!DATA.contains('\t'));
    let mut errors = Vec::new();
    for b in all_blocks() {
        match b.kind {
            "page" => {
                if count_lines(b.body, 42) > 26 {
                    errors.push(format!("page trop longue : {}", short(b.body)));
                }
            }
            "diag" => {
                if count_lines(b.body, 20) > 24 {
                    errors.push(format!("diagramme trop long : {}", short(b.body)));
                }
            }
            "line" => {
                for (_, c) in line_moves(b.body) {
                    if count_lines(c, 20) > 10 {
                        errors.push(format!("commentaire trop long : {c}"));
                    }
                }
            }
            "quiz" => {
                let (q, e) = quiz_parts(b.body);
                if count_lines(q, 20) > 12 {
                    errors.push(format!("question trop longue : {}", short(q)));
                }
                if count_lines(e, 20) > 20 {
                    errors.push(format!("explication trop longue : {}", short(e)));
                }
                if e.trim().is_empty() {
                    errors.push(format!("quiz sans explication : {}", short(q)));
                }
            }
            _ => {}
        }
    }
    finish(errors);
}


#[test]
fn diagrammes_valides() {
    let mut errors = Vec::new();
    for b in all_blocks().iter().filter(|b| b.kind == "diag") {
        let mut parts = b.head.split('|');
        let spec = parts.next().unwrap();
        let mut bd = Box::new(Board::new());
        if !bd.set_spec(spec) {
            errors.push(format!("position invalide : {spec}"));
            continue;
        }
        for m in parts.next().unwrap_or("").split(' ').filter(|x| !x.is_empty()) {
            if square_from_bytes(m.as_bytes()).is_none() {
                errors.push(format!("case invalide {m} dans {spec}"));
            }
        }
    }
    finish(errors);
}


#[test]
fn lignes_d_ouverture_legales() {
    let mut errors = Vec::new();
    for b in all_blocks().iter().filter(|b| b.kind == "line") {
        let mut parts = b.head.split('|');
        let side = parts.next().unwrap();
        if side != "w" && side != "b" {
            errors.push(format!("camp invalide : {}", b.head));
            continue;
        }
        let mut bd = Box::new(Board::new());
        let ok = match parts.next() {
            Some(spec) => bd.set_spec(spec),
            None => {
                bd.start();
                true
            }
        };
        if !ok {
            errors.push(format!("position invalide : {}", b.head));
            continue;
        }
        let moves: Vec<_> = line_moves(b.body).collect();
        if moves.len() < 2 || moves.len() > 48 {
            errors.push(format!("longueur de ligne {} : {}", moves.len(), b.head));
        }
        let mut with_comment = 0;
        for (n, (uci, c)) in moves.iter().enumerate() {
            match bd.parse_uci(uci) {
                Some(m) => {
                    bd.make(m);
                }
                None => {
                    errors.push(format!("coup illegal {uci} (numero {}) dans {}", n + 1, b.head));
                    break;
                }
            }
            if !c.is_empty() {
                with_comment += 1;
            }
        }
        if with_comment * 2 < moves.len() {
            errors.push(format!("ligne trop peu commentee : {}", b.head));
        }
    }
    finish(errors);
}


#[test]
fn quiz_verifies_par_le_moteur() {
    let mut s = Box::new(Searcher::new());
    let mut errors = Vec::new();
    let mut count = 0;
    for b in all_blocks().iter().filter(|b| b.kind == "quiz") {
        let parts: Vec<&str> = b.head.split('|').collect();
        if parts.len() != 3 {
            errors.push(format!("tete de quiz invalide : {}", b.head));
            continue;
        }
        let (spec, oks, flag) = (parts[0], parts[1], parts[2]);
        if flag != "t" && flag != "s" && flag != "e" && flag != "p" {
            errors.push(format!("drapeau de quiz : {flag}"));
            continue;
        }
        let mut bd = Box::new(Board::new());
        if !bd.set_spec(spec) {
            errors.push(format!("position invalide : {spec}"));
            continue;
        }
        let mut ok_moves = Vec::new();
        let mut bad = false;
        for u in oks.split(' ').filter(|x| !x.is_empty()) {
            match bd.parse_uci(u) {
                Some(m) => ok_moves.push(m),
                None => {
                    errors.push(format!("reponse illegale {u} dans {spec}"));
                    bad = true;
                }
            }
        }
        if bad || ok_moves.is_empty() {
            errors.push(format!("quiz sans reponse valable : {spec}"));
            continue;
        }
        if flag == "p" {
            count += 1;
            continue;
        }
        s.reset();
        let lim = if flag == "e" {
            Limits { max_depth: 18, max_nodes: 4_000_000, deadline_ms: 0, margin: 60 }
        } else {
            Limits { max_depth: 8, max_nodes: 600_000, deadline_ms: 0, margin: 60 }
        };
        let out = s.search_root(&mut bd, &lim);
        let best = out.score;
        let name = |bd: &Board, m: Move| {
            let mut buf = [0u8; 8];
            let n = bd.write_uci(m, &mut buf);
            String::from_utf8_lossy(&buf[..n]).to_string()
        };
        let tol = if best.abs() > 29000 { 0 } else { 60 };
        let mut seen_ok = 0;
        for i in 0..s.root_n {
            let (m, sc) = s.root[i];
            let alt_valid = if tol == 0 { sc >= best } else { sc > best - tol };
            if ok_moves.contains(&m) {
                seen_ok += 1;
                if flag != "s" && !alt_valid {
                    errors.push(format!("{spec} : reponse {} trop faible (score {sc}, meilleur {best})", name(&bd, m)));
                }
            } else if flag != "s" && alt_valid {
                errors.push(format!("{spec} : coup valide non accepte {} (score {sc}, meilleur {best})", name(&bd, m)));
            }
        }
        if seen_ok != ok_moves.len() {
            errors.push(format!("{spec} : reponse hors de la liste racine"));
        }
        if flag == "s" {
            for &m in &ok_moves {
                let mut b2 = Box::new((*bd).clone());
                if !b2.make(m) {
                    continue;
                }
                s.reset();
                let sub = Limits { max_depth: 6, max_nodes: 300_000, deadline_ms: 0, margin: 0 };
                let o = s.search_root(&mut b2, &sub);
                let sc = if o.best == NO_MOVE { 0 } else { -o.score };
                if sc < best - 150 {
                    errors.push(format!("{spec} : reponse strategique {} trop faible ({sc} contre {best})", name(&bd, m)));
                }
            }
        }
        count += 1;
    }
    println!("{count} quiz verifies");
    finish(errors);
}
