#![allow(dead_code)]

use numchess_engine::board::*;
use numchess_engine::bots::*;
use numchess_engine::search::Searcher;
use std::thread;


pub fn rng(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}


pub fn play(white: &Level, black: &Level, seed: u64) -> f64 {
    let mut b = Box::new(Board::new());
    b.start();
    let mut sw = Box::new(Searcher::new());
    let mut sb = Box::new(Searcher::new());
    sw.seed((seed as u32).wrapping_mul(2654435761) | 1);
    sb.seed((seed as u32).wrapping_mul(40503) ^ 0xABCD);
    let mut st = seed.wrapping_mul(0x9E3779B97F4A7C15) | 1;
    for _ in 0..6 {
        let mut l = [NO_MOVE; 256];
        let n = b.legal_moves(&mut l);
        if n == 0 {
            break;
        }
        let m = l[(rng(&mut st) % n as u64) as usize];
        b.make(m);
    }
    for _ in 0..400 {
        match b.status() {
            Status::Playing => {}
            Status::Checkmate => return if b.side == WHITE { 0.0 } else { 1.0 },
            _ => return 0.5,
        }
        let (s, lvl) = if b.side == WHITE { (&mut sw, white) } else { (&mut sb, black) };
        let m = pick_move(s, &mut b, lvl, 0);
        if m == NO_MOVE || !b.make(m) {
            return 0.5;
        }
    }
    0.5
}


pub fn score(a: &Level, b: &Level, games: usize, base_seed: u64) -> f64 {
    let jobs: Vec<usize> = (0..games).collect();
    let workers = thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let mut total = 0.0;
    for chunk in jobs.chunks(workers) {
        let results: Vec<f64> = thread::scope(|sc| {
            let handles: Vec<_> = chunk
                .iter()
                .map(|&i| {
                    sc.spawn(move || {
                        let seed = base_seed + (i / 2) as u64;
                        if i % 2 == 0 {
                            play(a, b, seed)
                        } else {
                            1.0 - play(b, a, seed)
                        }
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        total += results.iter().sum::<f64>();
    }
    total / games as f64
}


pub fn elo_gap(s: f64) -> f64 {
    let s = s.clamp(0.02, 0.98);
    -400.0 * (1.0 / s - 1.0).log10()
}


pub fn env_usize(name: &str, default: usize) -> usize {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}


pub fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}


pub fn png(w: usize, h: usize, rgb: &[u8], scale: usize) -> Vec<u8> {
    let (sw, sh) = (w * scale, h * scale);
    let mut raw = Vec::with_capacity((sw * 3 + 1) * sh);
    for y in 0..sh {
        raw.push(0);
        for x in 0..sw {
            let i = ((y / scale) * w + x / scale) * 3;
            raw.extend_from_slice(&rgb[i..i + 3]);
        }
    }
    let mut z = vec![0x78, 0x01];
    let mut pos = 0;
    while pos < raw.len() {
        let n = (raw.len() - pos).min(65535);
        z.push(if pos + n == raw.len() { 1 } else { 0 });
        z.extend_from_slice(&(n as u16).to_le_bytes());
        z.extend_from_slice(&(!(n as u16)).to_le_bytes());
        z.extend_from_slice(&raw[pos..pos + n]);
        pos += n;
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &v in &raw {
        a = (a + v as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut chunk = |kind: &[u8; 4], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        out.extend_from_slice(&body);
        out.extend_from_slice(&crc32(&body).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(sw as u32).to_be_bytes());
    ihdr.extend_from_slice(&(sh as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(b"IHDR", &ihdr);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    out
}
