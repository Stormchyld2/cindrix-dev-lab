//! Decides what standing each note has, from what the repository says about itself.
//!
//! Folder names prove nothing on their own. A profile lists folders with the sentence that gives
//! each one its standing, and a rule counts only while that sentence is still in the vault.
//!
//! Anything not shown to be in force is unresolved and is not used: a folder no declaration covers, a
//! note with no status in a vault that has no profile, and any section that an index does not approve.

use std::collections::{BTreeMap, HashMap};

use devlab_contracts::{Authority, Issue, Passage};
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
    section_index: Option<IndexRule>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct IndexRule {
    path: String,
    /// The sentence in which the index says what it records.
    quote: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct PathRule {
    path: String,
    class: Authority,
    declared_in: String,
    quote: String,
}

/// Heading anchor to class, with the status as the index words it.
type Sections = HashMap<String, (Authority, String)>;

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
        says(texts, &self.declared_in, &self.quote)
    }

    fn covers(&self, path: &str) -> bool {
        path.strip_prefix(&self.path)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }
}

fn says(texts: &Texts, file: &str, quote: &str) -> bool {
    !quote.trim().is_empty()
        && texts
            .get(file)
            .is_some_and(|t| squash(t).contains(&squash(quote)))
}

/// Line breaks and spacing do not change what a sentence says.
fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A profile checked against one vault.
#[derive(Default)]
pub(crate) struct Classifier {
    pub name: String,
    /// With a profile in force, a note cannot vouch for itself.
    pub has_profile: bool,
    rules: Vec<(PathRule, Authority, String)>,
    /// File, then heading anchor, to class.
    sections: HashMap<String, Sections>,
    index: String,
}

