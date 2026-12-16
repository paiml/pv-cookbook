//! Recipe 05: cuts on the beat, in whole frames. All arithmetic is on integers, so nothing drifts.

use serde_json::Value;

use crate::input::{get, int, list, map, text, Input};
use crate::nt::Facts;

/// Frames per beat, as a fraction: `fps * 60 / bpm`.
struct Grid {
    num: i128,
    den: i128,
    downbeat: i128,
}

/// `24`, `84.5` or `"24000/1001"` as a fraction above zero.
fn fraction(v: &Value, pointer: &str) -> Result<(i128, i128), String> {
    let raw = get(v, pointer)?;
    let s = raw.as_str().map_or_else(|| raw.to_string(), Into::into);
    let bad = || format!("`{pointer}`: `{s}` is not a number above 0 (and below a million)");
    let whole = |x: &str| {
        x.parse::<i128>()
            .ok()
            .filter(|n| (0..1_000_000_000).contains(n))
    };
    let (n, d) = if let Some((n, d)) = s.split_once('/') {
        (whole(n).ok_or_else(bad)?, whole(d).ok_or_else(bad)?)
    } else {
        let (a, b) = s.split_once('.').unwrap_or((&s, ""));
        let places = u32::try_from(b.len())
            .ok()
            .filter(|p| *p <= 3)
            .ok_or_else(bad)?;
        (
            whole(&format!("{a}{b}")).ok_or_else(bad)?,
            10i128.pow(places),
        )
    };
    if n > 0 && d > 0 {
        Ok((n, d))
    } else {
        Err(bad())
    }
}

/// `a / b` to the nearest whole number, halves up. `b` is above zero.
fn round(a: i128, b: i128) -> i128 {
    (2 * a + b).div_euclid(2 * b)
}

impl Grid {
    /// The frame nearest to beat `k` (0 is the downbeat).
    fn frame(&self, k: i128) -> i128 {
        self.downbeat + round(k * self.num, self.den)
    }
    /// The beat nearest to `frame`, and how many frames away it is.
    fn nearest(&self, frame: i128) -> (i128, i128) {
        let k = round((frame - self.downbeat) * self.den, self.num);
        (k, (frame - self.frame(k)).abs())
    }
}

pub fn facts(input: &Input, out: &mut Facts) -> Result<(), String> {
    let j = &input.json;
    let (fps, bpm) = (fraction(j, "/fps")?, fraction(j, "/bpm")?);
    let grid = Grid {
        num: fps.0 * 60 * bpm.1,
        den: fps.1 * bpm.0,
        downbeat: int(j, "/downbeat_frame")?.into(),
    };
    let positive =
        |p: &str| int(j, p).and_then(|n| (n > 0).then_some(n).ok_or(format!("`{p}` < 1")));
    let per_bar: i128 = positive("/beats_per_bar")?.into();
    let per_cycle = per_bar * i128::from(positive("/bars_per_cycle")?);

    for (id, a) in map(j, "/assets")? {
        out.is_a(&format!("asset:{id}"), "edit:Asset");
        out.text(&format!("asset:{id}"), "edit:file", text(a, "")?);
    }
    let mut seen: Vec<(String, &str, i64, i64)> = Vec::new();
    for (id, clip) in map(j, "/clips")? {
        let c = format!("clip:{id}");
        let (track, start, end) = (
            text(clip, "/track")?,
            int(clip, "/start")?,
            int(clip, "/end")?,
        );
        out.is_a(&c, "edit:Clip");
        out.link(
            &c,
            "edit:asset",
            &format!("asset:{}", text(clip, "/asset")?),
        );
        out.int(&c, "edit:start", start.into());
        out.int(&c, "edit:end", end.into());
        for (other, _, s, e) in seen.iter().filter(|o| o.1 == track) {
            if start < *e && *s < end {
                out.link(&c, "edit:overlaps", other);
            }
        }
        // The opening clip is not a cut. Sound may start anywhere.
        if track.starts_with('V') && start > 0 {
            let (beat, off) = grid.nearest(start.into());
            out.is_a(&c, "edit:Cut");
            out.int(&c, "edit:framesOffBeat", off);
            out.int(&c, "edit:beatInBar", beat.rem_euclid(per_bar) + 1);
        }
        seen.push((c, track, start, end));
    }
    for leak in list(j, "/light_leaks")? {
        let at = int(leak, "")?;
        let (beat, off) = grid.nearest(at.into());
        let l = format!("leak:{at}");
        out.is_a(&l, "edit:Leak");
        out.int(&l, "edit:framesOffBeat", off);
        out.int(&l, "edit:beatInCycle", beat.rem_euclid(per_cycle) + 1);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SLOW: Grid = Grid {
        num: 24 * 60,
        den: 84,
        downbeat: 0,
    };

    #[test]
    fn at_84_bpm_and_24_fps_a_beat_is_not_a_whole_number_of_frames() {
        let frames: Vec<i128> = (0..8).map(|k| SLOW.frame(k)).collect();
        assert_eq!(frames, [0, 17, 34, 51, 69, 86, 103, 120]);
    }

    /// "start is a multiple of fps*60/bpm" refuses 6 of every 7 correct cuts at this tempo.
    #[test]
    fn the_simple_multiple_rule_refuses_good_cuts() {
        let simple = |f: i128| (f * 84) % (24 * 60) == 0;
        let pass = (0..70).filter(|k| simple(SLOW.frame(*k))).count();
        assert_eq!(pass, 10);
        assert!((0..70).all(|k| SLOW.nearest(SLOW.frame(k)) == (k, 0)));
    }

    /// No drift: a thousand beats in, the grid is still within half a frame of the true time.
    #[test]
    fn the_grid_never_drifts() {
        for k in -1000..1000 {
            let error = (SLOW.frame(k) * 84 - k * 1440).abs();
            assert!(2 * error <= 84, "beat {k}");
        }
    }

    #[test]
    fn tempo_is_read_exactly_or_not_at_all() {
        let v = json!({"a": 84.5, "b": "24000/1001", "c": 0, "d": -3, "e": "fast", "f": "1/0"});
        assert_eq!(fraction(&v, "/a"), Ok((845, 10)));
        assert_eq!(fraction(&v, "/b"), Ok((24000, 1001)));
        for bad in ["/c", "/d", "/e", "/f", "/g"] {
            assert!(fraction(&v, bad).is_err(), "{bad}");
        }
    }
}
