//! Archived, superseded and proposed material must never act as a rule.
//! Origin of the expected values: the owner's requirement and Foundation's own authority statements.

use std::fs;

use devlab_contracts::{ActionRequest, Authority, Disposition};
use devlab_knowledge::{Profile, Vault};
use devlab_mechanics::{Dice, Engine};

const PROFILE: &str = r#"{"name": "test", "paths": [
    {"path": "Old", "class": "archived", "declared_in": "Old/README.md", "quote": "has no active authority"},
    {"path": "Old/Replaced", "class": "superseded", "declared_in": "Old/README.md", "quote": "Replaced holds superseded rules"},
    {"path": "Ideas", "class": "proposed", "declared_in": "Ideas/README.md", "quote": "Nothing here is approved."}
]}"#;

const README: (&str, &str) = (
    "Old/README.md",
    "Material here\nhas no active  authority. Replaced holds superseded rules.",
);
const VEGA: (&str, &str) = (
    "Vega.md",
    "---\nid: vega\ntype: entity\nstats: {hp: 5}\n---\n",
);

fn rule(extra: &str, gain: i32) -> String {
    format!(
        "---\nid: rest\ntype: mechanic\n{extra}mechanic: {{triggers: [rest, sleep], effects: {{do: actor.hp += {gain}}}}}\n---\nRest to heal."
    )
}

fn open(files: &[(&str, &str)], profile: Option<&str>) -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in files {
        let p = dir.path().join(name);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }
    let v = Vault::open_with(dir.path(), profile.map(|p| Profile::from_json(p).unwrap())).unwrap();
    (dir, v)
}

fn class(v: &Vault, path: &str) -> Authority {
    v.book
        .notes
        .iter()
        .find(|n| n.path == path)
        .unwrap()
        .authority
}

/// Runs `reference` and returns the disposition and the hit points afterwards.
fn rest(v: &Vault, reference: &str) -> (Disposition, i64) {
    let mut e = Engine::new(v.book.clone(), Dice::seeded(0));
    let r = e.resolve(ActionRequest {
        mechanic: reference.into(),
        actor: "vega".into(),
        target: String::new(),
        params: Default::default(),
    });
    (r.disposition, e.state["vega"]["hp"].as_i64().unwrap())
}

#[test]
fn inactive_mechanics_cannot_override_an_active_one() {
    let (new, old) = (rule("", 1), rule("", 100));
    for folder in ["Old", "Old/Replaced", "Ideas"] {
        let path = format!("{folder}/Rest.md");
        let (_d, v) = open(
            &[
                VEGA,
                README,
                ("Ideas/README.md", "Nothing here is approved."),
                ("Rules/Rest.md", &new),
                (&path, &old),
            ],
            Some(PROFILE),
        );
        assert_eq!(rest(&v, "rest"), (Disposition::Resolved, 6), "{folder}");
        // Naming the inactive copy by its exact path does not reach it either.
        assert_eq!(
            rest(&v, &format!("{folder}/Rest")),
            (Disposition::Unresolved, 5),
            "{folder}"
        );
        let e = Engine::new(v.book.clone(), Dice::seeded(0));
        assert_eq!(e.mechanics().count(), 1);
        assert_eq!(e.identify("I rest").mandatory[0].source, "Rules/Rest.md");
    }
}

#[test]
fn inactive_mechanics_do_not_run_when_nothing_replaces_them() {
    for status in ["archived", "superseded", "proposed", "no such status"] {
        let (_d, v) = open(
            &[VEGA, ("Rest.md", &rule(&format!("status: {status}\n"), 1))],
            None,
        );
        assert_eq!(rest(&v, "rest"), (Disposition::Unresolved, 5), "{status}");
        assert!(
            Engine::new(v.book.clone(), Dice::seeded(0))
                .identify("I rest")
                .mandatory
                .is_empty()
        );
    }
    let (_d, v) = open(
        &[VEGA, ("Rest.md", &rule("superseded_by: Sleep\n", 1))],
        None,
    );
    assert_eq!(
        (class(&v, "Rest.md"), rest(&v, "rest").0),
        (Authority::Superseded, Disposition::Unresolved)
    );
}

