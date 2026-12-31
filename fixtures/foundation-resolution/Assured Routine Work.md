---
status: active
id: assured-routine-work
type: mechanic
mechanic:
  triggers: [routine work]
  requires:
    - {when: actor.progress < actor.size, reason: the task is already complete}
  effects:
    - {do: ["actor.progress = min(actor.size, actor.progress + 1)"]}
---
Source: Cindrix TTRPG Foundation, `Rules and Mechanics/Resolution.md` at commit 28c08fc, "Extended task resolution": +1 per completed interval without a roll.
