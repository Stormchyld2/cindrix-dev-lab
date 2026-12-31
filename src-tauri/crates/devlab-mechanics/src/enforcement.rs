//! Finds which rules an action calls for, and refuses rulings that disagree.
//!
//! The finding comes from the player's words and the vault's own definitions. The AI has no part
//! in it. When the engine cannot tell, the answer is a refusal, never "no rule applies".

use std::collections::BTreeMap;

use devlab_contracts::{
    Applicability, Coverage, CoverageStatus as Status, Decision, Disposition, Match, Note,
    Resolution, Verdict, key, link_name,
};

use crate::engine::Engine;
use crate::spec::Rule;

/// Words that may surround an exempt act without changing it. Any other word voids the exemption,
/// so "I check the time" is exempt and "I check the time bomb" is not.
const FILLER: [&str; 6] = ["i", "we", "just", "now", "again", "quickly"];

fn words(text: &str) -> Vec<String> {
    let text = text.to_lowercase().replace(['\'', '’'], "");
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(String::from)
        .collect()
}

/// True when `word` is `base` or a regular form of it, such as "grabs" or "grabbing" for "grab".
fn form_of(word: &str, base: &str) -> bool {
    if word == base {
        return true;
    }
    let stem = base.strip_suffix('e').unwrap_or(base);
    let last = base.chars().last().unwrap_or(' ');
    ["s", "es"]
        .iter()
        .any(|end| word.strip_suffix(end) == Some(base))
        || ["ed", "ing"].iter().any(|end| {
            word.strip_suffix(end)
                .is_some_and(|w| w == base || w == stem || w.strip_suffix(last) == Some(base))
        })
}

/// Every place where `phrase` appears in `text`, as word positions.
fn spans(text: &[String], phrase: &str) -> Vec<(usize, usize)> {
    let phrase = words(phrase);
    if phrase.is_empty() {
        return vec![];
    }
    let hit = |w: &[String]| w.iter().zip(&phrase).all(|(a, b)| form_of(a, b));
    (0..text.len().saturating_sub(phrase.len() - 1))
        .filter(|&i| hit(&text[i..i + phrase.len()]))
        .map(|i| (i, i + phrase.len()))
        .collect()
}

/// One rule that could apply, with everything that would call for it.
struct Candidate {
    source: String,
    phrases: Vec<String>,
    not_executable: Option<String>,
}

fn names(note: &Note) -> Vec<String> {
    [&note.id, &note.title]
        .into_iter()
        .chain(&note.aliases)
        .cloned()
        .collect()
}

impl Engine {
    /// Everything the vault says could be mandatory: its mechanics, and any inventory of expected
    /// rules. The inventory is written separately, so it can name a rule that has no definition.
    fn candidates(&self, faults: &mut Vec<String>) -> BTreeMap<String, Candidate> {
        let mut out: BTreeMap<String, Candidate> = BTreeMap::new();
        for (_, note) in self.book.active_of("mechanic") {
            let by_path = note.path.trim_end_matches(".md");
            let mut c = Candidate {
                source: note.path.clone(),
                phrases: names(note),
                not_executable: None,
            };
            match self.rule(by_path) {
                Ok((_, Rule::Mechanic(m))) => c.phrases.extend(m.triggers.iter().cloned()),
                Ok(_) => {}
                Err((Status::Error, why)) => faults.push(why),
                Err((_, why)) => c.not_executable = Some(why),
            }
            // Two notes with one id are a contradiction the engine must not settle by itself.
            if let Err((_, why)) = self.rule(&note.id) {
                c.not_executable.get_or_insert(why);
            }
            out.entry(note.id.clone())
                .and_modify(|e| e.phrases.append(&mut c.phrases))
                .or_insert(c);
        }
        for (_, note) in self.book.active_of("inventory") {
            let entries = match self.rule(note.path.trim_end_matches(".md")) {
                Ok((_, Rule::Inventory(entries))) => entries,
                Ok(_) => continue,
                Err((_, why)) => {
                    faults.push(why);
                    continue;
                }
            };
            for e in entries {
                let found = self.rule(&e.rule);
                let id = found
                    .as_ref()
                    .map_or_else(|_| link_name(&e.rule).to_string(), |(n, _)| n.id.clone());
                let not_executable = match found {
                    Ok((_, Rule::Mechanic(_))) => None,
                    Ok((n, _)) => Some(format!("'{}' is a {}, not a mechanic", n.title, n.kind)),
                    Err((_, why)) => Some(why),
                };
                let mut phrases = e.triggers.clone();
                phrases.push(link_name(&e.rule).into());
                let c = out.entry(id).or_insert(Candidate {
                    source: note.path.clone(),
                    phrases: vec![],
                    not_executable,
                });
                c.phrases.append(&mut phrases);
            }
        }
        out
    }

