//! Recipe 04: what can be measured in a finished frame. Colour, shadow, grain, shape. Not taste.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use crate::input::{map, text, Input};
use crate::nt::Facts;

const BINS: usize = 8 * 8 * 8;

struct Look {
    width: u32,
    height: u32,
    cool: f64,
    dark: f64,
    grain: f64,
    colours: Vec<f64>,
}

/// An 8-bit RGB or RGBA PNG, as RGB.
fn read_png(path: &Path) -> Result<(u32, u32, Vec<[u8; 3]>), String> {
    let fail = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let mut decoder = png::Decoder::new(BufReader::new(File::open(path).map_err(|e| fail(&e))?));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| fail(&e))?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| fail(&e))?;
    let step = match info.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        other => return Err(fail(&format!("{other:?} is not a colour image"))),
    };
    let pixels = buf[..info.buffer_size()]
        .chunks_exact(step)
        .map(|p| [p[0], p[1], p[2]])
        .collect();
    Ok((info.width, info.height, pixels))
}

fn luma(p: [u8; 3]) -> f64 {
    0.2126 * f64::from(p[0]) + 0.7152 * f64::from(p[1]) + 0.0722 * f64::from(p[2])
}

#[allow(clippy::cast_precision_loss)]
fn measure(path: &Path) -> Result<Look, String> {
    let (width, height, px) = read_png(path)?;
    let w = width as usize;
    if w < 3 || height < 3 {
        return Err(format!("{}: too small to measure", path.display()));
    }
    let share = |n: usize, of: usize| n as f64 / of.max(1) as f64;
    // Cool: blue clearly above red, in a pixel bright enough to read as a colour.
    let is_cool = |p: &&[u8; 3]| p[2] > p[0].saturating_add(16) && luma(**p) >= 32.0;
    let mut colours = vec![0.0; BINS];
    for p in &px {
        let bin = p.iter().fold(0, |b, c| b * 8 + usize::from(c >> 5));
        colours[bin] += 1.0 / px.len() as f64;
    }
    // Grain: how far a pixel sits from the mean of its left and right neighbours. The median, so that a few
    // hard edges do not read as grain.
    let mut rough: Vec<f64> = px
        .chunks_exact(w)
        .flat_map(|row| row.windows(3))
        .map(|t| (luma(t[1]) - (luma(t[0]) + luma(t[2])) / 2.0).abs())
        .collect();
    rough.sort_by(f64::total_cmp);
    Ok(Look {
        width,
        height,
        cool: share(px.iter().filter(is_cool).count(), px.len()),
        dark: share(px.iter().filter(|p| luma(**p) < 32.0).count(), px.len()),
        grain: rough[rough.len() / 2],
        colours,
    })
}

/// 0 is the same spread of colours, 1 is nothing in common.
fn distance(a: &Look, b: &Look) -> f64 {
    let gaps = a.colours.iter().zip(&b.colours).map(|(x, y)| (x - y).abs());
    gaps.sum::<f64>() / 2.0
}

pub fn facts(input: &Input, out: &mut Facts) -> Result<(), String> {
    let reference = measure(&input.path(text(&input.json, "/reference")?))?;
    let mut frames = Vec::new();
    for (id, file) in map(&input.json, "/frames")? {
        frames.push((id, measure(&input.path(text(file, "")?))?));
    }
    for (id, look) in &frames {
        let f = &format!("frame:{id}");
        out.is_a(f, "look:Frame");
        out.decimal(
            f,
            "look:aspect",
            f64::from(look.width) / f64::from(look.height),
        );
        out.decimal(f, "look:coolShare", look.cool);
        out.decimal(f, "look:darkShare", look.dark);
        out.decimal(f, "look:grain", look.grain);
        out.decimal(f, "look:paletteDistance", distance(look, &reference));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(bin: usize) -> Look {
        let mut colours = vec![0.0; BINS];
        colours[bin] = 1.0;
        Look {
            width: 1,
            height: 1,
            cool: 0.0,
            dark: 0.0,
            grain: 0.0,
            colours,
        }
    }

    #[test]
    fn distance_runs_from_zero_to_one() {
        assert!(distance(&flat(3), &flat(3)).abs() < 1e-9);
        assert!((distance(&flat(3), &flat(4)) - 1.0).abs() < 1e-9);
    }
}
