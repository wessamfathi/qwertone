# Qwertone: tech stack

**Date:** 2026-12-03. Design is in [DESIGN.md](DESIGN.md). Earlier drafts are in [rejected/](rejected/).

## Decision

Rust, four small crates, everything else written in-house. No C or C++ dependencies, no GPU code, no UI toolkit.

| Need | Crate | Why |
|---|---|---|
| Window and keyboard | `winit` | Reports physical key position, press, release, and a repeat flag. |
| Pixels to the window | `softbuffer` | Hands over a plain pixel buffer. Nothing else. |
| Audio output | `cpal` | A callback that asks for samples. Nothing else. |
| Text | `fontdue` | Turns a letter into a small greyscale image. |

## Written in-house

| Part | What it does |
|---|---|
| Drawing | Filled rectangles, rounded bars, see-through blending, pasting letters. The whole screen is these four operations. |
| Hands | Each hand is a palm shape plus five rounded bars, drawn with the same operations. |
| Piano sound | Plays a recorded note at the right speed for the wanted pitch, and fades it out on release. |
| Mixer | Adds up the sounding notes inside the audio callback. |
| WAV reader | Reads 16-bit recordings only. |
| Piece format | Plain text, read line by line. |
| Game logic | Finger positions, hit and miss, modes. Runs with no window and no sound, so it can be tested alone. |

## Two threads

- **Main thread:** receives key events, updates the game, draws the frame. A key event is handled as soon as it arrives, not once per frame.
- **Audio thread:** runs the mixer. It never reads files, allocates memory, or waits on a lock.

The main thread sends "note on" and "note off" to the audio thread through a small fixed-size queue.

## Clock

The count of audio samples played is the only clock. Falling bars and timing judgement both read it. The frame rate never decides when a note is due.

## Piece format

One header, then one note per line: beat, length in beats, pitch, hand, finger.

```
title Ode to Joy
tempo 100
time 4/4

0 1 E4 R 3
1 1 E4 R 3
2 1 F4 R 4
3 1 G4 R 5
```

## Assets

All built into the single program file, so there is nothing to install or download.

- **Piano:** one recording every third key, one loudness level, taken from the CC0 FreePats Upright Piano KW. Expected size is under 10 MB; measure it.
- **Font:** one open-licence font file.
- **Pieces:** the text files above.

## Saved data

None in v1.

## Platforms

Build and play on macOS first. All four crates also support Windows and Linux; packaging for those comes after v1 proves the idea.

## Risks to check first

| Risk | Check | Fallback |
|---|---|---|
| Drawing every pixel on the CPU is too slow on a high-resolution screen | Time one full frame at native resolution | Draw at half resolution, or swap `softbuffer` for the `pixels` crate; drawing code stays the same |
| Key press to sound feels late | Measure the time from key event to the audio buffer that carries the note | Request a smaller audio buffer from `cpal` |
| Thumb keys are awkward | Play for ten minutes | Try other keys; they are constants |

## Still open

- Application licence.
- Which font.
