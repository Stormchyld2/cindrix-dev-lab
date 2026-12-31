---
status: active
id: chance-roll
type: mechanic
mechanic:
  triggers: [chance]
  resolution: "[[Chance]]"
  target: actor.chance
  effects:
    - {outcome: [any success, any failure], do: []}
---
Source: Cindrix TTRPG Foundation, `Rules and Mechanics/Resolution.md` at commit 28c08fc, "GM chance roll". `chance` on the sheet is the target the GM fixed before rolling.
