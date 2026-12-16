//! The proof that the gates can say NO.
//!
//! Each recipe has one `good.json`. Each file in `bad/` is a JSON Merge Patch (RFC 7386) that breaks one thing.
//! Its name is the set of shapes that must refuse it: `a.json` means exactly `a`; `a+b.json` means exactly `a`
//! and `b`; anything after `--` is a label. Files in `warn/` must conform and must print those warnings.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

fn recipes() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("recipes");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    dirs
}

fn cases(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries.map(|e| e.unwrap().path()).collect();
    files.sort();
    files
}

fn expected(case: &Path) -> BTreeSet<String> {
    let stem = case.file_stem().unwrap().to_string_lossy().to_string();
    let names = stem.split("--").next().unwrap();
    names.split('+').map(str::to_string).collect()
}

struct Verdict {
    code: i32,
    violations: BTreeSet<String>,
    warnings: BTreeSet<String>,
    text: String,
}

fn judge(recipe: &Path, patch: Option<&Path>) -> Verdict {
    let name = recipe.file_name().unwrap().to_str().unwrap();
    let input = recipe.join("good.json");
    let nt =
        pv_cookbook::facts(name, &input, patch).unwrap_or_else(|e| panic!("{name} {patch:?}: {e}"));
    let label = patch.map_or("good".into(), |p| {
        p.file_stem().unwrap().to_string_lossy().to_string()
    });
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{label}.nt"));
    std::fs::write(&out, nt).unwrap();
    let pv = std::env::var("PV").unwrap_or_else(|_| "pv".into());
    let run = Command::new(pv)
        .arg("shape-validate")
        .arg(&out)
        .arg("--shapes")
        .arg(recipe.join("shapes.yaml"))
        .output()
        .expect("pv is installed: make setup");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let named = |severity: &str| {
        text.lines()
            .filter_map(|l| {
                l.strip_prefix(severity)?
                    .split(' ')
                    .nth(1)
                    .map(str::to_string)
            })
            .collect()
    };
    Verdict {
        code: run.status.code().unwrap_or(-1),
        violations: named("Violation"),
        warnings: named("Warning"),
        text,
    }
}

#[test]
fn there_are_five_recipes() {
    assert_eq!(recipes().len(), 5);
}

#[test]
fn every_good_input_passes_with_no_warning() {
    for r in recipes() {
        let v = judge(&r, None);
        assert_eq!(v.code, 0, "{}: {}", r.display(), v.text);
        assert!(v.warnings.is_empty(), "{}: {}", r.display(), v.text);
    }
}

#[test]
fn every_bad_input_is_refused_by_exactly_the_shapes_it_names() {
    for r in recipes() {
        for case in cases(&r.join("bad")) {
            let v = judge(&r, Some(&case));
            assert_eq!(v.code, 1, "{}: {}", case.display(), v.text);
            assert_eq!(
                v.violations,
                expected(&case),
                "{}: {}",
                case.display(),
                v.text
            );
        }
    }
}

#[test]
fn every_warning_input_conforms_and_prints_the_warning() {
    for r in recipes() {
        for case in cases(&r.join("warn")) {
            let v = judge(&r, Some(&case));
            assert_eq!(v.code, 0, "{}: {}", case.display(), v.text);
            assert_eq!(
                v.warnings,
                expected(&case),
                "{}: {}",
                case.display(),
                v.text
            );
        }
    }
}

/// A shape nothing has ever broken is a shape nobody has tested.
#[test]
fn every_shape_has_a_planted_defect() {
    for r in recipes() {
        let yaml = std::fs::read_to_string(r.join("shapes.yaml")).unwrap();
        let declared: BTreeSet<String> = yaml
            .lines()
            .filter_map(|l| l.strip_prefix("  - id: ").map(|s| s.trim().to_string()))
            .collect();
        let mut broken = BTreeSet::new();
        for dir in ["bad", "warn"] {
            for case in cases(&r.join(dir)) {
                broken.extend(expected(&case));
            }
        }
        assert!(!declared.is_empty(), "{}", r.display());
        assert_eq!(declared, broken, "{}", r.display());
    }
}

