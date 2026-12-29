//! Read-only, location-independent index of a Markdown vault.
//!
//! Notes are found by id, title, alias or filename, never by folder. Both `[[wikilinks]]` and
//! ordinary relative Markdown links are followed.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

use devlab_contracts::{Issue, Note, RuleBook, key, link_name};
use regex::Regex;
use serde_json::Value;
use sha2::{Digest, Sha256};
use walkdir::WalkDir;

static FRONT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?sm)\A---[ \t]*\r?\n(.*?)^---[ \t]*(?:\r?\n|\z)").unwrap());
static WIKI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[[^\[\]\n]+\]\]").unwrap());
static MARKDOWN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"\]\(\s*(?:<([^>\n]+)>|((?:[^()\s]|\([^()\s]*\))+))(?:\s+"[^"\n]*")?\s*\)"#).unwrap()
});
static INLINE_CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`\n]*`").unwrap());
static ATTACHMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\.(png|jpe?g|gif|svg|webp|bmp|pdf|mp3|wav|ogg|mp4|webm|canvas|base|csv|json|ya?ml)$").unwrap()
});
static SCHEME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^([a-z][a-z0-9+.-]*:|//)").unwrap());

pub struct Vault {
    pub root: PathBuf,
    pub book: Arc<RuleBook>,
    pub problems: Vec<Issue>,
    /// Changes whenever any note's path or content changes.
    pub fingerprint: String,
}

fn issue(kind: &str, location: &str, detail: impl Into<String>) -> Issue {
    Issue { kind: kind.into(), location: location.into(), detail: detail.into() }
}

fn strings(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::Array(a)) => a.iter().filter_map(text).collect(),
        Some(v) => text(v).into_iter().collect(),
        None => vec![],
    }
}

