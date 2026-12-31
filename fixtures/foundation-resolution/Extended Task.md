---
status: active
id: extended-task
type: mechanic
mechanic:
  triggers: [extended task, work interval]
  resolution: "[[D100 Resolution]]"
  requires:
    - {when: actor.size == 4 or actor.size == 6 or actor.size == 8 or actor.size == 12, reason: "a tracker has size 4, 6, 8 or 12"}
    - {when: actor.progress < actor.size, reason: the task is already complete}
  target: actor.base
  effects:
    - {outcome: [critical success, exceptional success], do: ["actor.progress = min(actor.size, actor.progress + 2)"]}
    - {outcome: [strong success, standard success], do: ["actor.progress = min(actor.size, actor.progress + 1)"]}
    - {outcome: any failure, do: []}
---
Source: Cindrix TTRPG Foundation, `Rules and Mechanics/Resolution.md` at commit 28c08fc, "Extended task resolution" and "Extended tasks (consolidated)" (CF-052).
