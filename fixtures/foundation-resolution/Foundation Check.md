---
status: active
id: foundation-check
type: mechanic
tags: [check]
mechanic:
  triggers: [climb, repair, force]
  resolution: "[[D100 Resolution]]"
  params:
    difficulty:
      default: standard
      choices: {very easy: 30, easy: 20, favorable: 10, standard: 0, challenging: -10, difficult: -20, severe: -30, extreme: -40}
    helpers:
      default: "0"
      choices: {"0": 0, "1": 5, "2": 10}
    competency:
      default: untrained
      choices: {untrained: 0, I: 0, II: 5, III: 10, IV: 15, V: 20}
  requires:
    - {when: actor.injury + actor.stress + actor.condition >= -40, reason: "raw penalties are worse than -40, so the action is not feasible"}
  target: actor.base + difficulty + helpers + competency + max(-30, actor.injury + actor.stress + actor.condition)
  effects:
    - {outcome: [any success, any failure], do: []}
---
Source: Cindrix TTRPG Foundation, `Rules and Mechanics/Resolution.md` at commit 28c08fc, R01, R02, R03, "Stacked penalties" (the Quick Start, Casual and Standard cap) and
"Competency bonus". `injury`, `stress` and `condition` on the sheet are the highest applicable penalty of each kind.
