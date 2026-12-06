use numchess_engine::board::*;
use numchess_engine::search::{Limits, Searcher};


#[test]
#[ignore]
fn explorer() {
    let list = std::env::var("NC_FENS").expect("NC_FENS : positions separees par #");
    let depth: i32 = std::env::var("NC_DEPTH").ok().and_then(|v| v.parse().ok()).unwrap_or(16);
    let mut s = Box::new(Searcher::new());
    for spec in list.split('#').map(|x| x.trim()).filter(|x| !x.is_empty()) {
        let mut b = Box::new(Board::new());
        if !b.set_spec(spec) {
            println!("INVALIDE : {spec}");
            continue;
        }
        s.reset();
        let lim = Limits { max_depth: depth, max_nodes: 4_000_000, deadline_ms: 0, margin: 80 };
        let out = s.search_root(&mut b, &lim);
        print!("{spec}\n   prof {} score {} :", out.depth, out.score);
        for i in 0..s.root_n.min(6) {
            let (m, sc) = s.root[i];
            let mut buf = [0u8; 8];
            let n = b.write_uci(m, &mut buf);
            print!(" {}({})", String::from_utf8_lossy(&buf[..n]), sc);
        }
        println!();
    }
}
