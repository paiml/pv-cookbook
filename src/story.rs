//! Recipe 03: the same people, in the same look, shot after shot.

use std::collections::BTreeMap;

use crate::input::{int, map, text, texts, Input};
use crate::nt::Facts;
use crate::text::{anchors, Anchor};

pub fn facts(input: &Input, out: &mut Facts) -> Result<(), String> {
    let j = &input.json;
    let locked = text(j, "/style_sha256")?;
    let stills = texts(j, "/approved_stills")?;
    let mut cast: BTreeMap<&str, Vec<Anchor>> = BTreeMap::new();
    for (name, person) in map(j, "/cast")? {
        cast.insert(name, anchors(person, "/anchors")?);
    }

    let mut shots: Vec<_> = map(j, "/shots")?
        .iter()
        .map(|(id, shot)| Ok((int(shot, "/order")?, id, shot)))
        .collect::<Result<_, String>>()?;
    shots.sort_by_key(|(order, id, _)| (*order, *id));

    let mut wearing: BTreeMap<&str, &str> = BTreeMap::new();
    for (place, (order, id, shot)) in (1i64..).zip(&shots) {
        let s = &format!("shot:{id}");
        let prompt = text(shot, "/prompt")?;
        out.is_a(s, "story:Shot");
        out.int(s, "story:order", (*order).into());
        out.int(s, "story:place", place.into());
        out.text(s, "story:lockedStyle", locked);
        out.text(s, "story:usesStyle", text(shot, "/style_sha256")?);
        let still = text(shot, "/starts_from")?;
        out.flag(s, "story:stillApproved", stills.contains(&still));

        for (name, look) in map(shot, "/cast")? {
            let who = cast
                .get(name.as_str())
                .ok_or(format!("shot {id}: `{name}` is not in the cast"))?;
            for a in who {
                let key = format!("{name}/{}", a.id);
                out.text(s, "story:anchorWanted", &key);
                if a.said_in(prompt) {
                    out.text(s, "story:anchorFound", &key);
                }
            }
            let now = text(look, "/wearing")?;
            let before = wearing.insert(name, now);
            let why = look.get("changed_because").and_then(|w| w.as_str());
            if before.is_some_and(|b| b != now) && why.is_none_or(|w| w.trim().is_empty()) {
                out.text(s, "story:unexplainedChange", name);
            }
        }
    }
    Ok(())
}
