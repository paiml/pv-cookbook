# 04 Look check

The real test is the picture. This recipe measures finished frames and compares them with one you approved.

| Rule | Measures |
|---|---|
| `widescreen` | Width over height |
| `no-cool-light` | Share of pixels where blue is clearly above red |
| `has-silhouette` | Share of pixels near black |
| `has-grain` | Median difference between a pixel and its neighbours |
| `matches-reference` | How far the spread of colours is from the reference: 0 is the same, 1 is nothing in common |

## Set your own numbers

The limits here fit small painted test frames, not film. Before you use this:

1. Collect ten frames you love and ten you threw away.
2. Run `cargo run --bin facts -- 04-look-check your.json` and read the numbers.
3. Set limits that keep the first ten and refuse most of the second.

If no limit separates them, that measure does not capture your look. Drop it.

## Limits

These are measurements, not taste. A frame can pass and be dull. `matches-reference` sees colour, not composition. Frames must be colour PNG files. To take one from a video: `ffmpeg -ss 3 -i shot.mp4 -frames:v 1 -pix_fmt rgb24 shot.png`.

`make frames` repaints the test frames. The code is in `examples/paint_frames.rs`.
