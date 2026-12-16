//! Recipe 02: one style, ported to many image models. Measures each request; knows no model's limits.

use serde_json::Value;

use crate::input::{get, list, map, read_json, text, texts, Input};
use crate::nt::Facts;
use crate::text::{anchors, says};

pub fn facts(input: &Input, out: &mut Facts) -> Result<(), String> {
    let style = read_json(&input.path(text(&input.json, "/style")?))?;
    let style_id = format!("style:{}", text(&style, "/id")?);
    let wanted = anchors(&style, "/anchors")?;
    let banned = texts(&style, "/never_say")?;
    out.is_a(&style_id, "port:PortedStyle");

    for (model, request) in map(&input.json, "/requests")? {
        let r = &format!("request:{model}");
        let prompt = text(request, "/prompt")?;
        out.text(&style_id, "port:hasModel", model);
        out.is_a(r, "port:Request");
        out.is_a(r, &format!("port:{model}"));
        for a in &wanted {
            out.text(r, "port:anchorWanted", &a.id);
            if a.said_in(prompt) {
                out.text(r, "port:anchorFound", &a.id);
            }
        }
        for b in banned.iter().filter(|b| says(prompt, b)) {
            out.text(r, "port:bannedWord", b);
        }
        out.count(r, "port:promptChars", prompt.chars().count());
        out.count(r, "port:promptWords", prompt.split_whitespace().count());

        let refs = list(request, "/refs")?;
        let no_role = |x: &&Value| text(x, "/role").map_or(true, |t| t.trim().is_empty());
        out.count(r, "port:refs", refs.len());
        out.count(
            r,
            "port:refsWithoutRole",
            refs.iter().filter(no_role).count(),
        );
        params(r, request, out)?;
    }
    Ok(())
}

fn params(r: &str, request: &Value, out: &mut Facts) -> Result<(), String> {
    let params = get(request, "/params")?
        .as_object()
        .ok_or("`/params` is not a map")?;
    for (name, value) in params {
        out.text(r, "port:paramName", name);
        let p = &format!("port:{name}");
        match value {
            Value::Bool(b) => out.flag(r, p, *b),
            Value::String(s) => out.text(r, p, s),
            Value::Number(n) => match (n.as_i64(), n.as_f64()) {
                (Some(i), _) => out.int(r, p, i.into()),
                (None, Some(f)) => out.decimal(r, p, f),
                _ => return Err(format!("`{name}` is not a number pv can read")),
            },
            Value::Array(_) if name == "color_palette" => palette(r, value, out)?,
            _ => return Err(format!("`{name}` has a shape this recipe does not read")),
        }
        if matches!(name.as_str(), "size" | "image_size") {
            if let Value::String(s) = value {
                size(r, s, out)?;
            }
        }
    }
    Ok(())
}

/// `1K`, `1.5K`, `2K`… is a tier; `1280x720` or `1280*720` is exact pixels; `auto` is neither.
fn size(r: &str, s: &str, out: &mut Facts) -> Result<(), String> {
    if s == "auto" {
        return Ok(());
    }
    if let Some(k) = s.strip_suffix('K') {
        let k: f64 = k.parse().map_err(|_| format!("size `{s}`"))?;
        out.text(r, "port:sizeTier", s);
        #[allow(clippy::cast_possible_truncation)]
        let side = (k * 1024.0) as i128;
        out.int(r, "port:pixels", side * side);
        return Ok(());
    }
    let side = |x: &str| x.parse::<u32>().ok().filter(|n| *n > 0);
    let (w, h) = s
        .split_once(['x', '*'])
        .and_then(|(w, h)| Some((side(w)?, side(h)?)))
        .ok_or(format!("size `{s}` is not a tier or WIDTHxHEIGHT"))?;
    out.text(r, "port:sizeExact", s);
    out.int(r, "port:pixels", i128::from(w) * i128::from(h));
    out.decimal(
        r,
        "port:longOverShort",
        f64::from(w.max(h)) / f64::from(w.min(h)),
    );
    out.int(r, "port:sideMod32", (w % 32 + h % 32).into());
    Ok(())
}

/// The share of each colour, summed in hundredths of a percent so the sum is exact.
fn palette(r: &str, value: &Value, out: &mut Facts) -> Result<(), String> {
    let colours = list(value, "")?;
    let mut sum = 0;
    for c in colours {
        let ratio = text(c, "/ratio")?;
        let (whole, cents) = ratio
            .strip_suffix('%')
            .and_then(|x| x.split_once('.'))
            .filter(|(_, c)| c.len() == 2)
            .ok_or(format!("ratio `{ratio}` is not like 25.00%"))?;
        let n = |x: &str| x.parse::<u16>().map_err(|_| format!("ratio `{ratio}`"));
        sum += i128::from(n(whole)?) * 100 + i128::from(n(cents)?);
        out.text(r, "port:paletteHex", text(c, "/hex")?);
    }
    out.count(r, "port:paletteColours", colours.len());
    out.int(r, "port:paletteSum", sum);
    Ok(())
}
