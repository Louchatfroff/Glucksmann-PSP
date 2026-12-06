use numchess_engine::board::Board;


fn run(fen: &str, expected: &[u64]) {
    let mut b = Board::new();
    assert!(b.set_fen(fen), "FEN refusee : {fen}");
    for (i, &want) in expected.iter().enumerate() {
        let got = b.perft(i as u32 + 1);
        assert_eq!(got, want, "perft({}) de {fen}", i + 1);
    }
}


#[test]
fn position_initiale() {
    run(
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        &[20, 400, 8902, 197281, 4865609],
    );
}


#[test]
fn kiwipete() {
    run(
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        &[48, 2039, 97862, 4085603],
    );
}


#[test]
fn finale_avec_prise_en_passant() {
    run("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", &[14, 191, 2812, 43238, 674624]);
}


#[test]
fn promotions_et_roques() {
    run(
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        &[6, 264, 9467, 422333],
    );
}


#[test]
fn position_cinq() {
    run("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8", &[44, 1486, 62379, 2103487]);
}


#[test]
fn position_six() {
    run(
        "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
        &[46, 2079, 89890, 3894594],
    );
}
