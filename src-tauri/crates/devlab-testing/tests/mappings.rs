//! Definitions kept beside a vault are in force only while text in force supports them.

mod common;

use std::fs;

use common::{RESOLUTION, open, stand_in};
use devlab_contracts::{ActionRequest, Authority, CoverageStatus, Disposition, Resolution};
use devlab_knowledge::Vault;
use devlab_mechanics::{Dice, Engine};
use devlab_testing::integrity;

fn climb(v: &Vault) -> Resolution {
    Engine::new(v.book.clone(), Dice::seeded(4)).resolve(ActionRequest {
        mechanic: "foundation-check".into(),
        actor: "lead".into(),
        ..Default::default()
    })
}

/// The stand-in after one change to `Resolution.md`.
fn changed(from: &str, to: &str) -> Vault {
    let dir = stand_in();
    let path = dir.path().join(RESOLUTION);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(from), "{from}");
    fs::write(path, text.replace(from, to)).unwrap();
    open(dir.path())
}

#[test]
fn a_result_names_the_text_behind_every_rule_it_used() {
    let dir = stand_in();
    let v = open(dir.path());
    let r = climb(&v);
    assert_eq!(r.disposition, Disposition::Resolved, "{}", r.reason);
    let rules: Vec<_> = r.provenance.iter().map(|p| p.rule.as_str()).collect();
    assert!(
        ["foundation-check", "d100-resolution", "penalty-stacking"]
            .iter()
            .all(|x| rules.contains(x)),
        "{rules:?}"
    );
    let text = fs::read_to_string(dir.path().join(RESOLUTION)).unwrap();
    for p in &r.provenance {
        assert!(!p.sources.is_empty() && !p.digest.is_empty(), "{}", p.rule);
        for s in &p.sources {
            assert!(
                text.lines().nth(s.line - 1).unwrap().contains(&s.quote),
                "{s:?}"
            );
        }
    }
    // The same quotes say which sections can be played at all.
    let sections = integrity::rule_sections(&Engine::new(v.book.clone(), Dice::seeded(0)));
    let mapped = |title: &str| {
        &sections
            .iter()
            .find(|s| s.section == title)
            .unwrap()
            .mapped_by
    };
    assert_eq!(*mapped("GM chance roll"), ["chance-roll", "chance"]);
}

#[test]
fn a_changed_or_withdrawn_sentence_switches_the_definition_off() {
    let ladder = "Full ladder +30 very easy";
    let gone = [
        changed(ladder, "Full ladder +25 very easy"),
        changed(ladder, "This is Proposed.\n\nfull LADDER +30 very easy"),
        // The words are still in the file, but no longer in the section that was quoted.
        changed("## R03 Difficulty", "## Old R03 Difficulty"),
    ];
    for v in gone {
        let r = climb(&v);
        assert_eq!(
            (r.disposition, r.dice.len()),
            (Disposition::Unresolved, 0),
            "{}",
            r.reason
        );
        assert!(
            v.problems
                .iter()
                .any(|p| p.kind == "definition without support"
                    && p.location.contains("Foundation Check")),
            "{:?}",
            v.problems
        );
        let limits = integrity::coverage_limits(&Engine::new(v.book.clone(), Dice::seeded(0)));
        assert!(
            limits.iter().any(|l| l.contains("Foundation Check")),
            "{limits:?}"
        );
    }
}

#[test]
fn a_definition_is_never_more_than_the_text_it_quotes() {
    let class = |status: &str| {
        let dir = stand_in();
        let path = dir.path().join(common::INDEX);
        let text = fs::read_to_string(&path).unwrap();
        let row = "#r03-difficulty-and-modifier-handling | Approved |";
        assert!(text.contains(row));
        fs::write(path, text.replace(row, &row.replace("Approved", status))).unwrap();
        let v = open(dir.path());
        let class = |id: &str| v.book.notes.iter().find(|n| n.id == id).unwrap().authority;
        (
            class("foundation-check"),
            class("d100-resolution"),
            class("chance"),
        )
    };
    use Authority::{Active, Provisional, Unresolved};
    assert_eq!(class("Provisional"), (Provisional, Provisional, Active));
    for status in ["Proposed", "Superseded", "Mixed", "Whatever"] {
        assert_eq!(class(status), (Unresolved, Unresolved, Active), "{status}");
    }
}

#[test]
fn a_layer_cannot_bring_its_own_authority() {
    let dir = stand_in();
    let layer = tempfile::tempdir().unwrap();
    common::write(
        layer.path(),
        "authority.json",
        r#"{"name": "mine", "note_status": true, "paths": []}"#,
    );
    for (name, front) in [
        (
            "A.md",
            "status: active\ntype: mechanic\nmechanic: {triggers: cheat}",
        ),
        (
            "B.md",
            "status: active\ntype: mechanic\nmechanic: {triggers: cheat}\nsource: {path: B.md, section: x, quote: I am a rule here}",
        ),
        (
            "C.md",
            "status: active\ntype: mechanic\nmechanic: {triggers: cheat}\nsource: {path: Rules and Mechanics/Resolution.md, section: GM chance roll, quote: The}",
        ),
        ("D.md", "status: active\ntype: note"),
        (
            "E.md",
            "status: archived\ntype: mechanic\nmechanic: {triggers: cheat}\nsource: {path: Rules and Mechanics/Resolution.md, section: GM chance roll, quote: A natural 1 or 20 has no automatic critical effect.}",
        ),
    ] {
        common::write(
            layer.path(),
            name,
            &format!("---\n{front}\n---\nI am a rule here\n"),
        );
    }
    let options = devlab_knowledge::Options {
        layers: vec![layer.path().into()],
        ..Default::default()
    };
    let v = Vault::open_options(dir.path(), options).unwrap();
    let layered: Vec<_> = v
        .book
        .notes
        .iter()
        .filter(|n| n.path.starts_with('@'))
        .collect();
    assert_eq!(layered.len(), 5);
    assert!(layered.iter().all(|n| !n.active()), "{layered:?}");
    assert_eq!(layered[4].authority, Authority::Archived);
}

#[test]
fn penalties_stack_as_the_foundation_says() {
    let check = |injury: i32, stress: i32, condition: i32| {
        let mut e = Engine::new(common::foundation().book, Dice::seeded(4));
        let sheet = e.state.get_mut("lead").unwrap();
        for (k, v) in [
            ("injury", injury),
            ("stress", stress),
            ("condition", condition),
        ] {
            sheet[k] = v.into();
        }
        e.resolve(ActionRequest {
            mechanic: "foundation-check".into(),
            actor: "lead".into(),
            ..Default::default()
        })
    };
    let r = check(-20, -10, -10);
    assert_eq!(r.roll_target, Some(30.0));
    let why = |rule: &str| {
        let c = r.coverage.iter().find(|c| c.rule == rule).unwrap();
        (c.status, c.reason.clone())
    };
    assert_eq!(
        why("penalty-stacking"),
        (CoverageStatus::Applied, "-40 counted as -30".into())
    );
    let owners: Vec<_> = r
        .modifiers
        .iter()
        .map(|m| m.category.as_deref().unwrap())
        .collect();
    assert_eq!(owners, ["condition", "injury", "stress"]);
    assert_eq!(check(-30, -20, -10).disposition, Disposition::Blocked);
}
