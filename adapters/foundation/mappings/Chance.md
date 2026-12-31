---
id: chance
type: resolution
resolution:
  roll: 1d20
  outcomes:
    - {name: occurs, when: roll <= goal, success: true}
    - {name: does not occur, when: roll > goal, success: false}
source:
  - {path: "Rules and Mechanics/Resolution.md", section: "GM chance roll", quote: "The event occurs on a result **less than or equal to the target**."}
  - {path: "Rules and Mechanics/Resolution.md", section: "GM chance roll", quote: "A natural 1 or 20 has no automatic critical effect."}
---
