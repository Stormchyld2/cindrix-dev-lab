# Development register

Owner agreement 2026-12-26: overall product scope and feature catalogue direction approved; not authorization to implement every feature immediately. All 135 individual capabilities remain proposed pending review and donor assessment. Owner explicitly requires established Cindrix stack.

| Package | Scope | Status |
|---|---|---|
| DL-00 | Donor assessment and architecture | Outstanding. One file is assessed: Codex `checks.ts` ([assessment](CODEX-D100-ASSESSMENT.md)) |
| DL-01 | Workspace, vault indexing and knowledge engine | Partly implemented, headless, in review. No workspace |
| DL-02 | Rules integrity and mechanical engine | Partly implemented, headless, in review. No Foundation mappings |
| DL-03 | Probability, simulation and regression | Planned |
| DL-04 | AI integration and interactive solo playtesting | Partly implemented, headless, in review. Never run with a real model |
| DL-05 | Automated playtesting and consolidated reporting | Planned. A single-run report exists; no automated playtesting |
| DL-06 | Native Windows validation and acceptance | Planned |

| Release | Scope |
|---|---|
| v0.1 | Workspace, knowledge indexing and rules integrity |
| v0.2 | Mechanical testing and probability analysis |
| v0.3 | Scenario simulation and regression testing |
| v0.4 | AI Gamemaster and interactive solo play |
| v0.5 | Automated AI playtesting |
| v1.0 | Integrated reporting, native validation and acceptance |

## Implementation status, 2026-12-31

This section describes the `dev/rust-engine` branch, which is awaiting owner review and is not merged. "In review" above means that and nothing more. No package, release or feature has been accepted.

| Label | Meaning here |
|---|---|
| Implemented | Real code runs and automated tests exercise it. It does not mean complete, accepted or proven on Windows |
| Partial | Some of the described behaviour is implemented; the missing part is named |
| Scaffolding | Structure that exists so later work can attach to it |
| Mocked | A stand-in used in place of the real thing |
| Proposed | Written in documents only; no code |

### Permanent core components
Components are those in CORE-AND-PLUGIN-ARCHITECTURE.md, sections 1 and 9.

| Component | Status | What exists | What is missing |
|---|---|---|---|
| Application shell | Proposed | Nothing. The `devlab` command is a developer tool, not the shell | Tauri host, Svelte interface, navigation, themes, workspaces |
| AI Gamemaster | Partial | Turn loop, ruling validation, one retry, rule-gap findings, narration step, terminal play | Any run with a real model, NPC dialogue and behaviour, memory beyond four recent turns, campaigns |
| Game simulator | Proposed | Nothing. Scenario opponents repeat one fixed mechanic, which is not a simulator | AI players, procedural players, batches, hybrid mode |
| Mechanical engine | Partial | Seeded dice, formula language, outcome ladders, prerequisites, costs, conditions, effects, all-or-nothing state changes | Initiative, durations, random tables, retries, pushes, combined skills, advancement; caps on engine-applied conditions; every Foundation mapping. Opposed checks, one penalty cap and progress tracking can be written as definitions and exist only as test data |
| Mechanical enforcement | Partial | The engine identifies mandatory mechanics from the player's words, refuses GM rulings that disagree, requires a written exemption for "no rule needed", stops on missing definitions, and records all of it per turn | Inventory built automatically from source text (today it is written by hand), triggered follow-ups, modules and precedence, checks on parameters (RE-03), understanding of wording that no trigger lists (RE-12) |
| Knowledge engine | Partial | Markdown index, frontmatter, links, keyword search, fingerprint, broken-link inventory, authority classification from declared conventions | JSON and YAML files, backlinks, refresh, game profiles, passage-level authority (RE-14) |
| Procedural engine | Proposed | Nothing | Weighted tables, oracles, behaviour profiles, utility scoring |
| LLM provider interface | Partial | Provider trait, local chat-API adapter | Lorekeeper, prompt budgeting, cancellation, roles, diagnostics |
| State management | Partial | In-memory sheets for one session | Saved sessions, checkpoints, campaigns, world state |
| Plugin manager | Proposed | Nothing | Everything |
| Configuration manager | Proposed | Nothing. Options are command-line flags | Application, game and module settings |
| Event bus | Scaffolding | A typed `Event` list written to `events.jsonl` through one callback | Subscribers, plugin access, job progress |
| Local storage | Partial | Run folders, append-only events, atomic report write, refusal to write inside a vault | Workspaces, recovery, schemas, migrations |