fn text(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// Drops fenced blocks and inline code, whose brackets are not links.
fn without_code(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut fence: Option<(char, usize)> = None;
    for line in body.lines() {
        let t = line.trim_start();
        let c = t.chars().next().unwrap_or(' ');
        let run = t.chars().take_while(|&x| x == c).count();
        let marks = matches!(c, '`' | '~') && run >= 3;
        match fence {
            Some((f, n)) => {
                if marks && c == f && run >= n && t[run..].trim().is_empty() {
                    fence = None;
                }
            }
            None if marks => fence = Some((c, run)),
            None => {
                out.push_str(&INLINE_CODE.replace_all(line, ""));
                out.push('\n');
            }
        }
    }
    out
}

fn percent_decode(s: &str) -> String {
    let (b, mut out, mut i) = (s.as_bytes(), Vec::new(), 0);
    while i < b.len() {
        let hex = (b[i] == b'%').then(|| b.get(i + 1..i + 3)).flatten();
        let byte = hex.and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
        out.push(byte.unwrap_or(b[i]));
        i += if byte.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Vault-relative path of a Markdown link, or `None` when it climbs out of the vault.
fn join(from: &str, link: &str) -> Option<String> {
    let mut parts: Vec<&str> = if link.starts_with('/') { vec![] } else { from.split('/').collect() };
    parts.pop();
    for p in link.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            p => parts.push(p),
        }
    }
    Some(parts.join("/"))
}

impl Vault {
    pub fn open(root: &Path) -> io::Result<Self> {
        let root = root.canonicalize()?;
        if !root.is_dir() {
            return Err(io::Error::other(format!("{} is not a folder", root.display())));
        }
        let (mut notes, mut problems) = (vec![], vec![]);
        let mut md_links: Vec<(usize, String)> = vec![];
        let mut hash = Sha256::new();
        // Links on disk are not followed, so a vault cannot pull in files from outside itself.
        let walk = WalkDir::new(&root).sort_by_file_name().into_iter().filter_entry(|e| {
            e.depth() == 0 || !e.file_name().to_string_lossy().starts_with('.')
        });
        for entry in walk {
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    problems.push(issue("unreadable", &root.to_string_lossy(), e.to_string()));
                    continue;
                }
            };
            if !entry.file_type().is_file() || entry.path().extension().is_none_or(|x| x != "md") {
                continue;
            }
            let rel = entry.path().strip_prefix(&root).unwrap_or(entry.path());
            let rel = rel.iter().map(|p| p.to_string_lossy()).collect::<Vec<_>>().join("/");
            let raw = match fs::read(entry.path()) {
                Ok(raw) => raw,
                Err(e) => {
                    problems.push(issue("unreadable", &rel, e.to_string()));
                    continue;
                }
            };
            hash.update(rel.as_bytes());
            hash.update([0]);
            hash.update(Sha256::digest(&raw));
            let found = parse(&rel, &String::from_utf8_lossy(&raw), &mut problems);
            md_links.extend(found.1.into_iter().map(|l| (notes.len(), l)));
            notes.push(found.0);
        }
        let fingerprint = hash.finalize().iter().take(8).map(|b| format!("{b:02x}")).collect();
        let mut vault = Self { root, book: Arc::default(), problems, fingerprint };
        vault.link_paths(&mut notes, md_links);
        vault.book = Arc::new(RuleBook::new(notes));
        vault.check_names();
        Ok(vault)
    }

    /// Resolves ordinary Markdown links by path and adds the good ones to each note's links.
    fn link_paths(&mut self, notes: &mut [Note], links: Vec<(usize, String)>) {
        let known: HashSet<String> = notes.iter().map(|n| n.path.clone()).collect();
        for (i, link) in links {
            let from = notes[i].path.clone();
            match join(&from, &link) {
                Some(path) if known.contains(&path) => {
                    let name = path.trim_end_matches(".md").to_string();
                    if !notes[i].links.contains(&name) {
                        notes[i].links.push(name);
                    }
                }
                Some(path) if self.root.join(&path).is_file() => {} // in a hidden folder
                Some(path) => self.problems.push(issue("broken link", &from, format!("no file at {path}"))),
                None => self.problems.push(issue("broken link", &from, format!("{link} points outside the vault"))),
            }
        }
    }

    fn check_names(&mut self) {
        let mut found = vec![];
        let mut ids: BTreeMap<String, Vec<&str>> = BTreeMap::new();
        for note in &self.book.notes {
            if note.active() && note.meta.get("id").is_some() {
                ids.entry(key(&note.id)).or_default().push(&note.path);
            }
            for link in &note.links {
                match self.book.find(link)[..] {
                    [] => found.push(issue("broken link", &note.path, format!("[[{link}]] matches no note"))),
                    [_] => {}
                    ref many if many.iter().any(|&i| self.book.notes[i].path.trim_end_matches(".md") == link) => {}
                    ref many => {
                        let paths: Vec<_> = many.iter().map(|&i| self.book.notes[i].path.as_str()).collect();
                        found.push(issue("ambiguous link", &note.path, format!("[[{link}]] matches {}", paths.join(", "))));
                    }
                }
            }
        }
        for (id, paths) in ids.iter().filter(|(_, p)| p.len() > 1) {
            found.push(issue("duplicate id", id, paths.join(", ")));
        }
        self.problems.extend(found);
    }

    /// Keyword search over active notes, then one step along the links of each hit.
    pub fn search(&self, query: &str, limit: usize) -> Vec<&Note> {
        let words = |s: &str| -> HashSet<String> {
            s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() >= 3).map(String::from).collect()
        };
        let query = words(query);
        let mut scored: Vec<(usize, usize)> = vec![];
        for (i, n) in self.book.notes.iter().enumerate().filter(|(_, n)| n.active()) {
            let head = words(&[&[n.id.clone(), n.title.clone()][..], &n.aliases, &n.tags].concat().join(" "));
            let score = 5 * query.intersection(&head).count() + query.intersection(&words(&n.body)).count();
            if score > 0 {
                scored.push((score, i));
            }
        }
        scored.sort_by_key(|&(score, i)| (std::cmp::Reverse(score), i));
        let mut hits: Vec<&Note> = scored.iter().take(limit).map(|&(_, i)| &self.book.notes[i]).collect();
        for n in hits.clone() {
            for linked in n.links.iter().filter_map(|l| self.book.get(l)) {
                if hits.len() < limit * 2 && !hits.iter().any(|h| h.path == linked.path) {
                    hits.push(linked);
                }
            }
        }
        hits
    }

    pub fn counts(&self) -> Vec<(String, usize)> {
        let mut c: HashMap<&str, usize> = HashMap::new();
        for n in &self.book.notes {
            *c.entry(&n.kind).or_default() += 1;
        }
        let mut c: Vec<_> = c.into_iter().map(|(k, n)| (k.to_string(), n)).collect();
        c.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        c
    }
}

