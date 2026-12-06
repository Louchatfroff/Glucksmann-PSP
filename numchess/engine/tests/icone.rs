mod common;

use common::png;
use numchess_engine::board::*;
use numchess_engine::ui::Sprites;


#[test]
#[ignore]
fn generer_icone() {
    let mut spr = Box::new(Sprites::new());
    spr.build();
    let mut small = [0u16; 24 * 24];
    spr.paint(&mut small, 24, make_piece(WHITE, KING));
    let (w, h) = (55usize, 56usize);
    let mut rgb = vec![0u8; w * h * 3];
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 3;
            let shade = 40 + (y * 50 / h) as u8;
            rgb[i] = shade / 2;
            rgb[i + 1] = shade;
            rgb[i + 2] = 120 + shade;
        }
    }
    for y in 0..48 {
        for x in 0..48 {
            let c = small[(y / 2) * 24 + x / 2];
            if c != 0 {
                let (px, py) = (x + 3, y + 4);
                let i = (py * w + px) * 3;
                rgb[i] = (((c >> 11) & 31) << 3) as u8;
                rgb[i + 1] = (((c >> 5) & 63) << 2) as u8;
                rgb[i + 2] = ((c & 31) << 3) as u8;
            }
        }
    }
    let out = std::env::var("NC_ICON").expect("NC_ICON");
    std::fs::write(out, png(w, h, &rgb, 1)).unwrap();
}