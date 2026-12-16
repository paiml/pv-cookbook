# 01 Style lock

Your style has two parts. They need different care.

**The prose** is yours. It is not graded. It is hashed. If one comma changes, the check says so, and you decide whether to approve the new version.

**The numbers** can be checked against each other.

| Rule | It says no when |
|---|---|
| `prose-locked` | The text is not the text you approved |
| `light-warm` | The colour temperature leaves golden hour, or the range is backwards |
| `light-from-behind` | The key light moves to the front |
| `slow-motion` | You play back as many frames as you shot |
| `one-camera-move` | The style says handheld and a scene says static |
| `anchors-in-prose` | An anchor is not in the prose, or there are fewer than three |
| `no-self-conflict` | A banned word is also an anchor |

An **anchor** is one thing every prompt must say. `any_of` lists the wordings that count. Recipe 02 uses them.

`one-camera-move` is the quiet one. A long style card says "handheld" on page one and a scene says "static shot" at the end. The model picks one. You do not know which.

## Make it yours

1. Save your prose as a file. Run `sha256sum` (on a Mac, `shasum -a 256`) and put the result in `approved_sha256`.
2. Fill in the numbers and five to eight anchors.
3. Edit `shapes.yaml` if your style is not warm and backlit.
