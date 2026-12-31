---
id: assured-routine-work
type: mechanic
mechanic:
  triggers: [routine work]
  requires:
    - {when: actor.progress < actor.size, reason: the task is already complete}
  effects:
    - {do: ["actor.progress = min(actor.size, actor.progress + 1)"]}
source:
  - {path: "Rules and Mechanics/Resolution.md", section: "5. Extended task resolution", quote: "assured routine work +1 per completed work interval without a roll"}
  - {path: "Rules and Mechanics/Universal Progress Tracking.md", section: "3. Advancing progress", quote: "the completed interval adds +1 with no roll"}
---
