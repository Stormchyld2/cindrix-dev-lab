//! Decides what standing each note has, from what the repository says about itself.
//!
//! Folder names prove nothing on their own. A profile lists folders with the sentence that gives
//! each one its standing, and a rule counts only while that sentence is still in the vault. If the
//! sentence is gone, the folder's notes become unresolved and are not used, rather than active.

use std::collections::{BTreeMap, HashMap};

use devlab_contracts::{Authority, Issue};
use serde::Deserialize;

use crate::issue;

/// Tried when no profile is named. One applies when the vault contains any of its declarations.
const BUILT_IN: [&str; 1] = [include_str!(
    "../../../../adapters/foundation/authority.json"
)];

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    #[serde(default, rename = "about")]
    _about: String,
    paths: Vec<PathRule>,
    /// A note with one table of section classifications per file.
    #[serde(default)]
    section_index: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct PathRule {
    path: String,
    class: Authority,
    declared_in: String,
    quote: String,
}

/// Raw text of every note, by path.
pub(crate) type Texts = BTreeMap<String, String>;

impl Profile {
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("cannot read the authority profile: {e}"))
    }

    pub(crate) fn built_in(texts: &Texts) -> Option<Self> {
        BUILT_IN
            .iter()
            .filter_map(|t| Self::from_json(t).ok())
            .find(|p| p.paths.iter().any(|r| r.declared(texts)))
    }
}

impl PathRule {
    fn declared(&self, texts: &Texts) -> bool {
        texts
            .get(&self.declared_in)
            .is_some_and(|t| squash(t).contains(&squash(&self.quote)))
    }

    fn covers(&self, path: &str) -> bool {
        path.strip_prefix(&self.path)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }
}

/// Line breaks and spacing do not change what a sentence says.
fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A profile checked against one vault.
#[derive(Default)]
pub(crate) struct Classifier {
    pub name: String,
    rules: Vec<(PathRule, Authority, String)>,
    /// File, then heading anchor, to class.
    sections: HashMap<String, HashMap<String, Authority>>,
    index: String,
}

impl Classifier {
    pub fn new(profile: Option<Profile>, texts: &Texts, problems: &mut Vec<Issue>) -> Self {
        let Some(profile) = profile else {
            // A name is not evidence, but silence here would hide a likely mistake.
            if let Some(path) = texts.keys().find(|p| {
                p.split('/')
                    .rev()
                    .skip(1)
                    .any(|d| d.eq_ignore_ascii_case("archive"))
            }) {
                problems.push(issue("undeclared authority", path, "in a folder called Archive, but nothing says its notes are archived; they count as active unless marked"));
            }
            return Self {
                name: "note status only".into(),
                ..Default::default()
            };
        };
        let mut c = Self {
            name: profile.name,
            ..Default::default()
        };
        for rule in profile.paths {
            if !texts.keys().any(|p| rule.covers(p)) {
                continue;
            }
            let (class, basis) = if rule.declared(texts) {
                (
                    rule.class,
                    format!("{} says: \"{}\"", rule.declared_in, rule.quote),
                )
            } else {
                let why = format!(
                    "{} no longer contains the sentence that classifies this path",
                    rule.declared_in
                );
                problems.push(issue("authority not established", &rule.path, why.clone()));
                (Authority::Unresolved, why)
            };
            c.rules.push((rule, class, basis));
        }
        if let Some(file) = profile.section_index {
            match texts.get(&file).map(|t| read_index(t)) {
                Some(Ok(sections)) => (c.sections, c.index) = (sections, file),
                Some(Err(why)) => problems.push(issue("authority not established", &file, why)),
                None => problems.push(issue(
                    "authority not established",
                    &file,
                    "the section index is missing",
                )),
            }
        }
        c
    }

    /// The most specific declared path wins.
    pub fn path(&self, path: &str) -> Option<(Authority, &str)> {
        self.rules
            .iter()
            .filter(|(r, ..)| r.covers(path))
            .max_by_key(|(r, ..)| r.path.len())
            .map(|(_, c, b)| (*c, b.as_str()))
    }