/// Returns the note and its relative Markdown links, which need the full file list to resolve.
fn parse(rel: &str, raw: &str, problems: &mut Vec<Issue>) -> (Note, Vec<String>) {
    let raw = raw.trim_start_matches('\u{feff}');
    let (mut meta, mut body) = (Value::Null, raw);
    if let Some(m) = FRONT.captures(raw) {
        body = &raw[m.get(0).unwrap().end()..];
        match serde_norway::from_str::<Value>(&m[1]) {
            Ok(v @ (Value::Object(_) | Value::Null)) => meta = v,
            Ok(_) => problems.push(issue("bad frontmatter", rel, "frontmatter is not a set of keys")),
            Err(e) => problems.push(issue("bad frontmatter", rel, e.to_string())),
        }
    }
    let prose = without_code(body);
    let mut links: Vec<String> = vec![];
    for m in WIKI.find_iter(&prose) {
        let name = link_name(m.as_str()).trim_end_matches(".md").to_string();
        if !name.is_empty() && !ATTACHMENT.is_match(&name) && !links.contains(&name) {
            links.push(name);
        }
    }
    let mut paths = vec![];
    for m in MARKDOWN.captures_iter(&prose) {
        let target = m.get(1).or(m.get(2)).map_or("", |t| t.as_str());
        if SCHEME.is_match(target) {
            continue;
        }
        let path = percent_decode(target.split('#').next().unwrap_or(""));
        if path.ends_with(".md") && !paths.contains(&path) {
            paths.push(path);
        }
    }
    let stem = rel.rsplit('/').next().unwrap_or(rel).trim_end_matches(".md");
    let field = |k: &str| meta.get(k).and_then(text);
    let note = Note {
        id: field("id").unwrap_or_else(|| stem.into()),
        title: field("title").unwrap_or_else(|| stem.into()),
        kind: field("type").unwrap_or_else(|| "note".into()).to_lowercase(),
        status: field("status").unwrap_or_else(|| "active".into()).to_lowercase(),
        aliases: strings(meta.get("aliases")),
        tags: strings(meta.get("tags")),
        body: body.trim().into(),
        path: rel.into(),
        links,
        meta,
    };
    (note, paths)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vault(files: &[(&str, &str)]) -> (tempfile::TempDir, Vault) {
        let dir = tempfile::tempdir().unwrap();
        for (name, text) in files {
            let p = dir.path().join(name);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        }
        let v = Vault::open(dir.path()).unwrap();
        (dir, v)
    }

    fn kinds(v: &Vault) -> Vec<&str> {
        let mut k: Vec<_> = v.problems.iter().map(|p| p.kind.as_str()).collect();
        k.sort();
        k
    }

    #[test]
    fn finds_notes_by_any_name_and_reports_problems() {
        let (_d, v) = vault(&[
            ("a/One.md", "---\r\nid: one\r\naliases: [Uno]\r\n---\r\n[[Uno]] [[two#Part|label]] [[gone]] [[map.png]] `[[code]]`"),
            ("b/Two.md", "---\nid: two\n---\n~~~\n[[in a fence]]\n~~~"),
            ("c/Dup.md", "---\nid: two\n---\n"),
            ("d/Bad.md", "---\nid: [unclosed\n---\n"),
            (".obsidian/x.md", "---\nid: hidden\n---\n"),
        ]);
        assert_eq!(v.book.get("UNO").unwrap().id, "one");
        assert_eq!(v.book.get("one").unwrap().title, "One");
        assert!(v.book.find("hidden").is_empty());
        assert!(v.book.get("two").is_none(), "two active notes claim this id");
        assert_eq!(kinds(&v), ["ambiguous link", "bad frontmatter", "broken link", "duplicate id"]);
    }

    #[test]
    fn follows_relative_markdown_links() {
        let (_d, v) = vault(&[
            ("Rules/Core.md", "[a](Sub/My%20Rule%20%281%29.md#x) [b](../Other.md \"t\") [c](<Sub/My Rule (1).md>) [w](https://x.y/z.md)\n[bad](nope.md) [out](../../../etc.md) [img](x.png)"),
            ("Rules/Sub/My Rule (1).md", "[up](../Core.md)"),
            ("Other.md", ""),
        ]);
        assert_eq!(v.book.get("Core").unwrap().links, ["Rules/Sub/My Rule (1)", "Other"]);
        assert_eq!(kinds(&v), ["broken link", "broken link"]);
        assert!(v.problems[1].detail.contains("outside"));
    }

    #[test]
    fn inactive_notes_yield_to_active_ones() {
        let (_d, v) = vault(&[("old/Cover.md", "---\nstatus: superseded\n---\n"), ("new/Cover.md", "")]);
        assert_eq!(v.book.get("cover").unwrap().path, "new/Cover.md");
        assert!(v.problems.is_empty());
    }

    #[test]
    fn fingerprint_tracks_content() {
        let (d, a) = vault(&[("A.md", "x")]);
        assert_eq!(a.fingerprint, Vault::open(d.path()).unwrap().fingerprint);
        fs::write(d.path().join("A.md"), "y").unwrap();
        assert_ne!(a.fingerprint, Vault::open(d.path()).unwrap().fingerprint);
    }
}
