//! Turns a run's events into `lab_report.md`.

use std::collections::{BTreeMap, BTreeSet};

use devlab_contracts::{CoverageStatus as Status, Disposition, Event, Issue, Origin, Verdict};
use indexmap::IndexMap;

fn table<const N: usize>(head: [&str; N], rows: Vec<[String; N]>) -> String {
    if rows.is_empty() {
        return "None.\n".into();
    }
    let line = |cells: &[String]| {
        let cells: Vec<_> = cells
            .iter()
            .map(|c| {
                c.split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .replace('|', "\\|")
            })
            .collect();
        format!("| {} |\n", cells.join(" | "))
    };
    let mut out = line(&head.map(String::from)) + "|" + &"---|".repeat(N) + "\n";
    rows.iter().for_each(|r| out += &line(r));
    out
}

pub fn render(events: &[Event], checks: &[Issue], problems: &[Issue]) -> String {
    let (mut actions, mut rolls, mut wins, mut calls, mut tokens) = (0, 0, 0, 0, (0, 0));
    let (mut ending, mut stopped) = ("not reached", None);
    let mut identity = None;
    // Gap text and source, to the turns it came up in and the first action that triggered it.
    let mut gaps: IndexMap<(&str, Origin), (BTreeSet<u32>, &str)> = IndexMap::new();
    let (mut other, mut log) = (vec![], vec![]);
    let (mut ai_errors, mut refused) = (0, 0);
    let mut enforced: Vec<[String; 5]> = vec![];
    let mut cover: BTreeMap<&str, BTreeMap<Status, usize>> = BTreeMap::new();
    let mut story = String::new();

    for e in events {
        match e {
            Event::Start { identity: i, .. } => identity = Some(i),
            Event::Action { turn, text, .. } => {
                actions += 1;
                story += &format!("**Turn {turn}.** {text}\n\n");
            }
            Event::Decision {
                decision: Some(d), ..
            } => {
                let what = match d.decision {
                    Verdict::Resolve => format!("resolve {}", d.mechanic),
                    Verdict::NoRuleNeeded => "no rule needed".into(),
                    Verdict::RuleGap => "rule gap".into(),
                };
                let cites = if d.citations.is_empty() {
                    String::new()
                } else {
                    format!(" (cites {})", d.citations.join(", "))
                };
                story += &format!("> GM ruling: {what}. {}{cites}\n\n", d.reason);
            }
            Event::Decision { decision: None, .. } => story += "> GM ruling: none usable.\n\n",
            Event::Narration { text, .. } => story += &format!("{text}\n\n"),
            Event::Ending { text, .. } => ending = text,
            Event::Stopped { reason, .. } => stopped = Some(reason),
            Event::ModelCall { call, .. } => {
                calls += 1;
                tokens = (tokens.0 + call.input_tokens, tokens.1 + call.output_tokens);
            }
            Event::Finding {
                turn,
                origin,
                detail,
                action,
            } => match origin {
                Origin::RulesByEngine | Origin::RulesByGm => {
                    gaps.entry((detail, *origin))
                        .or_insert_with(|| (BTreeSet::new(), action))
                        .0
                        .insert(*turn);
                }
                Origin::AiError => {
                    ai_errors += 1;
                    other.push(["AI error".into(), turn.to_string(), detail.clone()]);
                }
                Origin::Enforcement => {
                    refused += 1;
                    other.push(["refused by engine".into(), turn.to_string(), detail.clone()]);
                }
                Origin::MappingOrSetup => other.push([
                    "rule mapping or scenario setup".into(),
                    turn.to_string(),
                    detail.clone(),
                ]),
            },
            Event::Applicability { turn, found } => {
                let mandatory = found
                    .mandatory
                    .iter()
                    .map(|m| format!("{} (\"{}\")", m.rule, m.words))
                    .collect::<Vec<_>>()
                    .join(", ");
                let what = match &found.exemption {
                    _ if !found.faults.is_empty() => "cannot tell: faulty definitions".into(),
                    _ if !mandatory.is_empty() => format!("mandatory: {mandatory}"),
                    Some(x) => format!("exempt: {} (\"{}\")", x.rule, x.words),
                    None => "no rule and no exemption".into(),
                };
                enforced.push([
                    turn.to_string(),
                    what,
                    found.ruled_out.len().to_string(),
                    String::new(),
                    String::new(),
                ]);
            }
            Event::Enforcement {
                accepted, basis, ..
            } => {
                if let Some(row) = enforced.last_mut() {
                    let more = if row[4].is_empty() { "" } else { "; then: " };
                    row[3] = if *accepted { "accepted" } else { "refused" }.into();
                    row[4] += &format!("{more}{basis}");
                }
            }
            Event::Resolution {
                turn,
                resolution: r,
            } => {
                if r.roll.is_some() {
                    rolls += 1;
                    wins += usize::from(r.success == Some(true));
                }
                for c in &r.coverage {
                    *cover
                        .entry(&c.rule)
                        .or_default()
                        .entry(c.status)
                        .or_default() += 1;
                }
                let join = |v: Vec<String>, sep: &str| v.join(sep);
                log.push([
                    turn.to_string(),
                    r.request.actor.clone(),
                    r.request.mechanic.clone(),
                    join(
                        r.dice
                            .iter()
                            .map(|d| format!("{} {:?}", d.dice, d.rolls))
                            .collect(),
                        "; ",
                    ),
                    r.roll_target.map(|t| t.to_string()).unwrap_or_default(),
                    join(
                        r.modifiers
                            .iter()
                            .map(|m| format!("{} {:+}", m.rule, m.value))
                            .collect(),
                        ", ",
                    ),
                    match &r.outcome {
                        Some(o) if r.disposition == Disposition::Resolved => o.clone(),
                        _ if r.disposition == Disposition::Resolved => "done".into(),
                        _ => format!(
                            "{}: {}",
                            format!("{:?}", r.disposition).to_lowercase(),
                            r.reason
                        ),
                    },
                    join(
                        r.changes
                            .iter()
                            .map(|c| format!("{} {} {} -> {}", c.who, c.what, c.from, c.to))
                            .collect(),
                        "; ",
                    ),
                ]);
            }
        }
    }

    let verdict = if stopped.is_some() || !other.is_empty() {
        "INCOMPLETE: part of this run failed for reasons other than the rules."
    } else if !gaps.is_empty() {
        "GAPS FOUND: the written rules did not cover everything that came up."
    } else {
        "No gaps came up in this run. That covers only the rules listed under Coverage."
    };
    let distinct = gaps.len();
    let gap_rows: Vec<_> = gaps
        .into_iter()
        .map(|((detail, origin), (turns, action))| {
            [
                format!("[RULE GAP] {detail}"),
                if origin == Origin::RulesByEngine {
                    "found by engine"
                } else {
                    "reported by GM"
                }
                .into(),
                turns
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(", "),
                action.into(),
            ]
        })
        .collect();
    let issues = |list: &[Issue]| {
        list.iter()
            .map(|i| [i.kind.clone(), i.location.clone(), i.detail.clone()])
            .collect()
    };
    let statuses = [
        Status::Applied,
        Status::NotApplicable,
        Status::Blocked,
        Status::Unresolved,
        Status::Missing,
        Status::Contradiction,
        Status::Error,
    ];
    let cover_rows = cover
        .into_iter()
        .map(|(rule, counts)| {
            let mut row: [String; 8] = Default::default();
            row[0] = rule.into();
            for (cell, s) in row[1..].iter_mut().zip(statuses) {
                *cell = counts.get(&s).map(usize::to_string).unwrap_or_default();
            }
            row
        })
        .collect();

    let mut measures: Vec<[String; 2]> = vec![];
    if let Some(i) = identity {
        measures.extend([
            ["Seed".into(), i.seed.to_string()],
            ["GM".into(), i.provider.clone()],
            ["Vault fingerprint".into(), i.vault.clone()],
            ["Note authority".into(), i.authority.clone()],
            ["Engine".into(), i.engine.clone()],
            ["Dice".into(), i.rng.clone()],
        ]);
    }
    measures.extend([
        ["Player turns".into(), actions.to_string()],
        ["Ending".into(), ending.into()],
        ["Rolls".into(), format!("{rolls} ({wins} succeeded)")],
        ["Distinct rule gaps in play".into(), distinct.to_string()],
        ["AI errors".into(), ai_errors.to_string()],
        ["Refused by engine".into(), refused.to_string()],
        [
            "AI calls".into(),
            if calls == 0 {
                "0".into()
            } else {
                format!("{calls} ({} tokens in, {} out)", tokens.0, tokens.1)
            },
        ],
    ]);

    let mut out = format!(
        "# Lab report: {}\n\n**{verdict}**\n\n",
        identity.map_or("run", |i| &i.scenario)
    );
    if let Some(why) = stopped {
        out += &format!("Stopped early: {why}\n\n");
    }
    out += &table(["Measure", "Value"], measures);
    let mut section = |title: &str, intro: &str, body: String| {
        let intro = if intro.is_empty() || body.starts_with("None.") {
            String::new()
        } else {
            format!("{intro}\n\n")
        };
        out += &format!("\n## {title}\n\n{intro}{body}");
    };
    section(
        "Rule gaps found in play",
        "Gaps found by the engine are facts about the vault. Gaps reported by the GM are an AI's reading, so confirm them before changing a rule.",
        table(["Gap", "Source", "Turns", "What triggered it"], gap_rows),
    );
    section(
        "Rules to review",
        "Found by checking the vault, without playing.",
        table(["Issue", "File", "Detail"], issues(checks)),
    );
    section(
        "Vault problems",
        "",
        table(["Issue", "Where", "Detail"], issues(problems)),
    );
    section(
        "Failures that are not rules defects",
        "",
        table(["Source", "Turn", "Detail"], other),
    );
    section(
        "Mechanical enforcement",
        "What the engine found in each action, on its own, and whether it accepted what followed. The rules ruled out, with reasons, are in events.jsonl.",
        table(
            [
                "Turn",
                "Engine's finding",
                "Mechanics ruled out",
                "Outcome",
                "Basis",
            ],
            enforced,
        ),
    );
    section(
        "Coverage",
        "How often each rule was evaluated in this run.",
        table(
            [
                "Rule",
                "applied",
                "not applicable",
                "blocked",
                "unresolved",
                "missing",
                "contradiction",
                "error",
            ],
            cover_rows,
        ),
    );
    section(
        "Resolution log",
        "",
        table(
            [
                "Turn",
                "Actor",
                "Rule",
                "Dice",
                "Target",
                "Modifiers",
                "Result",
                "Changes",
            ],
            log,
        ),
    );
    section("Transcript", "", story);
    out
}
