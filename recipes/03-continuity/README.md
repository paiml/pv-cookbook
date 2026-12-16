# 03 Continuity

A storyboard is a list of shots. This recipe is the script supervisor.

| Rule | It says no when |
|---|---|
| `one-style` | A shot uses a different version of the style |
| `same-person` | A prompt forgets the scar, the hair or the ring |
| `changes-explained` | Clothes change and `changed_because` is empty |
| `starts-from-approved-still` | A video shot starts from a still you did not approve |
| `no-missing-shot` | The order has a gap or a repeat |

Give each person three anchors a camera can see. "Brave" is not an anchor. "Scar through her left eyebrow" is.

It reads the prompts, not the pictures. A prompt can say "scar" and the model can still forget it.
