# 05 Beat edit

Cuts land on the 2 and the 4. Light leaks land on the 1 of every four-bar cycle.

## The trap

At 120 bpm and 24 fps a beat is 12 frames. At **84 bpm** it is 17.14 frames. No editor can cut on frame 17.14.

So the simple rule, "the start frame is a multiple of `fps * 60 / bpm`", refuses good work. At 84 bpm it accepts 1 correct cut in 7.

This recipe rounds each beat to the nearest whole frame: 0, 17, 34, 51, 69, 86, 103, 120. A cut must sit on one of those exactly. Each beat is worked out from the downbeat, not from the last beat, so the error never grows past half a frame.

| Rule | It says no when |
|---|---|
| `cut-on-beat` | A cut is even one frame off |
| `cut-on-the-snare` | A cut lands on beat 1 or 3 |
| `leak-on-the-one` | A light leak is off the first beat of the cycle |
| `no-overlap` | Two clips on one track overlap |
| `asset-exists` | A clip uses an asset that is not listed |
| `clip-has-length` | A clip ends before it starts, or starts before 0 |

## Your edit

- `downbeat_frame` is the frame of the first beat 1. Songs rarely start at 0.
- `fps` may be `24` or `"24000/1001"` for 23.976.
- Tracks that start with `V` are picture. A picture clip that starts at frame 0 is the opening, not a cut.
- One steady tempo only. A song that speeds up needs a beat map, which this recipe does not read.