impl Classifier {
    pub fn new(profile: Option<Profile>, texts: &Texts, problems: &mut Vec<Issue>) -> Self {
        let Some(profile) = profile else {
            return Self {
                name: "note status only".into(),
                ..Default::default()
            };
        };
        let mut c = Self {
            name: profile.name,
            has_profile: true,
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
            // Two declarations for one path: the more restrictive stands, and the conflict is reported.
            if let Some((_, earlier, earlier_basis)) =
                c.rules.iter_mut().find(|(r, ..)| r.path == rule.path)
            {
                if *earlier != class {
                    problems.push(issue(
                        "authority conflict",
                        &rule.path,
                        format!(
                            "declared both {earlier} and {class}; treated as {}",
                            class.max(*earlier)
                        ),
                    ));
                }
                if class > *earlier {
                    (*earlier, *earlier_basis) = (class, basis);
                }
                continue;
            }
            c.rules.push((rule, class, basis));
        }
        if let Some(IndexRule { path: file, quote }) = profile.section_index {
            match texts.get(&file).map(|t| read_index(t, &file, problems)) {
                Some(_) if !says(texts, &file, &quote) => {
                    problems.push(issue(
                        "authority not established",
                        &file,
                        "the index no longer contains the sentence that says what it records",
                    ));
                }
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

    /// What the repository declares about a note. `None` when nothing covers it.
    pub fn path(&self, path: &str) -> Option<(Authority, String)> {
        let listed = self.sections.contains_key(path).then(|| {
            (
                Authority::Active,
                format!("listed section by section in {}", self.index),
            )
        });
        self.folder(path)
            .map(|(c, b)| (c, b.to_string()))
            .into_iter()
            .chain(listed)
            .max_by_key(|(c, _)| *c)
    }

    /// The most specific declared path wins.
    fn folder(&self, path: &str) -> Option<(Authority, &str)> {
        self.rules
            .iter()
            .filter(|(r, ..)| r.covers(path))
            .max_by_key(|(r, ..)| r.path.len())
            .map(|(_, c, b)| (*c, b.as_str()))
    }

    /// Splits a note's text into what may be used as rules and what may not. `first` is the line of
    /// the file that `body` starts on.
    pub fn sections(
        &self,
        path: &str,
        body: &str,
        first: usize,
        problems: &mut Vec<Issue>,
    ) -> (String, String, Vec<Passage>) {
        let Some(index) = self.sections.get(path) else {
            return (body.trim().into(), String::new(), vec![]);
        };
        let mut passages: Vec<Passage> = vec![];
        let (mut kept, mut withheld) = (String::new(), String::new());
        let mut slugs: HashMap<String, usize> = HashMap::new();
        let mut found = 0;
        // Only a section in force is kept, so text before the first one is not.
        let mut state = (Authority::Unresolved, "not listed");
        let mut fence = crate::Fence::default();
        for (i, line) in body.lines().enumerate() {
            let code = fence.inside(line);
            let mut starts = i == 0 && !line.trim().is_empty();
            if let Some((level, title)) = heading(line).filter(|_| !code) {
                let slug = slug(title);
                let n = slugs.entry(slug.clone()).or_default();
                let anchor = if *n == 0 { slug } else { format!("{slug}-{n}") };
                *n += 1;
                let before = state;
                starts = level <= INDEXED_LEVELS || index.contains_key(&anchor);
                if let Some((class, status)) = index.get(&anchor) {
                    found += 1;
                    state = (*class, status);
                } else if level <= INDEXED_LEVELS {
                    state = (Authority::Unresolved, "not listed");
                }
                starts |= state != before;
            }
            let included = state.0.in_force();
            let out = if included { &mut kept } else { &mut withheld };
            *out += line;
            out.push('\n');
            if starts {
                // What the reader sees has to say so when it is not simply approved.
                if state.0 != Authority::Active {
                    *out += &format!("[{}: {} in {}]\n", state.0, state.1, self.index);
                }
                passages.push(Passage {
                    line: first + i,
                    heading: heading(line)
                        .map_or("(before the first heading)", |(_, t)| t)
                        .into(),
                    authority: state.0,
                    included,
                    basis: format!("{} in {}", state.1, self.index),
                });
            }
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
        (kept.trim().into(), withheld.trim().into(), passages)
    }
}

/// How the index marks a row that is a record or example.
const NOT_A_RULE: &str = "non-normative; approves nothing";

/// The index lists headings down to this level. Deeper ones belong to the section above them.
const INDEXED_LEVELS: usize = 3;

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
fn read_index(
    text: &str,
    index: &str,
    problems: &mut Vec<Issue>,
) -> Result<HashMap<String, Sections>, String> {
    let mut out: HashMap<String, Sections> = HashMap::new();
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
            columns = Some((r, s, at("Note"), cells.len()));
            continue;
        }
        let (Some(file), Some((r, s, note, width))) = (&file, columns) else {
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
        // "Mixed" is not a status: some of the section is not in force, and the index names only lines
        // where a marker appears, not where the passage ends. So the whole section is withheld.
        let mut class = Authority::from_status(cells[s]).unwrap_or(Authority::Unresolved);
        let mut status = cells[s].to_string();
        // An "Approved" record or example is approved as a record. The index says it approves no rule.
        if note.is_some_and(|n| cells[n].contains(NOT_A_RULE)) {
            class = class.max(Authority::Reference);
            status += ", but marked non-normative";
        }
        let sections = out.entry(file.clone()).or_default();
        match sections.get(anchor) {
            Some((earlier, _)) if *earlier != class => {
                problems.push(issue("authority conflict", index, format!("{file}#{anchor} is listed as both {earlier} and {class}; treated as unresolved")));
                sections.insert(
                    anchor.to_string(),
                    (
                        Authority::Unresolved,
                        "listed twice with different statuses".into(),
                    ),
                );
            }
            Some(_) => {}
            None => {
                sections.insert(anchor.to_string(), (class, status));
            }
        }
    }
    if out.is_empty() {
        Err("no section table could be read".into())
    } else {
        Ok(out)
    }
}
