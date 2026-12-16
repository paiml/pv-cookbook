# pv-cookbook

Small recipes that use [`pv`](https://crates.io/crates/aprender-contracts-cli) to check creative work: styles, prompts, storyboards, frames, edits.

An agent can write a thousand lines of valid JSON that ruin your film. JSON validation sees the shape of the data. It does not see that the cut missed the beat, that the new prompt dropped your lighting, or that shot 2 uses a different face. These recipes do.

```
your file  ──>  facts  ──>  pv shape-validate  ──>  yes, or no and why
               measures     judges by shapes.yaml
               never judges you own the rules
```

No AI model runs here. Same input, same answer.

## The recipes

| Recipe | The question it answers |
|---|---|
| [01-style-lock](recipes/01-style-lock) | Is this still my style, word for word? Does it contradict itself? |
| [02-model-ports](recipes/02-model-ports) | Did my style survive the move to another image model? Will that model accept the request? |
| [03-continuity](recipes/03-continuity) | Same person, same look, same style, in every shot? |
| [04-look-check](recipes/04-look-check) | Does the finished picture measure like the reference? |
| [05-beat-edit](recipes/05-beat-edit) | Do the cuts land on the beat, to the frame? |

## Start

You need [Rust](https://rustup.rs).

```
make setup                                        # installs pv 0.78.0, about 3 minutes
make check RECIPE=05-beat-edit                    # the good example: conforms
make check RECIPE=05-beat-edit IN=my-edit.json    # yours
make gate                                         # every check CI runs
```

`make check` fails unless pv says the file conforms. pv itself exits 0 for yes, 1 for no, 2 for "cannot read this" and 3 for "there was nothing to judge".

Put private prompts and frames in `private/`. Git ignores it.

## Use it with an agent

> Run `make check RECIPE=… IN=…` after every change. Do not say done until it conforms. Never edit `shapes.yaml` to make a check pass. For a new rule, add a file to `bad/` that breaks it, then run `make gate`.

## Why you can trust a "no"

Each recipe has one `good.json`. Each file in `bad/` is a small patch that breaks one thing. Its file name says which rule must catch it. The tests check three things:

1. The good file passes.
2. Each bad file is refused by exactly the rules it names, and no others.
3. Each constraint in `shapes.yaml` is switched off in turn, and some test must notice. A rule with no proof fails the build.

## What this cannot do

It cannot tell you if the picture is good. That is your job. It can tell you that nobody changed your words, that every prompt still carries your look, and that a frame drifted from the one you approved. That leaves your eyes for the part only you can judge.

MIT licensed.
