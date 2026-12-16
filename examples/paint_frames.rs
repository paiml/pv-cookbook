//! Paints the test frames of recipe 04: a sun, a sky, a sea and a silhouette, all drawn by arithmetic.
//! `cargo run --example paint_frames -- <dir>`. Same code, same pixels.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

struct Plan {
    name: &'static str,
    size: (u32, u32),
    low: [f64; 3],
    high: [f64; 3],
    grain: f64,
    figure: f64,
    seed: u32,
}

const GOLD: ([f64; 3], [f64; 3]) = ([150.0, 62.0, 18.0], [250.0, 176.0, 74.0]);
const BLUE: ([f64; 3], [f64; 3]) = ([24.0, 62.0, 130.0], [96.0, 168.0, 235.0]);
const ROSE: ([f64; 3], [f64; 3]) = ([140.0, 40.0, 110.0], [235.0, 150.0, 215.0]);

fn plans() -> Vec<Plan> {
    let warm = |name, seed| Plan {
        name,
        size: (192, 108),
        low: GOLD.0,
        high: GOLD.1,
        grain: 18.0,
        figure: 0.24,
        seed,
    };
    let mut blue = warm("blue", 5);
    (blue.low, blue.high) = BLUE;
    let mut rose = warm("rose", 6);
    (rose.low, rose.high) = ROSE;
    vec![
        warm("reference", 1),
        Plan {
            figure: 0.22,
            ..warm("shot-a", 2)
        },
        Plan {
            figure: 0.26,
            ..warm("shot-b", 3)
        },
        Plan {
            size: (144, 108),
            ..warm("four-by-three", 4)
        },
        blue,
        rose,
        Plan {
            grain: 0.0,
            ..warm("clean", 7)
        },
        Plan {
            figure: 0.0,
            ..warm("no-figure", 8)
        },
        Plan {
            size: (256, 108),
            ..warm("scope", 9)
        },
        Plan {
            figure: 0.9,
            ..warm("too-dark", 10)
        },
    ]
}

/// A small fixed random source (xorshift), so the grain is the same on every machine.
fn noise(state: &mut u32) -> f64 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    f64::from(*state) / f64::from(u32::MAX) - 0.5
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn paint(p: &Plan) -> Vec<u8> {
    let (w, h) = p.size;
    let mut state = p.seed * 7919;
    let mut out = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (
                f64::from(x) / f64::from(w) - 0.5,
                f64::from(y) / f64::from(h),
            );
            let glow = (1.0 - (u * u * 4.0 + (v - 0.45) * (v - 0.45) * 3.0)).clamp(0.0, 1.0);
            let figure = u.abs() < p.figure * (0.35 + 0.65 * v) && v > 0.18;
            let grain = noise(&mut state) * p.grain;
            for c in 0..3 {
                let lit = p.low[c] + (p.high[c] - p.low[c]) * glow;
                let base = if figure { lit * 0.06 } else { lit };
                out.push((base + grain).clamp(0.0, 255.0) as u8);
            }
        }
    }
    out
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::args().nth(1).ok_or("usage: paint_frames <dir>")?;
    std::fs::create_dir_all(&dir)?;
    for p in plans() {
        let file = File::create(Path::new(&dir).join(format!("{}.png", p.name)))?;
        let mut encoder = png::Encoder::new(BufWriter::new(file), p.size.0, p.size.1);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header()?.write_image_data(&paint(&p))?;
    }
    Ok(())
}