    /// Splits a note's text into what may be used as rules and what may not.
    pub fn sections(&self, path: &str, body: &str, problems: &mut Vec<Issue>) -> (String, String) {
        let Some(index) = self.sections.get(path) else {
            return (body.trim().into(), String::new());
        };
        let (mut kept, mut withheld) = (String::new(), String::new());
        let mut slugs: HashMap<String, usize> = HashMap::new();
        let mut found = 0;
        // The heading level and class that currently applies.
        let mut state = (0, Authority::Active);
        let mut fence = crate::Fence::default();
        for line in body.lines() {
            let code = fence.inside(line);
            if let Some((level, title)) = heading(line).filter(|_| !code) {
                let slug = slug(title);
                let n = slugs.entry(slug.clone()).or_default();
                let anchor = if *n == 0 { slug } else { format!("{slug}-{n}") };
                *n += 1;
                if let Some(&class) = index.get(&anchor) {
                    found += 1;
                    state = (level, class);
                } else if level <= state.0 {
                    state = (level, Authority::Active);
                }
            }
            let out = if state.1 == Authority::Active {
                &mut kept
            } else {
                &mut withheld
            };
            if state.1 != Authority::Active && heading(line).is_some() && !code {
                *out += &format!("[{}, by {}]\n", state.1, self.index);
            }
            *out += line;
            out.push('\n');
        }
        if found < index.len() {
            let why = format!(
                "{} of {} sections listed in {} were not found",
                index.len() - found,
                index.len(),
                self.index
            );
            problems.push(issue("section index mismatch", path, why));
        }
        (kept.trim().into(), withheld.trim().into())
    }
}

fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.bytes().take_while(|&b| b == b'#').count();
    let title = line.get(level..)?.strip_prefix(' ')?;
    (1..=6)
        .contains(&level)
        .then(|| (level, title.trim().trim_end_matches('#').trim_end()))
}

/// The anchor GitHub gives a heading.
fn slug(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            '-' | '_' => Some(c),
            c if c.is_alphanumeric() => Some(c),
            _ => None,
        })
        .collect()
}

/// Reads tables under `## path (owner ID)` headings, with "Qualified reference" and "Status" columns.
fn read_index(text: &str) -> Result<HashMap<String, HashMap<String, Authority>>, String> {
    let mut out: HashMap<String, HashMap<String, Authority>> = HashMap::new();
    let (mut file, mut columns) = (None, None);
    for line in text.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            file = h
                .rsplit_once(" (owner ")
                .map(|(path, _)| path.trim().to_string());
            columns = None;
            continue;
        }
        let Some(cells) = line
            .trim()
            .strip_prefix('|')
            .and_then(|l| l.strip_suffix('|'))
        else {
            continue;
        };
        let cells: Vec<&str> = cells.split('|').map(str::trim).collect();
        let at = |name: &str| cells.iter().position(|c| *c == name);
        if let (Some(r), Some(s)) = (at("Qualified reference"), at("Status")) {
            columns = Some((r, s, cells.len()));
            continue;
        }
        let (Some(file), Some((r, s, width))) = (&file, columns) else {
            continue;
        };
        let Some((_, anchor)) = cells.get(r).and_then(|c| c.split_once('#')) else {
            continue;
        };
        if cells.len() != width {
            return Err(format!(
                "row for {file}#{anchor} has {} cells, not {width}",
                cells.len()
            ));
        }
        let class = match cells[s] {
            // Its marked passages stay in the text; the index gives no way to cut them out.
            "Mixed" => Authority::Active,
            other => Authority::from_status(other).unwrap_or(Authority::Unresolved),
        };
        out.entry(file.clone())
            .or_default()
            .insert(anchor.to_string(), class);
    }
    if out.is_empty() {
        Err("no section table could be read".into())
    } else {
        Ok(out)
    }
}
