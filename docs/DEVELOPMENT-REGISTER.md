# Development register

Owner agreement 2026-12-26: overall product scope and feature catalogue direction approved; not authorization to implement every feature immediately. All 135 individual capabilities remain proposed pending review and donor assessment. Owner explicitly requires established Cindrix stack.

| Package | Scope | Status |
|---|---|---|
| DL-00 | Donor assessment and architecture | Outstanding. Only a narrow look at Codex engines has been done |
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

## Implementation status, 2026-12-30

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
| Mechanical engine | Partial | Seeded dice, formula language, outcome ladders, prerequisites, costs, conditions, effects, all-or-nothing state changes | Opposed checks, initiative, modifier caps, durations, tables, progress tracking, advancement; every Foundation mapping |
| Mechanical enforcement | Partial | Per-action coverage records, dependency checks that stop play, conditions applied by code | Source-derived inventory of expected rules, triggered follow-ups, check on the GM's "no rule needed" |
| Knowledge engine | Partial | Markdown index, frontmatter, links, keyword search, fingerprint | JSON and YAML files, backlinks, refresh, profiles, reliable authority classification |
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
| DL-F11 | Partial | Keyword search used by the GM loop; no command or interface |
| DL-F12 | Partial | Wikilinks and Markdown links; no backlinks |
| DL-F14 | Partial | Uses a frontmatter `id`; falls back to the filename, which is not stable |
| DL-F16 | Partial | Reads `status` only (RE-02) |
| DL-F18 | Partial | Keyword match plus one link step; no budget (RE-08) |
| DL-F19 | Partial | Cites note IDs that were actually supplied; no passage or line |
| DL-F20 | Partial | Broken and ambiguous links, missing dependencies; not tables or entities in prose |
| DL-F22 | Partial | Two active notes with one name only; not conflicting text |
| DL-F23 | Partial | Missing dependencies and undefined outcomes in executable rules only |
| DL-F32 | Partial | Any number of any-sided dice, keep highest or lowest; no custom faces or exploding dice |
| DL-F33 | Implemented | Arithmetic, comparison, logic, floor, ceil, min, max, dice; size and depth limits |
| DL-F34 | Partial | Each condition once; no caps or categories (RE-05) |
| DL-F41 | Implemented | ChaCha8 with a pinned known-answer test |
| DL-F43 | Partial | Dice, target, modifiers, coverage and changes; not every formula step |
| DL-F54 | Partial | Scenario notes written by hand; no builder |
| DL-F67 | Partial | Works with scripted decisions and a stand-in server; no real model tried |
| DL-F68 | Partial | Stops on missing rules, but see RE-01 |
| DL-F74 | Partial | Text in a terminal, no grid |
| DL-F75 | Partial | Within one session only |
| DL-F76 | Partial | Transcript in the report; no journal |
| DL-F79 | Partial | Result line and coverage reasons; no plain-language explanation |
| DL-F83 | Partial | From the engine and from the GM; the GM can miss one (RE-01) |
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

The three reproduced rules were copied by hand into a test vault. The engine did not load them from Foundation. No claim of Foundation compatibility is made.

### Open deficiencies
Found by reading and probing the code on 2026-12-30. None is fixed on this branch.

| ID | Deficiency | Effect |
|---|---|---|
| RE-01 | A GM ruling of "no rule needed" is accepted without any check | A model can skip a rule, and the report still says no gaps came up. This conflicts with the rule that the LLM is never the sole authority on which mechanics apply |
| RE-02 | Authority is read only from a `status` field. No Foundation note has one | All 210 indexed notes under Foundation `Archive/` count as active and can reach the GM prompt |
| RE-03 | The GM model picks the primary mechanic and its parameters, including difficulty | The engine checks that a choice is legal, not that it is right |
| RE-04 | Coverage lists only rules the engine already knows | It cannot show that an expected rule is absent, unless another rule names it in `expects` |
| RE-05 | Modifiers are one plain sum | The Foundation cap of -30 on injury, stress and conditions, and its feasibility test, cannot be expressed |
| RE-06 | A scenario `end_when` written as a single item instead of a list is ignored without an error | A scenario can run past its intended end. `opponent_params` values that are not text, numbers or true/false are also dropped |
| RE-07 | Narration is not compared with the resolved result | A model can describe something that did not happen. The recorded result still stands |
| RE-08 | Prompt size is not budgeted | A large ruleset may not fit a 4,096-token context |
| RE-09 | Run records hold the vault fingerprint but not the Git commit, and the fingerprint covers Markdown files only | A result cannot be tied to a commit from its record alone |
| RE-10 | No CI workflow, and the code is not formatted to `cargo fmt` defaults | The formatting step proposed in BUILD-STRUCTURE.md would fail today |
| RE-11 | The minimum Rust version, 1.88, is declared but untested | Only 1.100.1 was used |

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

#### Next steps awaiting the owner
- Review the pull request.
- Choose where executable rules live: note frontmatter or separate adapter files.
- Decide whether RE-01, RE-02 and RE-06 are fixed before or after merge.
- Complete DL-00, starting with Codex `checks.ts`.
