use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures").join(name)
}

fn devlab(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_devlab")).args(args).output().unwrap()
}

fn play(out: &Path, script: &Path) -> (Output, PathBuf) {
    let before: Vec<_> = fs::read_dir(out).map(|d| d.map(|e| e.unwrap().path()).collect()).unwrap_or_default();
    let (vault, out_s, script) = (fixture("synthetic-vault"), out.to_str().unwrap(), script.to_str().unwrap());
    let r = devlab(&["play", vault.to_str().unwrap(), "last-light", "--gm", "scripted", "--script", script, "--seed", "5", "--out", out_s]);
    let dir = fs::read_dir(out).unwrap().map(|e| e.unwrap().path()).find(|p| !before.contains(p)).unwrap();
    (r, dir)
}

#[test]
fn demo_reports_the_planted_gaps_and_repeats_exactly() {
    let out = tempfile::tempdir().unwrap();
    let script = fixture("scenarios/last_light.json");
    let (first, a) = play(out.path(), &script);
    assert!(first.status.success(), "{}", String::from_utf8_lossy(&first.stderr));
    let (_, b) = play(out.path(), &script);
    for file in ["events.jsonl", "lab_report.md"] {
        assert_eq!(fs::read_to_string(a.join(file)).unwrap(), fs::read_to_string(b.join(file)).unwrap(), "{file}");
    }
    let report = fs::read_to_string(a.join("lab_report.md")).unwrap();
    for text in ["GAPS FOUND", "Morale", "grappling", "scripted (no AI)", "critical failure"] {
        assert!(report.contains(text), "{text}");
    }
}

#[test]
fn a_run_that_stops_early_is_reported_as_incomplete() {
    let out = tempfile::tempdir().unwrap();
    let script = out.path().join("empty.json");
    fs::write(&script, "{\"decisions\": []}").unwrap();
    let (r, dir) = play(&out.path().join("runs"), &script);
    assert_eq!(r.status.code(), Some(1));
    assert!(fs::read_to_string(dir.join("lab_report.md")).unwrap().contains("INCOMPLETE"));
}

#[test]
fn refuses_to_write_into_the_vault() {
    let vault = fixture("synthetic-vault");
    let (v, s) = (vault.to_str().unwrap(), fixture("scenarios/last_light.json"));
    let r = devlab(&["play", v, "last-light", "--gm", "scripted", "--script", s.to_str().unwrap(), "--out", vault.join("runs").to_str().unwrap()]);
    assert_eq!(r.status.code(), Some(2));
    assert!(!vault.join("runs").exists());
}

#[test]
fn strict_check_fails_on_issues() {
    let vault = fixture("synthetic-vault");
    let v = vault.to_str().unwrap();
    assert_eq!(devlab(&["check", v]).status.code(), Some(0));
    assert_eq!(devlab(&["check", v, "--strict"]).status.code(), Some(1));
}
