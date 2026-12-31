//! Expected values are worked out by hand from the rules text, not copied from the engine.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::path::PathBuf;

use devlab_contracts::{
    ActionRequest, CoverageStatus as Status, DiceRoll, Disposition, Event, Origin, Resolution,
};
use devlab_intelligence::{Provider, Reply};
use devlab_knowledge::Vault;
use devlab_mechanics::{Dice, Engine};
use devlab_testing::{integrity, report, session::Session};
use serde_json::{Value, json};

fn sample() -> Vault {
    Vault::open(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/synthetic-vault"),
    )
    .unwrap()
}

fn dice(rolls: &[(&str, u32)]) -> Dice {
    Dice::replay(rolls.iter().map(|&(d, n)| DiceRoll {
        dice: d.into(),
        rolls: vec![n],
        total: n,
    }))
}

fn engine(rolls: &[(&str, u32)]) -> Engine {
    Engine::new(sample().book, dice(rolls))
}

fn act(e: &mut Engine, mechanic: &str, target: &str, params: &[(&str, &str)]) -> Resolution {
    let params = params.iter().map(|&(k, v)| (k.into(), v.into())).collect();
    e.resolve(ActionRequest {
        mechanic: mechanic.into(),
        actor: "vega".into(),
        target: target.into(),
        params,
    })
}

fn vault(files: &[(&str, &str)]) -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    for (name, front) in files {
        let status = if front.contains("status:") {
            ""
        } else {
            "status: active\n"
        };
        fs::write(
            dir.path().join(name),
            format!("---\n{status}{front}\n---\n"),
        )
        .unwrap();
    }
    let v = Vault::open(dir.path()).unwrap();
    (dir, v)
}

const VEGA: (&str, &str) = (
    "Vega.md",
    "id: vega\ntype: entity\nstats: {hp: 5, might: 3}",
);

#[test]
fn ladder_matches_the_foundation_table() {
    // Foundation Resolution.md, "Effective D100 target 60": 1 / 11 / 18 / 30 / 39 / 1 percent.
    let mut seen = BTreeMap::new();
    for n in 1..=100 {
        let r = act(
            &mut engine(&[("1d100", n)]),
            "skill-check",
            "",
            &[("skill", "tech")],
        );
        assert_eq!(r.roll_target, Some(60.0));
        *seen.entry(r.outcome.unwrap()).or_insert(0) += 1;
    }
    let want = [
        ("critical success", 1),
        ("exceptional success", 11),
        ("strong success", 18),
        ("standard success", 30),
        ("failure", 39),
        ("critical failure", 1),
    ];
    assert_eq!(seen, want.map(|(k, v)| (k.to_string(), v)).into());
}

#[test]
fn attack_applies_conditions_armor_and_cost() {
    let mut e = engine(&[("1d100", 25), ("1d6", 5)]);
    e.state.get_mut("vega").unwrap()["hp"] = json!(6); // exactly half, so Wounded applies
    let r = act(&mut e, "ranged-attack", "drone", &[]);
    assert_eq!(r.roll_target, Some(25.0)); // 55 - 10 wounded - 20 dim light
    assert_eq!(r.outcome.as_deref(), Some("standard success"));
    assert_eq!(e.state["drone"]["hp"], 5); // 9 - (5 harm - 1 armor)
    assert_eq!(e.state["vega"]["ammo"], 5);
}

#[test]
fn refused_actions_change_nothing_and_roll_nothing() {
    let mut e = engine(&[]);
    e.state.get_mut("vega").unwrap()["ammo"] = json!(0);
    let before = e.state.clone();
    for (mechanic, target, want) in [
        ("ranged-attack", "drone", Disposition::Blocked),
        ("ranged-attack", "ghost", Disposition::Invalid),
        ("skill-check", "", Disposition::Invalid), // no skill given
        ("wounded", "drone", Disposition::Invalid),
        ("suppressing-fire", "drone", Disposition::Unresolved), // needs a Morale rule
        ("grapple", "drone", Disposition::Unresolved),
    ] {
        let r = act(&mut e, mechanic, target, &[]);
        assert_eq!(r.disposition, want, "{mechanic}");
        assert_eq!(
            !r.gaps.is_empty(),
            want == Disposition::Unresolved,
            "{mechanic}"
        );
    }
    assert_eq!(e.state, before);
}

#[test]
fn silent_outcome_is_a_gap() {
    let mut e = engine(&[("1d100", 100)]);
    e.state.get_mut("vega").unwrap()["hp"] = json!(7);
    let r = act(&mut e, "first-aid", "vega", &[]);
    assert_eq!(
        r.gaps,
        ["First Aid does not say what happens on: critical failure"]
    );
    assert_eq!(e.state["vega"]["medkits"], 0);
}

