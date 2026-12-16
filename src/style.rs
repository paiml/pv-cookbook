//! Recipe 01: the style card. The prose is hashed, never judged. The numbers are checked against each other.

use sha2::{Digest, Sha256};

use crate::input::{int, list, text, texts, Input};
use crate::nt::Facts;
use crate::text::anchors;

pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn facts(input: &Input, out: &mut Facts) -> Result<(), String> {
    let j = &input.json;
    let s = &format!("style:{}", text(j, "/id")?);
    let prose_bytes = input.bytes(text(j, "/prose/file")?)?;
    let prose = String::from_utf8_lossy(&prose_bytes);
    out.is_a(s, "style:Style");
    out.text(s, "style:proseSha", &sha256(&prose_bytes));
    out.text(s, "style:approvedSha", text(j, "/prose/approved_sha256")?);

    for (field, name) in [
        ("/light/kelvin_min", "style:kelvinMin"),
        ("/light/kelvin_max", "style:kelvinMax"),
        ("/motion/playback_fps", "style:playbackFps"),
        ("/motion/capture_fps_min", "style:captureFpsMin"),
        ("/motion/capture_fps_max", "style:captureFpsMax"),
    ] {
        out.int(s, name, int(j, field)?.into());
    }
    out.text(s, "style:lightFrom", text(j, "/light/from")?);

    // One camera move for the whole film. The style and each scene may name it; a second name is a conflict.
    out.text(s, "style:cameraMove", text(j, "/motion/camera")?);
    for scene in list(j, "/scenes")? {
        out.text(s, "style:cameraMove", text(scene, "/camera")?);
    }

    let wanted = anchors(j, "/anchors")?;
    for a in &wanted {
        out.text(s, "style:anchor", &a.id);
        if a.said_in(&prose) {
            out.text(s, "style:anchorInProse", &a.id);
        }
    }
    // A word the style bans must not be a word it asks for. The prose itself is not searched: "avoid gimbal
    // moves" names the gimbal in order to ban it.
    for banned in texts(j, "/never_say")? {
        if wanted.iter().any(|a| a.asks_for(banned)) {
            out.text(s, "style:bannedButWanted", banned);
        }
    }
    Ok(())
}