#[test]
fn facts_are_deterministic() {
    for r in recipes() {
        let name = r.file_name().unwrap().to_str().unwrap().to_string();
        let once = pv_cookbook::facts(&name, &r.join("good.json"), None).unwrap();
        let twice = pv_cookbook::facts(&name, &r.join("good.json"), None).unwrap();
        assert_eq!(once, twice);
    }
}

/// An input the extractor cannot read must stop the line, not produce an empty graph.
#[test]
fn unreadable_input_is_an_error() {
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR")).join("broken.json");
    std::fs::write(&tmp, "{ not json").unwrap();
    for r in recipes() {
        let name = r.file_name().unwrap().to_str().unwrap().to_string();
        assert!(pv_cookbook::facts(&name, &tmp, None).is_err());
        std::fs::write(&tmp, "{}").unwrap();
        assert!(
            pv_cookbook::facts(&name, &tmp, None).is_err(),
            "{name} accepts {{}}"
        );
        std::fs::write(&tmp, "{ not json").unwrap();
    }
    assert!(pv_cookbook::facts("99-nope", &tmp, None).is_err());
}

/// Facts the rules cannot do without. If the extractor ever stops writing one, pv must refuse the graph.
const NEEDED: &[(&str, &[&str])] = &[
    (
        "01-style-lock",
        &[
            "style/proseSha",
            "style/kelvinMin",
            "style/kelvinMax",
            "style/lightFrom",
            "style/playbackFps",
            "style/captureFpsMin",
            "style/cameraMove",
            "style/anchor",
        ],
    ),
    (
        "02-model-ports",
        &["port/anchorWanted", "port/refsWithoutRole"],
    ),
    (
        "03-continuity",
        &[
            "story/usesStyle",
            "story/anchorWanted",
            "story/stillApproved",
            "story/order",
        ],
    ),
    (
        "04-look-check",
        &[
            "look/aspect",
            "look/coolShare",
            "look/darkShare",
            "look/grain",
            "look/paletteDistance",
        ],
    ),
    (
        "05-beat-edit",
        &[
            "edit/start",
            "edit/asset",
            "clip edit/framesOffBeat",
            "leak edit/framesOffBeat",
            "edit/beatInBar",
            "edit/beatInCycle",
        ],
    ),
];

/// One thing to judge, and the shapes that must fire. `None`: at least one violation, whichever it is.
struct Case {
    nt: PathBuf,
    violations: Option<BTreeSet<String>>,
    warnings: BTreeSet<String>,
}

fn all_cases(recipe: &Path) -> Vec<Case> {
    let name = recipe.file_name().unwrap().to_str().unwrap();
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("mutants")
        .join(name);
    std::fs::create_dir_all(&tmp).unwrap();
    let mut out = Vec::new();
    let mut add = |label: String, nt: String, violations, warnings| {
        let path = tmp.join(format!("{label}.nt"));
        std::fs::write(&path, nt).unwrap();
        out.push(Case {
            nt: path,
            violations,
            warnings,
        });
    };
    let input = recipe.join("good.json");
    let good = pv_cookbook::facts(name, &input, None).unwrap();
    add(
        "good".into(),
        good.clone(),
        Some(BTreeSet::new()),
        BTreeSet::new(),
    );
    for (dir, is_bad) in [("bad", true), ("warn", false)] {
        for case in cases(&recipe.join(dir)) {
            let nt = pv_cookbook::facts(name, &input, Some(&case)).unwrap();
            let label = case.file_stem().unwrap().to_string_lossy().to_string();
            let (names, none) = (expected(&case), BTreeSet::new());
            let (v, w) = if is_bad { (names, none) } else { (none, names) };
            add(label, nt, Some(v), w);
        }
    }
    let needed = NEEDED.iter().find(|(r, _)| *r == name).unwrap().1;
    for entry in needed {
        // "clip edit/x" is the fact `edit/x` of clips only.
        let (subject, fact) = entry.split_once(' ').unwrap_or(("", entry));
        // Cut the matching `equals` partner too: two missing sets are equal, and only `minCount` can see that.
        let partner = match fact {
            "style/anchor" => "style/anchorInProse",
            "style/proseSha" => "style/approvedSha",
            "port/anchorWanted" => "port/anchorFound",
            "story/anchorWanted" => "story/anchorFound",
            "story/usesStyle" => "story/lockedStyle",
            "story/order" => "story/place",
            same => same,
        };
        let cut = |l: &&str| {
            let names = |f: &str| l.contains(&format!("/{f}> "));
            let here = subject.is_empty() || l.contains(&format!("/{subject}/"));
            !(here && (names(fact) || names(partner)))
        };
        let nt: String = good.lines().filter(cut).map(|l| format!("{l}\n")).collect();
        assert_ne!(nt, good, "{name} never writes {fact}");
        add(
            format!("without-{}", entry.replace(['/', ' '], "-")),
            nt,
            None,
            BTreeSet::new(),
        );
    }
    out
}