#[test]
fn faulty_definitions_are_errors_not_gaps() {
    let cases = [
        (
            "mechanic: {effects: [{do: ['actor.hp -= 1', 'actor.mana -= 1']}]}",
            "actor.mana",
        ),
        ("mechanic: {effcts: []}", "effcts"),
        (
            "mechanic: {effects: [{do: ['drone.hp -= 1']}]}",
            "actor or target",
        ),
        (
            "mechanic: {effects: [{do: ['actor.hp = 1 +']}]}",
            "end of formula",
        ),
        ("mechanic: {resolution: x}", "needs a target"),
    ];
    for (front, why) in cases {
        let (_d, v) = vault(&[
            VEGA,
            ("Burn.md", &format!("id: burn\ntype: mechanic\n{front}")),
        ]);
        let mut e = Engine::new(v.book, Dice::seeded(0));
        let r = act(&mut e, "burn", "", &[]);
        assert_eq!(r.disposition, Disposition::Error, "{front}");
        assert!(r.reason.contains(why), "{front}: {}", r.reason);
        assert!(r.gaps.is_empty() && r.changes.is_empty());
        assert_eq!(e.state["vega"]["hp"], 5, "{front}");
    }
}

#[test]
fn faulty_condition_stops_play_instead_of_being_skipped() {
    let (_d, v) = vault(&[
        VEGA,
        (
            "Rest.md",
            "id: rest\ntype: mechanic\nmechanic: {effects: {do: actor.hp += 1}}",
        ),
        (
            "Sick.md",
            "id: sick\ntype: condition\ncondition: {wen: 'true'}",
        ),
    ]);
    let r = act(&mut Engine::new(v.book, Dice::seeded(0)), "rest", "", &[]);
    assert_eq!(r.disposition, Disposition::Error);
    assert!(r.reason.contains("wen"));
}

#[test]
fn inactive_and_conflicting_rules_are_not_used() {
    let rule = "type: mechanic\nmechanic: {}";
    let (_d, v) = vault(&[
        VEGA,
        ("Old.md", &format!("status: archived\n{rule}")),
        ("A.md", &format!("id: twin\n{rule}")),
        ("B.md", &format!("id: twin\n{rule}")),
    ]);
    let mut e = Engine::new(v.book, Dice::seeded(0));
    let old = act(&mut e, "old", "", &[]);
    assert_eq!(
        (old.disposition, old.coverage[0].status),
        (Disposition::Unresolved, Status::Missing)
    );
    let twin = act(&mut e, "twin", "", &[]);
    assert_eq!(
        (twin.disposition, twin.coverage[0].status),
        (Disposition::Unresolved, Status::Contradiction)
    );
}

#[test]
fn other_dice_systems_work() {
    let (_d, v) = vault(&[
        VEGA,
        (
            "D20.md",
            "id: d20\ntype: resolution\nresolution: {roll: 1d20 + actor.might, outcomes: [{name: hit, when: roll >= goal, success: true}, {name: miss, when: roll < goal, success: false}]}",
        ),
        (
            "Lift.md",
            "id: lift\ntype: mechanic\nmechanic: {triggers: lift, resolution: d20, target: 15, effects: [{outcome: [hit, miss]}]}",
        ),
    ]);
    assert_eq!(
        integrity::check(&Engine::new(v.book.clone(), Dice::seeded(0))),
        []
    );
    let mut e = Engine::new(v.book, dice(&[("1d20", 12), ("1d20", 11)]));
    let got: Vec<_> = (0..2)
        .map(|_| act(&mut e, "lift", "", &[]).outcome.unwrap())
        .collect();
    assert_eq!(got, ["hit", "miss"]);
}

#[test]
fn integrity_check_finds_exactly_the_planted_holes() {
    let found: Vec<_> = integrity::check(&engine(&[]))
        .into_iter()
        .map(|i| (i.kind, i.location))
        .collect();
    let want = [
        ("missing dependency", "Rules/Combat/Suppressing Fire.md"),
        ("undefined outcome", "Rules/First Aid.md"),
    ];
    assert_eq!(found, want.map(|(a, b)| (a.to_string(), b.to_string())));
}

#[test]
fn integrity_check_finds_misspelled_values() {
    let (_d, v) = vault(&[
        VEGA,
        (
            "Hit.md",
            "type: mechanic\nmechanic: {triggers: hit, requires: {when: actor.hpp > 0}, effects: [{do: ['harm = 1d6', 'actor.hp -= hram']}]}",
        ),
    ]);
    let found = integrity::check(&Engine::new(v.book, Dice::seeded(0)));
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].detail.contains("actor.hpp") && found[1].detail.contains("hram"));
}

// ---- GM loop ----

#[derive(Default)]
struct Fake {
    rulings: VecDeque<Value>,
    story: String,
    prompts: Vec<String>,
}