### Features touched
Of the 135 features in FEATURE-CATALOGUE.md, 38 have some code behind them and 97 have none. Only the 4 marked Implemented do what their catalogue line says, and only headlessly. This is a status record, not a change to any feature definition.

| Feature | Status | Evidence or gap |
|---|---|---|
| DL-F02 | Partial | Opens a folder by path; no loading interface |
| DL-F07 | Partial | Vault fingerprint only; no commit (RE-09) |
| DL-F08 | Partial | No code writes to a vault and run folders inside one are refused; no permission layer yet |
| DL-F09 | Implemented | Finds notes in any folder; skips hidden folders |
| DL-F10 | Partial | Markdown with YAML frontmatter; JSON and YAML files are not read |
| DL-F11 | Partial | Keyword search used by the GM loop and the `search` command; no interface |
| DL-F12 | Partial | Wikilinks and Markdown links; no backlinks |
| DL-F14 | Partial | Uses a frontmatter `id`; falls back to the filename, which is not stable |
| DL-F16 | Partial | Active, reference, proposed, unresolved, archived and superseded, from the note and from conventions the repository declares; provisional and marked passages are not separated (RE-14) |
| DL-F18 | Partial | Keyword match plus one link step; no budget (RE-08) |
| DL-F19 | Partial | Cites note IDs that were actually supplied; no passage or line |
| DL-F20 | Partial | Broken links with line and class (`links` command), ambiguous links, missing dependencies; not heading anchors, tables or entities in prose |
| DL-F22 | Partial | Two active notes with one name, and a note that claims to be active in an archived place; not conflicting text |
| DL-F23 | Partial | Missing dependencies and undefined outcomes in executable rules, and inventory entries with no definition |
| DL-F32 | Partial | Any number of any-sided dice, keep highest or lowest; no custom faces or exploding dice |
| DL-F33 | Implemented | Arithmetic, comparison, logic, floor, ceil, min, max, dice; size and depth limits |
| DL-F34 | Partial | Each condition once; a cap can be written into one mechanic, but conditions the engine applies have no categories (RE-05) |
| DL-F41 | Implemented | ChaCha8 with a pinned known-answer test |
| DL-F43 | Partial | Dice, target, modifiers, coverage and changes; not every formula step |
| DL-F54 | Partial | Scenario notes written by hand; no builder |
| DL-F67 | Partial | Works with scripted decisions and a stand-in server; no real model tried |
| DL-F68 | Partial | Stops on missing rules, unverifiable rulings and actions that need more than one mechanic; see RE-03 and RE-12 |
| DL-F74 | Partial | Text in a terminal, no grid |
| DL-F75 | Partial | Within one session only |
| DL-F76 | Partial | Transcript in the report; no journal |
| DL-F79 | Partial | Result line and coverage reasons; no plain-language explanation |
| DL-F83 | Partial | From the engine and from the GM; a gap the GM reports still needs a person to confirm it (RE-12) |
| DL-F92 | Partial | Turn limit, reply size limit, ten-minute timeout; no total budget |
| DL-F104 | Partial | Listed per run; no lasting register |
| DL-F106 | Partial | Turn, trigger and rolls in the same report; no direct link |
| DL-F107 | Partial | Seed, fingerprint and versions recorded; no step list |
| DL-F111 | Partial | Markdown report and JSON Lines events; no JSON report |
| DL-F112 | Partial | Inside the report and event log; no separate export |
| DL-F115 | Partial | Chat API for llama.cpp, Ollama and LM Studio; tested only against a stand-in server |
| DL-F120 | Implemented | Shape, mechanic, target, parameters and citations checked; one retry |
| DL-F121 | Partial | Tokens and seconds per call; no totals across runs |
| DL-F122 | Partial | No cloud provider and this-computer-only by default; no switch |
| DL-F123 | Partial | `check`, `roll`, `resolve` and scripted play need no AI; no procedural solo play |

