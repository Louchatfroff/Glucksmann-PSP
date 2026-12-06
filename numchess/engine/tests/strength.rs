mod common;

use common::*;
use numchess_engine::bots::*;


#[test]
fn les_bots_plus_forts_gagnent_plus_souvent() {
    for (weak, strong) in [(1usize, 5usize), (4, 8), (7, 11)] {
        let s = score(&LEVELS[strong], &LEVELS[weak], 16, 100);
        assert!(
            s >= 0.7,
            "niveau {} contre {} : score du fort {:.2}",
            LEVELS[strong].elo,
            LEVELS[weak].elo,
            s
        );
    }
}


#[test]
fn les_niveaux_sont_ranges_par_force_croissante() {
    for w in LEVELS.windows(2) {
        assert!(w[0].elo < w[1].elo);
        assert!(w[0].depth <= w[1].depth);
        assert!(w[0].nodes <= w[1].nodes);
        assert!(w[0].sigma >= w[1].sigma);
        assert!(w[0].random_pm >= w[1].random_pm);
    }
}


#[test]
#[ignore]
fn etalonnage_complet() {
    let games = env_usize("NC_GAMES", 40);
    let lo = env_usize("NC_FROM", 0);
    let hi = env_usize("NC_TO", LEVELS.len() - 1);
    println!("niveau | contre | score du fort | ecart mesure | ecart nominal");
    for i in lo..hi {
        let s = score(&LEVELS[i + 1], &LEVELS[i], games, 1000 + i as u64 * 7919);
        let nominal = LEVELS[i + 1].elo as f64 - LEVELS[i].elo as f64;
        println!(
            "{:>5} | {:>5} | {:>13.3} | {:>12.0} | {:>13.0}",
            LEVELS[i + 1].elo,
            LEVELS[i].elo,
            s,
            elo_gap(s),
            nominal
        );
    }
}
