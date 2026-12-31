---
status: active
id: d100-resolution
type: resolution
aliases: [D100, core roll]
resolution:
  roll: 1d100
  clamp: [1, 99]
  outcomes:            # the first match wins
    - {name: critical success, when: roll == 1, success: true}
    - {name: critical failure, when: roll == 100, success: false}
    - {name: exceptional success, when: roll <= floor(goal / 5), success: true}
    - {name: strong success, when: roll <= floor(goal / 2), success: true}
    - {name: standard success, when: roll <= goal, success: true}
    - {name: failure, when: roll > goal, success: false}
---
Source: Cindrix TTRPG Foundation, `Rules and Mechanics/Resolution.md` at commit 28c08fc, R06 and "D100 outcome bands".