### Foundation coverage
| Measure | Count | Basis |
|---|---|---|
| Foundation notes indexed | 699 | `devlab check` at 28c08fc |
| Foundation notes with an executable definition | 0 | No note has a `mechanic`, `resolution` or `condition` block |
| Mechanical Index subsystems with an executable mapping | 0 of 68 | `Development/MECHANICAL-INDEX.md`, rows MI-001 onward |
| Foundation rules reproduced in the synthetic vault | 3 | From `Resolution.md`: target and clamp (part of R01), difficulty ladder (R03), outcome bands (R06) |
| `Resolution.md` procedures transcribed in `fixtures/foundation-resolution` | 6 of 10 listed | Character check with assistance, competency and penalty cap; extended task; assured routine work; opposed check; chance roll; circumstance roll |
| `Resolution.md` procedures listed with no definition | 4 | Retry, pushed check, combined skills, sensory access (OD-32) |

All of these were copied by hand into test vaults. The engine did not load them from Foundation, and the owner has not approved them as a rule source. The list of ten was also made by hand. No claim of Foundation compatibility is made.

### Source authority of Foundation 28c08fc
From `devlab check`. The classes come from sentences in Foundation's own README files and from `Development/CANON-RULE-LEVEL-INDEX.md`; `adapters/foundation/authority.json` holds each quoted sentence and the file it is in.

| Class | Notes | Used as rules | Meaning |
|---|---|---|---|
| Active | 160 | Yes | Nothing in the repository marks the note otherwise. This includes 3 root documents, such as `AGENTS.md`, that are not game rules |
| Reference | 328 | No | Current, but the repository says it owns no rules: registers, governance, templates, validation, derived player and publication text, five research files |
| Proposed | 1 | No | "Nothing here is approved." |
| Archived | 168 | No | "Archived material has no active authority." |
| Superseded | 42 | No | In `Archive/Superseded Material` |
| Total | 699 | | Archived and superseded together are the 210 notes under `Archive/` |

### Tests by origin of the expected values
| Origin | Tests | Where |
|---|---|---|
| Transcribed from Foundation `Resolution.md` | 15 | `foundation_resolution.rs` (4), `foundation_procedures.rs` (10), the ladder test in `rules.rs` (1) |
| Recorded from the Python prototype | 2 | `parity.rs` |
| Owner's enforcement and authority requirements | 19 | `enforcement.rs` (13), `authority.rs` (6) |
| Worked by hand from the synthetic rules, or from this engine's own design | 37 | The other 13 in `rules.rs`, 2 fixture guards in `foundation_procedures.rs`, 5 in `cli.rs`, and 17 unit tests inside the crates |
| Total | 73 | |

Only the first row is evidence about Foundation, and only for the procedures it names.

### Open deficiencies
RE-01 to RE-11 were found by reading and probing the code on 2026-12-30. RE-12 to RE-16 were found while correcting RE-01 and RE-02 on 2026-12-31. The original wording of a changed row is in commit 99b9513.

