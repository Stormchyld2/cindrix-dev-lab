---
status: active
id: circumstance
type: resolution
resolution:
  roll: 1d20
  outcomes:
    - {name: major complication, when: roll <= 3, success: false}
    - {name: minor complication, when: roll <= 7, success: false}
    - {name: neutral, when: roll <= 17, success: true}
    - {name: opportunity, when: roll <= 20, success: true}
---
Source: Cindrix TTRPG Foundation, `Rules and Mechanics/Resolution.md` at commit 28c08fc, R04. The success flag is required by the format and has no rule meaning here.
