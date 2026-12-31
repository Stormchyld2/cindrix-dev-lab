---
status: active
id: chance
type: resolution
resolution:
  roll: 1d20
  outcomes:
    - {name: occurs, when: roll <= goal, success: true}
    - {name: does not occur, when: roll > goal, success: false}
---
Source: Cindrix TTRPG Foundation, `Rules and Mechanics/Resolution.md` at commit 28c08fc, "GM chance roll".
