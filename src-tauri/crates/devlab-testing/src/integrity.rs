//! Finds holes in a ruleset by reading it, without playing and without an AI.

use std::collections::HashSet;

use devlab_contracts::{Authority, Issue, Note, RuleBook, key};
use devlab_mechanics::Engine;
use devlab_mechanics::engine::read_path;
use devlab_mechanics::formula::Formula;
use devlab_mechanics::spec::{Mechanic, Rule};

/// Why no run on this vault can show that every applicable rule was used. The first two always hold:
/// matching words is not understanding, and no code here can prove that a list of rules is whole.
pub fn coverage_limits(book: &RuleBook) -> Vec<String> {
    let mut out = vec!["Rules are found by matching listed words. An action that matches none is reported as unknown.".to_string()];
    let lists: Vec<_> = book
        .active_of("inventory")
        .map(|(_, n)| n.title.as_str())
        .collect();
    out.push(if lists.is_empty() {
        "No inventory says which rules should exist, so a missing one may go unnoticed.".into()
    } else {
        format!(
            "The inventory ({}) is written by hand, and nothing shows that it lists every rule.",
            lists.join(", ")
        )
    });
    let unresolved = book
        .notes
        .iter()
        .filter(|n| n.authority == Authority::Unresolved)
        .count();
    let partial = book
        .notes
        .iter()
        .filter(|n| n.active() && !n.withheld.is_empty())
        .count();
    if unresolved > 0 {
        out.push(format!(
            "{unresolved} note(s) were left out because nothing shows they are in force."
        ));
    }
    if partial > 0 {
        out.push(format!("{partial} active note(s) have sections that were left out because nothing shows that all of their text is in force."));
    }
    out
}

pub fn check(engine: &Engine) -> Vec<Issue> {
    let mut found = vec![];
    for kind in [
        "mechanic",
        "condition",
        "resolution",
        "exemption",
        "inventory",
    ] {
        for (_, note) in engine.book.active_of(kind) {
            let mut c = Checker {
                engine,
                note,
                found: &mut found,
            };
            // By path, so that a note is still checked when its id is claimed twice.
            match engine.rule(note.path.trim_end_matches(".md")) {
                Ok((_, rule)) => c.rule(rule),
                Err((_, why)) => c.add("not executable", why),
            }
        }
    }
    let listed: HashSet<&str> = engine
        .book
        .active_of("inventory")
        .filter_map(|(_, n)| engine.rule(n.path.trim_end_matches(".md")).ok())
        .flat_map(|(_, r)| {
            if let Rule::Inventory(e) = r {
                e.as_slice()
            } else {
                &[]
            }
        })
        .filter_map(|e| engine.rule(&e.rule).ok())
        .map(|(n, _)| n.id.as_str())
        .collect();
    if engine.book.active_of("inventory").next().is_some() {
        for (n, _) in engine
            .mechanics()
            .filter(|(n, _)| !listed.contains(n.id.as_str()))
        {
            found.push(Issue {
                kind: "not in inventory".into(),
                location: n.path.clone(),
                detail: format!("{} is executable, but no inventory lists it", n.title),
            });
        }
    }
    found
}

struct Checker<'a> {
    engine: &'a Engine,
    note: &'a Note,
    found: &'a mut Vec<Issue>,
}

impl Checker<'_> {
    fn add(&mut self, kind: &str, detail: String) {
        self.found.push(Issue {
            kind: kind.into(),
            location: self.note.path.clone(),
            detail,
        });
    }

    /// Reports names that nothing defines, which are usually misspellings.
    fn formula(&mut self, what: &str, f: &Formula, locals: &HashSet<&str>) {
        for name in f.names() {
            let known = match name.split_once('.') {
                Some(("actor" | "target", path)) => self
                    .engine
                    .state
                    .values()
                    .any(|s| read_path(s, path).is_some()),
                Some(_) => false,
                None => locals.contains(name),
            };
            if !known {
                self.add(
                    "unknown value",
                    format!("{what} uses {name}, which nothing defines"),
                );
            }
        }
    }

    fn rule(&mut self, rule: &Rule) {
        match rule {
            Rule::Condition(c) => {
                self.formula("when", &c.when, &HashSet::new());
                self.formula("modifier", &c.modifier, &HashSet::new());
            }
            Rule::Resolution(l) => {
                self.formula("roll", &l.roll, &HashSet::from(["goal"]));
                for o in &l.outcomes {
                    self.formula(&o.name, &o.when, &HashSet::from(["goal", "roll"]));
                }
            }
            Rule::Mechanic(m) => self.mechanic(m),
            Rule::Exemption(x) => {
                if x.covers.is_empty() {
                    self.add("empty exemption", "it covers nothing".into());
                }
            }
            Rule::Inventory(entries) => {
                for e in entries {
                    match self.engine.rule(&e.rule) {
                        Ok((_, Rule::Mechanic(_))) => {}
                        Ok((n, _)) => self.add(
                            "missing executable definition",
                            format!(
                                "'{}' is a {}, not a mechanic ({})",
                                n.title, n.kind, e.source
                            ),
                        ),
                        Err((_, why)) => self.add(
                            "missing executable definition",
                            format!("{why} ({})", e.source),
                        ),
                    }
                }
            }
        }
    }

    fn mechanic(&mut self, m: &Mechanic) {
        if m.triggers.is_empty() {
            self.add(
                "no triggers",
                "only its name can make this mechanic mandatory".into(),
            );
        }
        let mut problems: Vec<String> = m
            .expects
            .iter()
            .filter_map(|e| self.engine.rule(e).err())
            .map(|e| e.1)
            .collect();
        let ladder = m.resolution.as_ref().map(|r| self.engine.ladder(r));
        if let Some(Err((_, why))) = &ladder {
            problems.push(why.clone());
        }
        for why in problems {
            self.add("missing dependency", why);
        }

        let mut locals: HashSet<&str> = m.params.keys().map(String::as_str).collect();
        for p in m.params.values() {
            for f in p.choices.values() {
                self.formula("a parameter", f, &HashSet::new());
            }
        }
        for r in &m.requires {
            self.formula("requires", &r.when, &locals);
        }
        locals.insert("modifiers");
        if let Some(t) = &m.target {
            self.formula("target", t, &locals);
        }
        locals.extend(["goal", "roll"]);
        for step in m.cost.iter().chain(m.effects.iter().flat_map(|e| &e.steps)) {
            self.formula("an effect", &step.formula, &locals);
            if step.path.contains('.') {
                match Formula::parse(&step.path) {
                    Ok(f) => self.formula("an effect", &f, &locals),
                    Err(e) => self.add("bad formula", e),
                }
            } else {
                locals.insert(&step.path);
            }
        }

        if let Some(Ok((_, ladder))) = ladder {
            let covered: HashSet<String> = m
                .effects
                .iter()
                .flat_map(|e| &e.outcome)
                .map(|o| key(o))
                .collect();
            for o in &ladder.outcomes {
                let group = if o.success {
                    "any success"
                } else {
                    "any failure"
                };
                if !["always", group, &key(&o.name)]
                    .iter()
                    .any(|n| covered.contains(*n))
                {
                    self.add(
                        "undefined outcome",
                        format!(
                            "{} does not say what happens on: {}",
                            self.note.title, o.name
                        ),
                    );
                }
            }
        }
    }
}
