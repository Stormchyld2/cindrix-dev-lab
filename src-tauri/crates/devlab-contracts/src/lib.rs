//! Types shared by every engine crate. No behaviour beyond note lookup.

use std::collections::{BTreeMap, HashMap};

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Names match regardless of case and repeated spaces.
pub fn key(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// `[[Cover|behind cover]]` or `[[Cover#Part]]` becomes `Cover`; plain names pass through.
pub fn link_name(reference: &str) -> &str {
    let r = reference.trim();
    match r.strip_prefix("[[").and_then(|r| r.strip_suffix("]]")) {
        Some(inner) => inner.split(['|', '#']).next().unwrap_or(inner).trim_end_matches('\\').trim(),
        None => r,
    }
}

#[derive(Debug, Clone)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub status: String,
    pub aliases: Vec<String>,
    pub tags: Vec<String>,
    pub meta: Value,
    pub body: String,
    /// Relative to the vault root, always with forward slashes.
    pub path: String,
    /// Note names, or vault-relative paths without `.md`. Both resolve through [`RuleBook::find`].
    pub links: Vec<String>,
}

impl Note {
    /// Proposed, archived and superseded material is indexed but never used as a rule.
    pub fn active(&self) -> bool {
        !matches!(self.status.as_str(), "proposed" | "draft" | "archived" | "superseded")
    }

    fn stem(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path).trim_end_matches(".md")
    }
}

/// Every note in a vault, found by id, title, alias, filename or path.
#[derive(Debug, Default)]
pub struct RuleBook {
    pub notes: Vec<Note>,
    names: HashMap<String, Vec<usize>>,
}

impl RuleBook {
    pub fn new(notes: Vec<Note>) -> Self {
        let mut names: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, n) in notes.iter().enumerate() {
            let path = n.path.trim_end_matches(".md");
            let own = [n.id.as_str(), n.title.as_str(), n.stem(), path];
            for name in own.into_iter().chain(n.aliases.iter().map(String::as_str)) {
                let hits = names.entry(key(name)).or_default();
                if !hits.contains(&i) {
                    hits.push(i);
                }
            }
        }
        Self { notes, names }
    }

    /// Indexes of all matches. Active notes win over inactive ones.
    pub fn find(&self, reference: &str) -> Vec<usize> {
        let hits = self.names.get(&key(link_name(reference))).cloned().unwrap_or_default();
        let active: Vec<_> = hits.iter().copied().filter(|&i| self.notes[i].active()).collect();
        if active.is_empty() { hits } else { active }
    }

    /// The single active note with this name; `None` if missing, inactive or ambiguous.
    pub fn get(&self, reference: &str) -> Option<&Note> {
        match self.find(reference)[..] {
            [i] if self.notes[i].active() => Some(&self.notes[i]),
            _ => None,
        }
    }

    pub fn title<'a>(&'a self, id: &'a str) -> &'a str {
        self.get(id).map_or(id, |n| &n.title)
    }

    pub fn active_of<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = (usize, &'a Note)> {
        self.notes.iter().enumerate().filter(move |(_, n)| n.kind == kind && n.active())
    }
}

/// Entity id to character sheet.
pub type State = BTreeMap<String, Value>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoverageStatus {
    Applied,
    NotApplicable,
    Blocked,
    Unresolved,
    Missing,
    Contradiction,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Disposition {
    Resolved,
    /// A prerequisite in the rules forbids the action. A correct result, not a defect.
    Blocked,
    /// The written rules do not cover it. Strict play stops here.
    Unresolved,
    /// The request itself makes no sense, such as an unknown target.
    Invalid,
    /// An executable definition is faulty. Says nothing about the written rules.
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Coverage {
    pub rule: String,
    pub status: CoverageStatus,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Modifier {
    pub rule: String,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiceRoll {
    pub dice: String,
    pub rolls: Vec<u32>,
    pub total: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub who: String,
    pub what: String,
    pub from: Value,
    pub to: Value,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ActionRequest {
    pub mechanic: String,
    pub actor: String,
    pub target: String,
    pub params: IndexMap<String, String>,
}

/// The auditable record of one action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resolution {
    #[serde(flatten)]
    pub request: ActionRequest,
    pub disposition: Disposition,
    pub reason: String,
    pub coverage: Vec<Coverage>,
    pub modifiers: Vec<Modifier>,
    pub roll: Option<f64>,
    pub roll_target: Option<f64>,
    pub outcome: Option<String>,
    pub success: Option<bool>,
    pub dice: Vec<DiceRoll>,
    pub changes: Vec<Change>,
    pub gaps: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Resolve,
    NoRuleNeeded,
    RuleGap,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Param {
    pub name: String,
    pub value: String,
}

/// What the GM model proposes. It is untrusted until the host has checked it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub decision: Verdict,
    pub mechanic: String,
    pub target: String,
    pub params: Vec<Param>,
    pub citations: Vec<String>,
    pub gap: String,
    pub reason: String,
}

/// Ruleset defects, AI mistakes and faulty mappings are three different problems.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    RulesByEngine,
    RulesByGm,
    AiError,
    MappingOrSetup,
}

/// A problem found by reading the vault, without playing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Issue {
    pub kind: String,
    pub location: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunIdentity {
    pub engine: String,
    pub rng: String,
    pub seed: u64,
    pub vault: String,
    pub scenario: String,
    pub provider: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ModelCall {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub seconds: f64,
}

/// One line of `events.jsonl`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    Start { identity: RunIdentity, state: State },
    Action { turn: u32, actor: String, text: String },
    Decision { turn: u32, decision: Option<Decision> },
    Resolution { turn: u32, resolution: Box<Resolution> },
    Finding { turn: u32, origin: Origin, detail: String, action: String },
    ModelCall { turn: u32, call: ModelCall },
    Narration { turn: u32, text: String },
    Ending { turn: u32, text: String },
    Stopped { turn: u32, reason: String },
}

/// Whole numbers print without a decimal point.
pub fn number(v: f64) -> Value {
    if v.fract() == 0.0 && v.abs() < 9e15 { Value::from(v as i64) } else { Value::from(v) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_names() {
        for (link, name) in [("[[Cover]]", "Cover"), ("[[Cover|x]]", "Cover"), ("[[Cover#A|x]]", "Cover"), ("d20", "d20")] {
            assert_eq!(link_name(link), name);
        }
        assert_eq!(key("  Dim   LIGHT "), "dim light");
    }
}