    /// Works out from the player's words which rules must be used.
    pub fn identify(&self, action: &str) -> Applicability {
        let text = words(action);
        let mut found = Applicability::default();
        let candidates = self.candidates(&mut found.faults);
        let hits: Vec<(&String, (usize, usize))> = candidates
            .iter()
            .flat_map(|(id, c)| {
                c.phrases
                    .iter()
                    .flat_map(|p| spans(&text, p))
                    .map(move |s| (id, s))
            })
            .collect();
        // "Suppressing fire" also contains "fire". The longer phrase is the one that was meant.
        let inside = |id: &String, (a, b): (usize, usize)| {
            hits.iter()
                .any(|(other, (x, y))| *other != id && *x <= a && b <= *y && y - x > b - a)
        };
        for (id, c) in &candidates {
            let best = hits
                .iter()
                .filter(|(h, s)| *h == id && !inside(id, *s))
                .max_by_key(|(_, (a, b))| b - a);
            match best {
                Some((_, (a, b))) => found.mandatory.push(Match {
                    rule: id.clone(),
                    words: text[*a..*b].join(" "),
                    source: c.source.clone(),
                    not_executable: c.not_executable.clone(),
                }),
                None => {
                    let named = hits.iter().any(|(h, _)| *h == id);
                    let reason = if named {
                        "its words appear only inside a longer match"
                    } else {
                        "none of its words appear in the action"
                    };
                    found.ruled_out.push(Coverage {
                        rule: id.clone(),
                        status: Status::NotApplicable,
                        reason: reason.into(),
                    });
                }
            }
        }
        if found.mandatory.is_empty() {
            self.exempt(&text, &mut found);
        }
        found
    }

    /// Looks for a written rule that says the action needs no mechanic.
    fn exempt(&self, text: &[String], found: &mut Applicability) {
        for (_, note) in self.book.active_of("exemption") {
            let Ok((_, Rule::Exemption(x))) = self.rule(note.path.trim_end_matches(".md")) else {
                continue;
            };
            // The phrase that explains the most of the action is the one that was meant.
            let Some((a, b)) = x
                .covers
                .iter()
                .flat_map(|p| spans(text, p))
                .max_by_key(|(a, b)| b - a)
            else {
                continue;
            };
            let said = text[a..b].join(" ");
            let refused = text[..a]
                .iter()
                .chain(&text[b..])
                .find(|w| !FILLER.contains(&w.as_str()))
                .map(|w| {
                    format!(
                        "'{said}' is exempt under {}, but \"{w}\" is not part of that",
                        note.title
                    )
                });
            match refused {
                Some(why) => found.exemption_refused = Some(why),
                None => {
                    found.exemption = Some(Match {
                        rule: note.id.clone(),
                        words: said,
                        source: note.path.clone(),
                        not_executable: None,
                    });
                    found.exemption_refused = None;
                    return;
                }
            }
        }
    }

    /// Checks a GM ruling against the engine's finding. `Ok` gives the basis for accepting it.
    pub fn judge(&self, found: &Applicability, d: &Decision) -> Result<String, String> {
        let list = found
            .mandatory
            .iter()
            .map(|m| m.rule.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let words = found.mandatory.first().map_or("", |m| &m.words);
        match d.decision {
            _ if !found.faults.is_empty() => Err(format!(
                "applicability cannot be established: {}",
                found.faults.join("; ")
            )),
            Verdict::Resolve
                if found.mandatory.len() == 1 && found.mandatory[0].rule == d.mechanic =>
            {
                Ok(format!("\"{words}\" calls for {list}"))
            }
            Verdict::Resolve if found.mandatory.is_empty() => Err(format!(
                "nothing in the action calls for {}, so the engine cannot confirm that it applies",
                d.mechanic
            )),
            Verdict::Resolve => Err(format!(
                "it chose {}, but \"{words}\" makes {list} mandatory",
                d.mechanic
            )),
            Verdict::NoRuleNeeded if !found.mandatory.is_empty() => Err(format!(
                "it said no rule is needed, but \"{words}\" makes {list} mandatory"
            )),
            Verdict::NoRuleNeeded => match &found.exemption {
                Some(x) => Ok(format!("{} exempts \"{}\"", x.rule, x.words)),
                None => Err(match &found.exemption_refused {
                    Some(why) => format!("it said no rule is needed. {why}"),
                    None => {
                        "it said no rule is needed, but no written rule exempts this action".into()
                    }
                }),
            },
            Verdict::RuleGap if !found.mandatory.is_empty() => Err(format!(
                "it reported a gap (\"{}\"), but \"{words}\" makes {list} mandatory",
                d.gap
            )),
            Verdict::RuleGap => Ok("the engine found no rule for this action either".into()),
        }
    }
}

/// Lists mandatory rules that a finished action has no evaluation record for. An action that was
/// never finished already carries its own finding.
pub fn omitted<'a>(found: &'a Applicability, r: &Resolution) -> Vec<&'a str> {
    if !matches!(r.disposition, Disposition::Resolved | Disposition::Blocked) {
        return vec![];
    }
    let seen = |id: &str| r.coverage.iter().any(|c| key(&c.rule) == key(id));
    found
        .mandatory
        .iter()
        .map(|m| m.rule.as_str())
        .filter(|id| !seen(id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_word_forms_match_and_others_do_not() {
        for (word, base) in [
            ("shoots", "shoot"),
            ("firing", "fire"),
            ("fired", "fire"),
            ("grabbing", "grab"),
            ("patches", "patch"),
            ("hacked", "hack"),
        ] {
            assert!(form_of(word, base), "{word} {base}");
        }
        for (word, base) in [
            ("shooter", "shoot"),
            ("fir", "fire"),
            ("king", "k1"),
            ("shot", "shoot"),
            ("sing", "s1"),
        ] {
            assert!(!form_of(word, base), "{word} {base}");
        }
    }

    #[test]
    fn phrases_match_whole_words_in_order() {
        let text = words("I LAY down suppressing-fire, don't I?");
        assert_eq!(spans(&text, "Suppressing Fire"), [(3, 5)]);
        assert_eq!(spans(&text, "dont"), [(5, 6)]);
        assert!(
            spans(&text, "fire suppressing").is_empty()
                && spans(&text, "ire").is_empty()
                && spans(&text, "").is_empty()
        );
    }
}
