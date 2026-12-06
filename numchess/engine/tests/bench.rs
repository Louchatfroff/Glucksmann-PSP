use numchess_engine::board::*;
use numchess_engine::search::{Limits, Searcher};
use std::time::Instant;


const POSITIONS: [&str; 4] = [
    "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
    "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
    "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
];


#[test]
#[ignore]
fn vitesse_de_recherche() {
    let mut s = Box::new(Searcher::new());
    let mut total_nodes = 0u64;
    let t = Instant::now();
    for fen in POSITIONS {
        let mut b = Box::new(Board::new());
        assert!(b.set_fen(fen));
        s.reset();
        let lim = Limits { max_depth: 12, max_nodes: 1_000_000, deadline_ms: 0, margin: 0 };
        let out = s.search_root(&mut b, &lim);
        println!("profondeur {:>2}, noeuds {:>8}, score {:>6}", out.depth, out.nodes, out.score);
        total_nodes += out.nodes as u64;
    }
    let secs = t.elapsed().as_secs_f64();
    println!("{} noeuds en {:.2} s : {:.2} Mnoeuds/s", total_nodes, secs, total_nodes as f64 / secs / 1e6);
}


#[test]
fn la_recherche_trouve_les_mats_en_un_et_en_deux() {
    let cases = [
        ("6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1", "a1a8"),
        ("r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4", "h5f7"),
    ];
    let mut s = Box::new(Searcher::new());
    for (fen, want) in cases {
        let mut b = Box::new(Board::new());
        assert!(b.set_fen(fen));
        s.reset();
        let lim = Limits { max_depth: 4, max_nodes: 200_000, deadline_ms: 0, margin: 0 };
        let out = s.search_root(&mut b, &lim);
        let mut buf = [0u8; 8];
        let n = b.write_uci(out.best, &mut buf);
        assert_eq!(&buf[..n], want.as_bytes(), "{fen}");
    }
}


#[test]
fn la_recherche_respecte_la_limite_de_noeuds() {
    let mut s = Box::new(Searcher::new());
    for fen in POSITIONS {
        let mut b = Box::new(Board::new());
        assert!(b.set_fen(fen));
        s.reset();
        let lim = Limits { max_depth: 30, max_nodes: 5_000, deadline_ms: 0, margin: 0 };
        let out = s.search_root(&mut b, &lim);
        assert!(out.nodes <= 5_100, "{} noeuds", out.nodes);
        assert_ne!(out.best, NO_MOVE);
    }
}