| ID | Status | Deficiency | Effect or what remains |
|---|---|---|---|
| RE-01 | Corrected 2026-12-31, awaiting review | A GM ruling of "no rule needed" was accepted without any check | The engine now needs a written exemption and refuses the ruling otherwise. What remains is in RE-03, RE-12 and RE-13 |
| RE-02 | Corrected 2026-12-31, awaiting review | Authority was read only from a `status` field, which no Foundation note has | None of the 210 notes under Foundation `Archive/` is active, executable, or in ordinary search. What remains is in RE-14 |
| RE-03 | Open, narrowed | The GM model picks the target and parameters, including difficulty. It no longer picks the mechanic | The engine checks that a choice is legal, not that it is right. A model can still make an action easier or harder |
| RE-04 | Open, narrowed | An inventory note can now list rules that must exist, and a missing one is reported and stops play. Inventories are written by hand | A rule that nobody lists is still invisible. No inventory exists for Foundation beyond the ten `Resolution.md` procedures in the test vault |
| RE-05 | Open, narrowed | Modifiers from `condition` notes are one plain sum with no categories | The Foundation cap of -30 and its feasibility test can be written into a mechanic that reads the penalties from the sheet, and are tested that way. They cannot be applied to conditions the engine finds by itself. The earlier statement that the cap cannot be expressed was too broad |
| RE-06 | Open | A scenario `end_when` written as a single item instead of a list is ignored without an error | A scenario can run past its intended end. `opponent_params` values that are not text, numbers or true/false are also dropped |
| RE-07 | Open | Narration is not compared with the resolved result | A model can describe something that did not happen. The recorded result still stands |
| RE-08 | Open | Prompt size is not budgeted | A large ruleset may not fit a 4,096-token context |
| RE-09 | Open | Run records hold the vault fingerprint but not the Git commit, and the fingerprint covers Markdown files only | A result cannot be tied to a commit from its record alone |
| RE-10 | Open | No CI workflow, and the code is not formatted to `cargo fmt` defaults | The formatting step proposed in BUILD-STRUCTURE.md would fail today |
| RE-11 | Open | The minimum Rust version, 1.88, is declared but untested | Only 1.100.1 was used |
| RE-12 | Open | Mechanics are identified by matching trigger words, not by understanding. Regular endings are handled; synonyms, irregular forms, spelling mistakes and negation are not | A word that no trigger lists is not recognised. The action then cannot be resolved or waved through, but the GM can report it as a rule gap that is really a missing trigger. "I do not shoot" is still treated as shooting. Both errors stop play rather than skip a rule |
| RE-13 | Open | Scenario opponents and the `resolve` command name their mechanic directly, so nothing identifies or judges it | No AI is involved in either. An opponent still repeats one mechanic whether or not it suits the moment |
| RE-14 | Open | Foundation sections marked Mixed (294) or Provisional (35) stay in rule text. The index says a mixed section contains marked passages but gives no way to cut them out by code | A proposed or provisional passage inside such a section can reach the GM prompt. No Foundation text is executable, so none can run |
| RE-15 | Open | An action that calls for two mechanics is refused with a request to split it | Combined actions that the rules allow in one turn cannot be played as one |
| RE-16 | Open | The Foundation profile lists its folders and sentences by hand | If Foundation rewords a sentence, the folder becomes unresolved and is not used until the profile is updated. A new folder with its own convention counts as active until it is added. One index row, `CAN-021#6-open-decisions`, already has no matching heading and is reported |

## Earlier proposed roadmap (superseded by seven packages; retained for traceability)
DL-00 Internal and external donor assessment
DL-01 Application architecture and project workspace
DL-02 Location-independent vault indexing
DL-03 Rules integrity validation
DL-04 Deterministic mechanical engine
DL-05 Probability and statistical analysis
DL-06 Simulation engine
DL-07 AI provider integration
DL-08 Interactive RAW playtesting
DL-09 Automated multi-agent playtesting
DL-10 Regression testing and version comparison
DL-11 Reporting and evidence management
DL-12 Windows packaging and acceptance testing
DL-13 Optional LAN and Android access