impl Provider for Fake {
    fn name(&self) -> String {
        "fake".into()
    }
    fn decide(&mut self, _: &str, prompt: &str, _: &Value) -> Result<Reply<Value>, String> {
        self.prompts.push(prompt.into());
        Ok(Reply {
            value: self.rulings.pop_front().ok_or("no more rulings")?,
            call: None,
        })
    }
    fn narrate(&mut self, _: &str, _: &str) -> Result<Reply<String>, String> {
        Ok(Reply {
            value: self.story.clone(),
            call: None,
        })
    }
}

fn ruling(change: Value) -> Value {
    let mut v = json!({"decision": "rule_gap", "mechanic": "", "target": "", "params": [], "citations": [], "gap": "nothing covers it", "reason": "r"});
    v.as_object_mut()
        .unwrap()
        .extend(change.as_object().unwrap().clone());
    v
}

/// Plays one action and returns the shown lines, the events, and the final state.
fn play(gm: &mut Fake, action: &str) -> (Vec<String>, Vec<Event>, devlab_contracts::State) {
    let vault = sample();
    let events = RefCell::new(vec![]);
    let sink = |e: &Event| {
        events.borrow_mut().push(e.clone());
        Ok(())
    };
    let mut s = Session::new(&vault, "last-light", gm, 3, Dice::seeded(3), Box::new(sink)).unwrap();
    let lines = s.play(action).unwrap();
    let state = s.engine.state.clone();
    drop(s);
    (lines, events.into_inner(), state)
}

fn origins(events: &[Event]) -> Vec<Origin> {
    events
        .iter()
        .filter_map(|e| {
            if let Event::Finding { origin, .. } = e {
                Some(*origin)
            } else {
                None
            }
        })
        .collect()
}

fn start_state(events: &[Event]) -> &devlab_contracts::State {
    let Event::Start { state, .. } = &events[0] else {
        panic!("no start event")
    };
    state
}

#[test]
fn reported_gap_is_flagged_and_changes_nothing() {
    let mut gm = Fake {
        rulings: [ruling(json!({}))].into(),
        ..Default::default()
    };
    let (lines, events, state) = play(&mut gm, "I wrestle the drone");
    assert!(
        lines[0].starts_with("[UNRESOLVED]") && lines[0].ends_with("nothing covers it"),
        "{lines:?}"
    );
    assert_eq!(origins(&events), [Origin::Unresolved]);
    assert_eq!(&state, start_state(&events));
}

#[test]
fn unusable_rulings_get_one_retry_and_are_never_rule_gaps() {
    let bad = [
        json!("free text"),
        json!({"decision": "resolve"}),
        ruling(json!({"extra": 1})),
        ruling(json!({"gap": " "})),
        ruling(json!({"citations": ["made-up"]})),
        ruling(json!({"decision": "resolve", "mechanic": "grapple"})),
        ruling(json!({"decision": "resolve", "mechanic": "ranged-attack", "target": "ghost"})),
    ];
    for b in bad {
        let mut gm = Fake {
            rulings: [b.clone(), b.clone()].into(),
            ..Default::default()
        };
        let (lines, events, state) = play(&mut gm, "I shoot the drone");
        assert!(lines[0].starts_with("[AI ERROR]"), "{b}");
        assert_eq!(origins(&events), [Origin::AiError, Origin::AiError], "{b}");
        assert_eq!(&state, start_state(&events));
        assert!(gm.prompts[1].contains("could not be used"));
        assert!(report::render(&events, &[], &[]).contains("INCOMPLETE"));
    }
}

#[test]
fn narration_cannot_change_results() {
    let shot =
        ruling(json!({"decision": "resolve", "mechanic": "ranged-attack", "target": "drone"}));
    let run = |story: &str| {
        play(
            &mut Fake {
                rulings: [shot.clone()].into(),
                story: story.into(),
                ..Default::default()
            },
            "I shoot",
        )
    };
    let (plain, lied) = (run(""), run("The drone explodes and you find 50 ammo."));
    assert_eq!(plain.2, lied.2);
    assert_ne!(
        &plain.2,
        start_state(&plain.1),
        "the shot itself must do something"
    );
}

#[test]
fn play_stops_when_evidence_cannot_be_saved() {
    let vault = sample();
    let mut gm = Fake::default();
    let mut n = 0;
    let sink = |_: &Event| {
        n += 1;
        if n > 1 {
            Err(std::io::Error::other("disk full"))
        } else {
            Ok(())
        }
    };
    let mut s = Session::new(
        &vault,
        "last-light",
        &mut gm,
        1,
        Dice::seeded(1),
        Box::new(sink),
    )
    .unwrap();
    assert!(s.play("I shoot").unwrap_err().contains("disk full"));
}
