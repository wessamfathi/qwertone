# Qwertone: design

**Date:** 2026-12-03. Earlier drafts are in [rejected/](rejected/).

## What it is

A desktop app where you play piano pieces with ten keys of a computer keyboard. Notes fall toward an on-screen piano, two drawn hands move along it, and you press the finger that lights up.

The goal of v1 is to play it and find out whether it teaches anything or is just a game.

## Core mechanic: one key per finger

Each finger has one key. The piece's fingering says which finger plays each note.

| Finger | 5 pinky | 4 ring | 3 middle | 2 index | 1 thumb |
|---|---|---|---|---|---|
| Left hand | Q | W | E | R | V |
| Right hand | P | O | I | U | N |

These keys are a starting guess, to be tested on a real keyboard. Keys are matched by physical position, not by the letter printed on them.

Rules:

- Every finger always sits on one piano key: the key of its next note, or of its last note when it has none left.
- Pressing a finger's key plays the piano key that finger is sitting on.
- Releasing the key stops the note that press started, even if the finger has since moved.
- A wrong finger plays its own note, so mistakes are audible.
- Holding a key down does not repeat the note.

There is no range to manage. The hands move on their own, and you follow the fingers.

## Screen

Three things, nothing else:

1. **Note lane.** Bars fall toward a hit line. Bar length is duration. Measure numbers run up the left edge.
2. **Piano.** Sits under the hit line. Only the keys the piece uses carry a note name.
3. **Hands.** Two schematic, see-through hands drawn over the piano. Each finger rests on its key and glides to its next one. The finger due next shows a numbered badge.

## Colour

Colour means finger, everywhere. Pitch is shown by position and note name only.

| Finger | Colour | Hex |
|---|---|---|
| 1 thumb | green | `#009E73` |
| 2 index | orange | `#E69F00` |
| 3 middle | blue | `#0072B2` |
| 4 ring | pink | `#CC79A7` |
| 5 pinky | vermilion | `#D55E00` |

- A bar has the colour of its finger, and the drawn finger has the same colour.
- Every bar also prints its finger number, so colour never carries meaning alone.
- Right-hand bars are solid. Left-hand bars have a dark outline.
- A hit makes the bar glow. A miss turns it grey with a cross. No red or green verdict colours.
- Background is off-white `#FAFAF7`, the hit line is charcoal `#333333`, and piano keys are ivory and near-black.

The palette is the Okabe-Ito set, chosen to stay distinguishable for colour-blind players.

## Modes

- **Wait.** The piece stops at each note until the right finger is pressed. No timing judgement.
- **Play.** The piece runs at tempo. A press within 100 ms of the hit line counts. The window is a starting value.

## Controls

| Key | Action |
|---|---|
| Space | Start or pause |
| Tab | Switch mode |
| Up / Down | Tempo |
| Left / Right | Previous or next piece |
| Backspace | Restart |

The mouse does nothing.

## Pieces

A few public-domain beginner pieces ship inside the app, each fingered by hand. There is no import in v1.

## Not in v1

MusicXML import, automatic fingering, sheet notation, scores and progress, settings screens, key remapping screens, sustain pedal, MIDI, accounts, anything online.

## Questions v1 must answer

1. Is following fingers fun for more than ten minutes?
2. Are the thumb keys comfortable?
3. After a week, does a player know the fingering on a real piano?