## Development log
2026-12-26: Product identity, overall architecture, established stack and full feature catalogue discussed and direction approved. Owner requested complete repository documentation, no summaries. No implementation or donor assessment completed.

2026-12-26: Owner requested preservation of brainstorming. Added BRAINSTORMING.md with research leads, architecture evolution, rejected approaches and illustrative interface/test concepts; historical exploration is not implementation approval. Structured record, not verbatim transcript.

2026-12-26: Owner requested outstanding build structure documentation. BUILD-STRUCTURE.md committed with repository tree, frontend/backend boundaries, IPC, adapters, local data, manifests, testing, CI/CD, portable packaging and extension design. Provisional pending DL-00 donor assessment and detailed acceptance. No scaffolding or implementation authorized by this documentation task.

### 2026-12-29: Headless Rust engine built
This entry was expanded on 2026-12-30 at the owner's request and corrects one statement, marked below. The original short entry is in commit 851d42e.

- **Decision.** The owner chose to start the Rust version after a throwaway Python prototype, which is kept outside this repository and is retired. The Dev Lab documents exclude a Python runtime.
- **Sequence.** DL-00 says no application code before donor assessment and approval. The owner's choice to start the Rust version came first, so DL-00 is still outstanding and was not completed by this work.
- **Built.** A Cargo workspace in `src-tauri` with seven crates: `devlab-contracts`, `devlab-knowledge`, `devlab-mechanics`, `devlab-intelligence`, `devlab-testing`, `devlab-storage` and `devlab-cli`. The first six follow BUILD-STRUCTURE.md; `devlab-cli` is an addition so the engine can run without an interface.
- **Behaviour.** Read-only vault index; seeded dice; a small formula language; rule definitions read from note frontmatter; one-action resolution with coverage records; an integrity check; a strict rules-as-written GM loop; a local model adapter; run evidence and a Markdown report.
- **Rule format.** Definitions sit in note frontmatter. This is a proposal. BUILD-STRUCTURE.md proposes separate adapter files, which would leave Foundation documents untouched. The owner has not chosen.
- **Test material.** A synthetic vault, a scripted GM and reference data recorded from the Python prototype: 20 sessions and 400 single actions, replayed with the same dice.
- **Donor code.** None imported. Codex e0d2c47 was looked at.
- **Correction.** The original entry said the Codex TypeScript engine is tied to Blackbox rules. That is too broad. See the next entry.
- **AMF.** efc82b5 consulted.
- **Not done.** Desktop interface, plugin manager, simulator, Foundation mappings, native Windows run, real model run, owner acceptance.

