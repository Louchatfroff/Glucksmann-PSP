mod common;

use common::*;
use numchess_engine::bots::*;


fn family(t: f64) -> Level {
    let nodes = (30.0f64.ln() + t * (1_000_000.0f64.ln() - 30.0f64.ln())).exp();
    let sigma = 500.0 * (1.0 - t / 0.6).max(0.0).powf(1.5);
    let random_pm = 800.0 * (1.0 - t / 0.2).max(0.0);
    Level {
        elo: 0,
        depth: (1.0 + t * 13.0).round().clamp(1.0, 14.0) as u8,
        nodes: nodes.round() as u32,
        sigma: sigma.round() as u16,
        random_pm: random_pm.round() as u16,
        ms: 0,
    }
}


fn fit(n: usize, results: &[(usize, usize, f64, f64)]) -> Vec<f64> {
    let mut r = vec![0.0f64; n];
    let mut cnt = vec![0.0f64; n];
    for &(i, j, _, g) in results {
        cnt[i] += g;
        cnt[j] += g;
    }
    for _ in 0..5000 {
        let mut grad = vec![0.0f64; n];
        for &(i, j, s, g) in results {
            let sm = (s * g + 0.5) / (g + 1.0);
            let e = 1.0 / (1.0 + 10f64.powf((r[j] - r[i]) / 400.0));
            let d = (sm - e) * g;
            grad[i] += d;
            grad[j] -= d;
        }
        for k in 0..n {
            if cnt[k] > 0.0 {
                r[k] += 200.0 * grad[k] / cnt[k];
            }
        }
    }
    let base = r[0];
    r.iter().map(|x| x - base).collect()
}


#[test]
#[ignore]
fn ajuster_les_niveaux() {
    let points = env_usize("NC_POINTS", 24);
    let games = env_usize("NC_GAMES", 40);
    let ts: Vec<f64> = (0..=points).map(|j| j as f64 / points as f64).collect();
    let lv: Vec<Level> = ts.iter().map(|&t| family(t)).collect();
    let mut results = Vec::new();
    for j in 0..=points {
        for d in 1..=2 {
            if j + d <= points {
                let s = score(&lv[j + d], &lv[j], games, 5000 + (j * 10 + d) as u64 * 31);
                println!("t={:.3} contre t={:.3} : {:.3}", ts[j + d], ts[j], s);
                results.push((j + d, j, s, games as f64));
            }
        }
    }
    let rating = fit(points + 1, &results);
    for j in 0..=points {
        let l = &lv[j];
        println!(
            "t={:.3} cote {:>6.0} profondeur {:>2} noeuds {:>8} sigma {:>3} hasard {:>3}",
            ts[j], rating[j], l.depth, l.nodes, l.sigma, l.random_pm
        );
    }
    let span = rating[points];
    println!("etendue mesuree : {:.0} points pour 2700 nominaux", span);
    println!("--- table proposee ---");
    let nominal: [u16; 19] = [100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1200, 1400, 1600, 1800, 2000, 2200, 2400, 2600, 2800];
    for &e in &nominal {
        let target = span * (e as f64 - 100.0) / 2700.0;
        let mut t = 1.0;
        for j in 0..points {
            if rating[j + 1] >= target {
                let (a, b) = (rating[j], rating[j + 1]);
                let f = if b > a { (target - a) / (b - a) } else { 0.0 };
                t = ts[j] + f * (ts[j + 1] - ts[j]);
                break;
            }
        }
        let mut l = family(t);
        l.elo = e;
        println!(
            "    Level {{ elo: {}, depth: {}, nodes: {}, sigma: {}, random_pm: {}, ms: 0 }},",
            l.elo, l.depth, l.nodes, l.sigma, l.random_pm
        );
    }
}
