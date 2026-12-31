# Headless engine

Status: first working slice, 2026-12-29; enforcement and source authority corrected 2026-12-31, and again the same day after the Atlas review. It covers parts of DL-01, DL-02 and DL-04, not any complete package. There is no desktop interface yet. DL-00, a Windows desktop build and owner acceptance are outstanding.

## Try it
Needs the Rust toolchain. From `src-tauri`:

```
cargo test
cargo run -- check ../fixtures/synthetic-vault
cargo run -- play ../fixtures/synthetic-vault last-light --gm scripted --script ../fixtures/scenarios/last_light.json --seed 5
```

The scripted GM uses hand-written decisions, so this needs no AI. The dice, rules and state are real. Each run writes `lab_report.md` and `events.jsonl` to `runs/`.

To use a local model, start a llama.cpp server, Ollama or LM Studio, then:

```
cargo run -- play ../fixtures/synthetic-vault last-light --interactive --url http://127.0.0.1:8080/v1 --model lorekeeper
```

Usual addresses are port 8080 for llama.cpp, 11434 for Ollama and 1234 for LM Studio. Other computers are refused unless you add `--allow-remote`, because vault text is sent to the server. There is no cloud provider.

`roll` and `resolve` run a single formula or mechanic. These also need no AI:

| Command | Result |
|---|---|
| `identify <vault> "<action>"` | Which mechanics the engine says an action calls for, and why others are ruled out |
| `search <vault> "<words>"` | Notes in force only. `--history` adds everything else, each marked with its class and reason |
| `links <vault>` | Every broken link as CSV |
| `authority <vault>` | Every note and section as CSV: its class, whether it is used, and why |

`--authority FILE` replaces the built-in authority profile in any command. Add `--help` to any command for its options.

## Crates
| Crate | Role |
|---|---|
| `devlab-contracts` | Shared types: notes, results, findings, events |
| `devlab-knowledge` | Read-only vault index, links, search, source authority |
| `devlab-mechanics` | Dice, formulas, rule definitions, resolution, enforcement. No game rules and no AI |
| `devlab-intelligence` | AI providers. No access to files, dice or state |
| `devlab-testing` | Integrity check, playtest session, report |
| `devlab-storage` | Run folders; refuses to write inside a vault |
| `devlab-cli` | The `devlab` command |

## Executable rules
The engine runs only rules that carry a definition in their frontmatter, and never derives one from prose. `fixtures/synthetic-vault` has an example of each `type`:

| `type` | Settings | Purpose |
|---|---|---|
| `resolution` | `roll`, `clamp`, `outcomes` | A dice system; the first matching outcome wins |
| `mechanic` | `triggers`, `resolution`, `needs_target`, `params`, `expects`, `requires`, `cost`, `target`, `effects` | An action |
| `condition` | `applies_to`, `when`, `modifier` | Applied by the engine, once each |
| `exemption` | `covers` | Acts that the rules say need no mechanic |
| `inventory` | A list of `rule`, `triggers`, `source` | Rules that must exist, whether or not they are defined yet |
| `entity` | `stats` | Starting sheet |
| `scenario` | `player`, `opponents`, `opponent_mechanic`, `opponent_params`, `opponent_when`, `end_when`, `max_turns`, `script` | A playtest |

- An `effects` entry names an `outcome` from the dice system, or `any success`, `any failure` or `always`.
- `expects` lists rules this one relies on. If one is missing, the action stops before any roll.
- Unknown settings are errors, so a typo cannot switch off part of a rule.
- A note needs `status: active` or `provisional`, or a profile that covers it. Anything else, including no status at all, keeps it out of play.
- `triggers` are words in a player's action that make the mechanic mandatory. The ID, title and aliases always count. Regular endings and common irregular verbs match, so `grab` covers "grabbing" and `shoot` covers "shot". Synonyms do not match unless you list them.

## How a ruling is enforced
1. The engine finds the mandatory mechanic from the player's words, before the GM is asked.
2. It stops there if the rule has no definition, if a definition is faulty, if the action needs two mechanics, or if the wording is negated, conditional, a question, about someone else, or close to a different rule's word.
3. Otherwise the GM rules. The engine refuses a ruling that skips, swaps or stretches a mechanic. "No rule needed" must match an `exemption` that covers the whole action.
4. A refused ruling gets one retry. After that nothing happens and the report says INCOMPLETE.
5. If nothing matched, the action is unresolved. The GM may suggest a gap, which the report lists as unconfirmed.

The report puts each action in one class and counts only a confirmed, evaluated mechanic as verified. It always says that coverage is incomplete or not proven, because no list of rules can prove that it is whole.

## Source authority
Only material shown to be in force supplies rules. Nothing is active by default, and a folder's name proves nothing.

- **Without a profile,** each note must carry its own `status`.
- **With a profile,** a declared folder or the section index must cover the note, and the note cannot override that. Each declaration is a sentence quoted from the repository. If the sentence changes, the authority goes with it.
- **By section,** when a repository has a section index. Approved and provisional sections are used, and provisional ones are labelled. Mixed, proposed, superseded, unlisted and non-normative sections are withheld.
- **Conflicts** take the more restrictive reading and are reported.

`adapters/foundation/authority.json` is the profile for Foundation. It is chosen automatically when a vault contains one of its sentences.

This format is a proposal. The alternative in BUILD-STRUCTURE.md, separate adapter files that map rule IDs to operations, would leave Foundation documents untouched. The choice needs an owner decision before Foundation rules are mapped.

## Findings
| Origin | Meaning |
|---|---|
| Rule deficiency | The definitions in force contradict each other, are silent about an outcome, or refer to a rule that is not there. Check the prose before changing a rule |
| No executable definition | The rule is written, but the engine cannot run it. Not a defect in the rules |
| Unresolved applicability | The engine cannot tell which rules apply. A gap suggested by the GM is unconfirmed |
| AI error | The AI gave an unusable ruling, or no narration. Says nothing about the rules |
| AI ruling refused | The ruling disagreed with the engine |
| Engine limit | The rules may be fine, but this engine cannot play the action |
| Rule mapping or scenario setup | The executable definition or scenario is faulty |

## Evidence so far
- The sample vault's D100 target, difficulty ladder and outcome bands match Foundation `Rules and Mechanics/Resolution.md` (28c08fc) at every target from 1 to 99. That is three rules copied by hand into a test vault, not Foundation compatibility.
- `fixtures/foundation-resolution` transcribes six `Resolution.md` procedures as test data, including opposed checks over all 10,000 roll pairs. Four more are listed without a definition.
- 20 full sessions and 400 random single actions match the retired Python prototype when its recorded dice are replayed.
- The local provider was tested against a stand-in server, not a real model.
- The tests and the scripted demo run on Linux and on a hosted Windows runner in CI, and on Linux with the minimum Rust version, 1.88. No one has used it on a real Windows machine.

## Limits
The [development register](DEVELOPMENT-REGISTER.md) has the full list, RE-01 to RE-18.

- Mechanics are found by matching words, not by understanding. The engine stops when it sees negation, doubt or a likely misspelling, and leaves an unlisted synonym unresolved.
- A mixed section of Foundation is withheld whole, including its approved text.
- The GM still picks the target and parameters, including difficulty.
- Nothing checks whether narration contradicts the result. The recorded result always stands.
- The coverage record lists rules the engine knows about. An inventory adds rules that must exist, but only those someone listed.
- Prompt size is not budgeted, so a large ruleset may not fit a 4,096-token context.
- Opponents repeat one mechanic. There is no initiative, AI player, Monte Carlo mode or saved session.