### 2026-12-30: Pull request prepared, Foundation check and code review
- **Request.** The owner asked for the engine to be pushed to a development branch with a pull request against `main`, left open and unmerged, with complete documentation.
- **Branch.** `dev/rust-engine`, from `main` 824778f. The engine is commit 851d42e, applied unchanged from the prepared patch.
- **Sources consulted.** AMF efc82b5 (AGENTS.md, AMF.md, AMF-REGISTER.json, BCR-0001 to BCR-0004); every document in this repository's `docs/` except BRAINSTORMING, DONOR-CANDIDATES and PARKING-LOT; Foundation 28c08fc, chiefly `Rules and Mechanics/Resolution.md` and `Development/MECHANICAL-INDEX.md`; Codex e0d2c47, `packages/engines` and `packages/dice-tray`.
- **Foundation check added.** `crates/devlab-testing/tests/foundation_resolution.rs` has four tests with expected values transcribed from `Resolution.md`: the eleven published rows of the R06 table, the R06 formulas at every target from 1 to 99 with all 100 rolls each, the R03 difficulty ladder at base 60, and printed worked examples 1, 3 and 5 plus the lower clamp. All pass.
- **Limits of that check.** It covers three rules in a synthetic vault. It was written by the same AI toolchain that built the engine, so it is independent of the engine's output but not of its author. A person or a separate reviewer has not verified it.
- **Test result.** 39 of 39 tests pass: the 35 that came with the engine and the 4 new ones. Rust 1.100.1 on Linux x86-64. Clippy gives no warnings. `cargo check` for `x86_64-pc-windows-gnu` succeeds; nothing was linked or run on Windows.
- **Passing tests do not show** Foundation compatibility, rule completeness, model quality or readiness for release.
- **Foundation index run.** 699 notes; 197 broken links, 196 in `Archive/` and one in `Research/`; one unreadable frontmatter block in `Archive/`. An earlier message to the owner gave 195 broken links, all in Archive. That was wrong; the cause of the difference was not established.
- **Codex finding.** `packages/engines/src/checks.ts` has no imports and implements the D100 target, difficulty ladder, outcome bands, assistance and circumstance die. It is a real donor candidate. 19 of the 32 non-test engine files import nothing from `@blackbox/rules`, though some depend on it through other files. Its `extendedProgress` uses 4, 3, 2 and 1, while Foundation now gives 2, 2, 1 and 1 (CF-052), so donor code must be checked against Foundation before use. Codex has no root licence file; only `dice-tray` declares one (MIT).
- **Deficiencies found.** RE-01 to RE-11 above. RE-01, RE-02 and RE-06 were reproduced by running the engine. They are recorded, not fixed, so that the reviewed code is the code that was built.
- **Documents changed.** This file, `HEADLESS-ENGINE.md` and the `README.md` status line.

#### Correction record: donor assessment overstated
Kept in the AMF seven-question form. It has not been added to the AMF repository, which is outside this task.

1. **What happened?** The 2026-12-29 entry and a status message told the owner that Codex's engine was tied to Blackbox, giving that as the reason no donor code was used.
2. **Why?** Not established. Probable cause: the package as a whole declares a dependency on `@blackbox/rules`, and that was taken to cover every file.
3. **What assumption contributed?** That a package-level dependency describes each file in it.
4. **Was this a known failure?** No matching record in BCR-0001 to BCR-0004. BCR-0003, incomplete work reported as complete, is the closest.
5. **What principle applies?** A negative finding about a donor needs file-level evidence.
6. **What prevents a repeat?** Classify each candidate file with its imports, tests, licence and a comparison with Foundation, as FOUNDATION-AUTHORITY-AND-DONOR-DIRECTION.md already requires.
7. **How is it verified?** The DL-00 assessment lists every engine file with that evidence. Effectiveness is unverified until then.

#### Next steps as recorded on 2026-12-30
- Review the pull request.
- Choose where executable rules live: note frontmatter or separate adapter files.
- Decide whether RE-01, RE-02 and RE-06 are fixed before or after merge.
- Complete DL-00, starting with Codex `checks.ts`.

### 2026-12-31: Enforcement and source authority corrected, Codex D100 assessed
- **Request.** The owner asked for six things inside the open pull request: engine-side mechanical enforcement, source authority classification, an assessment of the Codex D100 code, wider checks against Foundation, a broken-link inventory with the corrected count, and complete documentation. The pull request stays open and unmerged for Atlas review.
- **Sources consulted.** AMF efc82b5; Foundation 28c08fc: `Resolution.md`, `Universal Progress Tracking.md`, `Development/CANON-RULE-LEVEL-INDEX.md`, and the README files of `Archive`, `Archive/Superseded Material`, `Development`, `Development/Proposed Material`, `Governance`, `Templates`, `Validation`, `Publication` and `Player Resources`; Codex e0d2c47 `packages/engines/src/checks.ts`. Foundation, Codex and AMF were read only. Nothing in them was changed.

