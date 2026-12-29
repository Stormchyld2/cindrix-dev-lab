# Development register

Owner agreement 2026-12-26: overall product scope and feature catalogue direction approved; not authorization to implement every feature immediately. All 135 individual capabilities remain proposed pending review and donor assessment. Owner explicitly requires established Cindrix stack.

| Package | Scope | Status |
|---|---|---|
| DL-00 | Donor assessment and architecture | Next |
| DL-01 | Workspace, vault indexing and knowledge engine | Planned |
| DL-02 | Rules integrity and mechanical engine | Planned |
| DL-03 | Probability, simulation and regression | Planned |
| DL-04 | AI integration and interactive solo playtesting | Planned |
| DL-05 | Automated playtesting and consolidated reporting | Planned |
| DL-06 | Native Windows validation and acceptance | Planned |

| Release | Scope |
|---|---|
| v0.1 | Workspace, knowledge indexing and rules integrity |
| v0.2 | Mechanical testing and probability analysis |
| v0.3 | Scenario simulation and regression testing |
| v0.4 | AI Gamemaster and interactive solo play |
| v0.5 | Automated AI playtesting |
| v1.0 | Integrated reporting, native validation and acceptance |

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

2026-12-29: Owner chose to start the Rust version after a throwaway Python prototype. Added a headless Cargo workspace in src-tauri covering first slices of DL-01, DL-02 and DL-04; see HEADLESS-ENGINE.md for evidence and limits. Codex e0d2c47 was checked for reuse: it has no Rust rules engine, and its TypeScript engine is tied to Blackbox rules, so no donor code was imported. AMF efc82b5 consulted. DL-00, native Windows runs and owner acceptance remain outstanding.
