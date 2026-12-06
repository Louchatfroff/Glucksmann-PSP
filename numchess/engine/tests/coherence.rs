use numchess_engine::board::*;


fn rng(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}


fn check_equal(b: &Board, ctx: &str) {
    let mut buf = [0u8; 100];
    let n = b.write_fen(&mut buf);
    let fen = core::str::from_utf8(&buf[..n]).unwrap();
    let mut c = Board::new();
    assert!(c.set_fen(fen), "FEN relue invalide : {fen} ({ctx})");
    assert_eq!(b.hash, c.hash, "hash {fen} ({ctx})");
    assert_eq!(b.mg, c.mg, "mg {fen} ({ctx})");
    assert_eq!(b.eg, c.eg, "eg {fen} ({ctx})");
    assert_eq!(b.phase, c.phase, "phase {fen} ({ctx})");
    assert_eq!(b.bishops, c.bishops, "fous {fen} ({ctx})");
}


#[test]
fn parties_aleatoires_gardent_hash_et_evaluation() {
    let mut state = 0x1234_5678_9ABC_DEF1u64;
    for game in 0..300 {
        let mut b = Board::new();
        b.start();
        let start_hash = b.hash;
        let mut played = 0;
        for _ in 0..300 {
            let mut list = [NO_MOVE; 256];
            let n = b.legal_moves(&mut list);
            if n == 0 || b.status() != Status::Playing {
                break;
            }
            let m = list[(rng(&mut state) % n as u64) as usize];
            assert!(b.make(m));
            played += 1;
            check_equal(&b, &format!("partie {game} coup {played}"));
        }
        for _ in 0..played {
            b.unmake();
        }
        assert_eq!(b.hash, start_hash, "retour au depart, partie {game}");
        check_equal(&b, "apres annulation complete");
    }
}


#[test]
fn make_refuse_les_coups_invalides_sans_paniquer() {
    let mut state = 0xDEAD_BEEF_CAFE_F00Du64;
    let mut b = Board::new();
    b.start();
    for _ in 0..200_000 {
        let m = (rng(&mut state) & 0xFFFF) as Move;
        let before = b.hash;
        if b.make(m) {
            b.unmake();
        }
        assert_eq!(b.hash, before);
    }
}


#[test]
fn fen_refuse_les_entrees_incorrectes() {
    let mut b = Board::new();
    for bad in ["", "8/8/8/8/8/8/8/8 w - - 0 1", "xx", "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR", "9/8/8/8/8/8/8/8 w - - 0 1"] {
        assert!(!b.set_fen(bad), "FEN acceptee a tort : {bad}");
    }
}


#[test]
fn san_et_uci() {
    let mut b = Board::new();
    b.start();
    let mut buf = [0u8; 16];
    let m = b.parse_uci("e2e4").unwrap();
    let n = b.write_san(m, &mut buf);
    assert_eq!(&buf[..n], b"e4");
    assert!(b.make(m));
    let m = b.parse_uci("g8f6").unwrap();
    let n = b.write_san(m, &mut buf);
    assert_eq!(&buf[..n], b"Nf6");
    let mut c = Board::new();
    assert!(c.set_fen("6k1/5ppp/8/8/8/8/8/R3K2R w KQ - 0 1"));
    let m = c.parse_uci("e1g1").unwrap();
    let n = c.write_san(m, &mut buf);
    assert_eq!(&buf[..n], b"O-O");
    let m = c.parse_uci("a1a8").unwrap();
    let n = c.write_san(m, &mut buf);
    assert_eq!(&buf[..n], b"Ra8#");
}