#### Mechanical enforcement (RE-01)
- **Where.** `devlab-mechanics/src/enforcement.rs`, used by `devlab-testing/src/session.rs`.
- **Identification.** Before the GM is asked, the engine compares the player's words with every active mechanic's `triggers`, ID, title and aliases, and with every active inventory. A longer phrase wins over a shorter one inside it, so "suppressing fire" is not also "fire". The result and the reason each other mechanic was ruled out are written to the event log first.
- **Applicability.** A "resolve" ruling is accepted only for the mechanic the engine found. A mechanic cannot be stretched to an action that does not call for it.
- **Omitted mechanics.** "No rule needed" and "rule gap" are refused when a mechanic is mandatory. After an action resolves, a separate audit checks that each mandatory rule has a coverage record.
- **Justification.** "No rule needed" is accepted only under a written `exemption` note whose phrase makes up the whole action, apart from a few filler words. "I check the time" is exempt; "I check the time bomb" and "I check the time and shoot" are not. An exemption never outranks a mechanic.
- **Missing definitions.** A rule listed in an inventory with no active executable definition stops play as a rule gap before the GM is asked. `devlab check` reports it too.
- **Strict failure.** A refused ruling gets one retry. After a second refusal nothing happens, state is unchanged and the report verdict is INCOMPLETE. A mechanic or inventory that cannot be read stops every action, because it might apply to any of them.
- **Records.** The report has a "Mechanical enforcement" table: turn, the engine's finding, the number of mechanics ruled out, whether the ruling was accepted, and why. `devlab identify` shows the finding for any text.
- **Negative tests.** 13 in `enforcement.rs`. The GM there tries to wave a mechanic away, swap it, call it a gap, stretch another one, hide a second act behind an exemption, use an exemption written to cover a mechanic, and rely on instructions planted in the player's text.
- **Choices made here.** Naming two mechanics in one action is refused instead of guessed at (RE-15). An action that no rule and no exemption mentions cannot be waved through; the GM can only report a gap. The owner may want either loosened.

#### Source authority (RE-02)
- **Where.** `devlab-knowledge/src/authority.rs` and `adapters/foundation/authority.json`.
- **Basis.** A folder's class rests on a sentence quoted from the repository's own files. If the sentence is no longer there, the folder becomes unresolved and is not used. A folder name alone proves nothing: with no profile, a folder called `Archive` is reported as undeclared and not silently dropped.
- **Classes.** The four requested, plus two that Foundation's text needs: *reference*, for current documents that say they own no rules, and *unresolved*, for anything whose standing cannot be established. Provisional counts as active, because Foundation treats it as in force subject to calibration (RE-14).
- **Conflicts.** The more restrictive of the note's own status and the folder's class wins, so an archived note cannot promote itself.
- **Sections.** Sections that the rule-level index marks proposed or superseded are cut from the text used as rules and kept for history.
- **Effect.** Only active notes can be executed, applied as conditions, reached by name or path, listed in ordinary search or shown to the GM. `devlab search --history` finds the rest, each with its class and basis.
- **Tests.** 6 in `authority.rs`, including archived, superseded and proposed copies of an active mechanic that must not replace it.
- **Correction to the earlier count.** The 210 notes under `Archive/` are 168 archived and 42 superseded.

#### Codex D100 donor
Decision: keep the Rust engine and import nothing. 9,900 outcomes and 3,864 targets were identical in both. Codex's extended-task values are out of date against CF-052, it has no licence, and reuse would create a second place that decides results. Full comparison: [CODEX-D100-ASSESSMENT.md](CODEX-D100-ASSESSMENT.md).