fn fires(shapes: &Path, case: &Case) -> bool {
    let pv = std::env::var("PV").unwrap_or_else(|_| "pv".into());
    let run = Command::new(pv)
        .arg("shape-validate")
        .arg(&case.nt)
        .arg("--shapes")
        .arg(shapes)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&run.stdout).to_string();
    let named = |severity: &str| -> BTreeSet<String> {
        text.lines()
            .filter_map(|l| {
                l.strip_prefix(severity)?
                    .split(' ')
                    .nth(1)
                    .map(str::to_string)
            })
            .collect()
    };
    assert_ne!(
        run.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let violations = named("Violation");
    match &case.violations {
        Some(want) => *want == violations && case.warnings == named("Warning"),
        None => run.status.code() == Some(1),
    }
}

/// Every way to make one constraint in a line say nothing. It becomes `maxCount: 999`, not a gap: pv refuses a
/// branch with no constraint at all, and that refusal would look like a catch.
fn weaker(line: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (at, _) in line.match_indices("{ path: ") {
        let end = line[at..].find(" }").map_or(line.len(), |e| at + e);
        let mut cuts: Vec<usize> = line[at..end]
            .match_indices(", ")
            .map(|(i, _)| at + i)
            .filter(|i| {
                let rest = &line[i + 2..end];
                rest.trim_start_matches(|c: char| c.is_alphabetic())
                    .starts_with(": ")
            })
            .collect();
        cuts.push(end);
        for w in cuts.windows(2) {
            let what = &line[w[0] + 2..w[1]];
            if !what.starts_with("severity") {
                let rest = [&line[at..w[0]], &line[w[1]..end]].concat();
                let filler = if rest.contains("maxCount: ") {
                    ""
                } else {
                    ", maxCount: 999"
                };
                let changed = format!("{}{filler}{}", &line[..w[0]], &line[w[1]..]);
                out.push((what.to_string(), changed));
            }
        }
    }
    out
}

/// Delete each constraint in turn. Some case must notice. A rule no case can miss is a rule with no proof.
#[test]
fn every_constraint_is_load_bearing() {
    let (mut tried, mut survivors) = (0, Vec::new());
    for r in recipes() {
        let name = r.file_name().unwrap().to_str().unwrap().to_string();
        let cases = all_cases(&r);
        let source = r.join("shapes.yaml");
        for c in &cases {
            assert!(fires(&source, c), "{}", c.nt.display());
        }
        let yaml = std::fs::read_to_string(&source).unwrap();
        let lines: Vec<&str> = yaml.lines().collect();
        let mutant = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-mutant.yaml"));
        for (i, line) in lines.iter().enumerate() {
            for (what, changed) in weaker(line) {
                let mut copy = lines.clone();
                copy[i] = &changed;
                std::fs::write(&mutant, copy.join("\n")).unwrap();
                tried += 1;
                if cases.iter().all(|c| fires(&mutant, c)) {
                    survivors.push(format!("{name}:{} {what}", i + 1));
                }
            }
        }
    }
    println!("{tried} constraints deleted, {} unnoticed", survivors.len());
    assert!(tried > 100, "only {tried} constraints found");
    assert!(survivors.is_empty(), "{survivors:#?}");
}