#[test]
fn an_archived_note_cannot_promote_itself() {
    let (_d, v) = open(
        &[VEGA, README, ("Old/Rest.md", &rule("status: active\n", 1))],
        Some(PROFILE),
    );
    assert_eq!(
        (class(&v, "Old/Rest.md"), rest(&v, "rest").1),
        (Authority::Archived, 5)
    );
    assert!(v.problems.iter().any(|p| p.kind == "authority conflict"));
}

#[test]
fn folder_names_alone_prove_nothing() {
    // No profile: a folder called Archive is not proof, but it is reported.
    let (_d, v) = open(&[VEGA, ("Archive/Rest.md", &rule("", 1))], None);
    assert_eq!(class(&v, "Archive/Rest.md"), Authority::Active);
    assert!(v.problems.iter().any(|p| p.kind == "undeclared authority"));
    // A profile whose sentence is gone: not used, and reported.
    let (_d, v) = open(
        &[
            VEGA,
            ("Old/README.md", "Everything here is current."),
            ("Old/Rest.md", &rule("", 1)),
        ],
        Some(PROFILE),
    );
    assert_eq!(
        (class(&v, "Old/Rest.md"), rest(&v, "rest").1),
        (Authority::Unresolved, 5)
    );
    assert!(
        v.problems
            .iter()
            .any(|p| p.kind == "authority not established")
    );
    // A similar folder name is not covered.
    let (_d, v) = open(
        &[VEGA, README, ("Older/Rest.md", &rule("", 1))],
        Some(PROFILE),
    );
    assert_eq!(class(&v, "Older/Rest.md"), Authority::Active);
}

#[test]
fn history_is_searchable_but_ordinary_search_is_not_history() {
    let (_d, v) = open(
        &[
            README,
            ("Old/Rest.md", &rule("", 1)),
            (
                "Rules/Camp.md",
                "Make camp to rest. See [old](../Old/Rest.md).",
            ),
        ],
        Some(PROFILE),
    );
    let paths = |hits: Vec<&devlab_contracts::Note>| {
        hits.iter().map(|n| n.path.clone()).collect::<Vec<_>>()
    };
    // The link from an active note must not pull the archived one in.
    assert_eq!(paths(v.search("rest", 10)), ["Rules/Camp.md"]);
    let all = v.search_history("rest", 10);
    assert!(all.iter().any(|n| n.path == "Old/Rest.md"
        && n.authority == Authority::Archived
        && n.basis.contains("no active authority")));
}

#[test]
fn withheld_sections_leave_the_rule_text() {
    let index = "## Rules/Rest.md (owner CAN-1)\n\n| Qualified reference | Section | Status |\n|---|---|---|\n\
        | CAN-1#rest | Rest | Approved |\n| CAN-1#naps | Naps | Proposed |\n| CAN-1#old-way | Old way | Superseded |\n\
        | CAN-1#mixed | Mixed | Mixed |\n| CAN-1#odd | Odd | Whatever |\n";
    let text = "# Rest\nkeepone\n## Naps\ndropone\n### Detail\ndroptwo\n## Old way\ndropthree\n## Mixed\nkeeptwo\n## Odd\ndropfour\n## New\nkeepthree\n";
    let profile = r#"{"name": "t", "paths": [], "section_index": "Index.md"}"#;
    let (_d, v) = open(
        &[("Index.md", index), ("Rules/Rest.md", text)],
        Some(profile),
    );
    let n = v.book.get("Rest").unwrap();
    for (word, kept) in [
        ("keepone", true),
        ("keeptwo", true),
        ("keepthree", true),
        ("dropone", false),
        ("droptwo", false),
        ("dropthree", false),
        ("dropfour", false),
    ] {
        assert_eq!(
            (n.body.contains(word), n.withheld.contains(word)),
            (kept, !kept),
            "{word}"
        );
    }
    assert!(v.search("dropthree", 5).is_empty() && v.search_history("dropthree", 5).len() == 1);
}