#### Foundation verification
- The four existing checks in `foundation_resolution.rs` are unchanged.
- `foundation_procedures.rs` adds: helpers 0 to 2 and refusal of a third; all six competency levels; the penalty cap just before, at and past -30; the feasibility limit at -40 and -41; the clamp after the whole sum at both ends; natural 01 and 100 at every target; extended-task progress at every band edge, sizes 1 to 13, no overflow, and printed example 4; assured routine work; all 20 faces of the chance roll at six targets; all 20 faces of the circumstance die; and all 10,000 roll pairs for each of the six printed opposed-check rows.
- **Limits.** The definitions are this project's transcription, written by the same AI toolchain as the engine. The tests show that the transcription and engine reproduce Foundation's printed numbers. They do not cover retries, pushes, combined skills, sensory access, the GM's judgement of routine and impossible actions, the Advanced and Simulation penalty rules, parallel work, danger trackers, or any rule outside `Resolution.md`. Agreement at targets 1 to 99 is not Foundation compatibility.

#### Foundation broken references
- **Count: 197.** The inventory is [foundation-28c08fc-broken-links.csv](evidence/foundation-28c08fc-broken-links.csv): source file, source authority, line, link as written, unresolved target, classification, and files elsewhere with the same name.

| Classification | Links |
|---|---|
| Target exists at another path | 139 |
| No such file | 56 |
| Points outside the vault | 1 |
| No such note | 1 |

- 196 are in `Archive/` (195 in archived notes, 1 in a superseded note). The other is `[[Document]]` at line 140 of `Research/Cindrix Rules Reference and GM Screen - Working Design.md`, which is an example of link syntax, not a real reference.
- **How it counts.** Links to `.md` files and wikilinks, once per target in each file, outside code. Heading anchors, other file types and web addresses are not checked, so 197 is not a count of every possible fault.
- **The earlier figure of 195.** It appears in no active document in this repository except the 2026-12-30 log entry, which records it as an error. That entry is kept as written.
- To reproduce: `cargo run --locked -- links <foundation checkout at 28c08fc>`.
- No Foundation file was changed. Repair needs separate owner authorization.

#### Results
- 73 of 73 tests pass: the 39 from before and 34 new. Rust 1.100.1 on Linux x86-64.
- Changed tests: three existing tests in `rules.rs` were adjusted. Two test rules gained `triggers`, and the malformed-ruling test now uses an action that calls for a mechanic, because the engine would otherwise refuse the ruling for a different reason. Their expected values did not change.
- The four sample mechanics gained `triggers`, and the sample vault gained `Routine Actions.md`. The Python prototype comparison still passes unchanged.
- Clippy: no warnings. Type-check for `x86_64-pc-windows-gnu`: succeeds; nothing was linked or run on Windows. `cargo fmt --check` still fails (RE-10).
- On Foundation: 699 notes and 199 issues, which are 197 broken links, one unreadable frontmatter block and one index row with no matching heading.
- **Not done.** Real model run, Windows run, independent review, any executable Foundation document.

#### Correction record: enforcement and authority gaps
Kept in the AMF seven-question form. It has not been added to the AMF repository, which is outside this task.

1. **What happened?** The engine was delivered on 2026-12-29 with a GM that could skip any rule by saying none applied, and with archived rules treated as current.
2. **Why?** The GM's ruling was checked for form but not against anything the engine knew. Authority relied on a field the target repository does not use.
3. **What assumption contributed?** That a valid-looking answer is a verified one, and that Foundation marks status the way the sample vault does.
4. **Was this a known failure?** BCR-0001, respecting authority, is the closest match for the archived notes. No record covers unchecked AI rulings.
5. **What principle applies?** Code must be able to disagree with the model, and what cannot be verified must fail. Source standing must come from the source's own statements.
6. **What prevents a repeat?** The negative tests above, and a profile that stops trusting a folder when its sentence is gone.
7. **How is it verified?** 13 enforcement and 6 authority tests, and the Foundation run. Effectiveness outside this repository is unverified.

#### Next steps awaiting the owner
- Independent review of the pull request.
- Accept or change the Codex decision.
- Choose where executable rules live: note frontmatter or separate adapter files. An inventory for the rest of Foundation depends on this.
- Decide whether RE-06 and RE-10 should be fixed in this pull request.
- Authorize or decline repair of Foundation's archived links.
