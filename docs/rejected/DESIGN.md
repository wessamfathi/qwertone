# Qwertone: Product Design and Initial Plan

**Date:** 2026-12-03  
**Status:** Product baseline agreed; implementation proposals require validation.  
**Companion document:** [Technology Decision and Comparison](TECH_STACK.md)

## 1. Product definition

Qwertone is an open-source, offline desktop application for beginners to practice piano music using a physical computer keyboard. The piano is the main playable view. It shows the notes to play, their computer-key labels, timing, duration, virtual hand positions, and available fingering information. Conventional sheet notation is optional.

The defining interaction is **automatic movement of two virtual piano hands while the user's physical hands remain over fixed computer-keyboard regions**. A computer key represents a relative position within its virtual hand's current range. Moving that range changes the actual piano note produced by the key, including its note name when appropriate.

The product should help users understand and practice pitches, intervals, rhythm, and musical phrases. Its hand illustrations provide guidance. Keyboard input cannot establish which physical finger the user used, and a range-shifting animation is not evidence of correct anatomical piano technique.

### Agreed requirements

- Native applications for macOS, Windows, and Linux, delivered through self-contained installation packages with no separate language runtime or online setup required.
- Fully offline core operation, including score import, piano sound, practice, notation, and saved progress.
- Small distribution and runtime footprint, quick startup, responsive input, and low audio latency.
- Physical computer keys are the sole musical input. Pointer interaction may operate controls or select measures, but never plays notes.
- A piano-centered interface, with no separate computer-keyboard instrument mode or required keyboard-reference panel.
- Two independently moving virtual hand ranges, with visible and understandable changes of mapping.
- Support for keyboard layouts through physical key positions, appropriate displayed labels, calibration, and remapping.
- MusicXML import, including compressed MXL files, with a declared fidelity and feature-support boundary.
- Note feedback, timeline, finger and hand guidance, optional notation, adjustable practice, and local progress.
- A broadly accessible experience for children and adults. A dedicated children's presentation is future work.

### Non-goals

The initial product has no course curriculum, user accounts, cloud service, online requirement, browser edition, Electron shell, MIDI support, microphone assessment, or mouse-triggered notes. It does not claim that every possible score is playable on every computer keyboard, or that its fingering suggestions have been verified as piano technique. These boundaries must remain explicit in implementation work.

## 2. First-use and practice flow

1. **Open the application.** Reach a usable local screen without registration or downloading sound assets.
2. **Check the keyboard.** Confirm physical key positions and visible legends, demonstrate the two hand regions, and test the combinations used by the initial mapping. Offer remapping when the layout or hardware needs it.
3. **Import MusicXML.** Show the piece, available parts, source metadata, and a concise support report. Preserve the original file.
4. **Choose a practice part and section.** Start with a manageable range of measures. Proposed hand assignments must be reviewable where the score does not establish them.
5. **Preview the mapping.** Show the starting ranges, upcoming shifts, and any passage that cannot be represented faithfully with the selected mapping.
6. **Practice.** Begin in Learn Notes. Rhythm and Listen remain directly available. Keep tempo, looping, and the optional score within the same session.
7. **Review a useful result.** Identify difficult measures and the kind of mistake, then repeat the relevant section without reconstructing the setup.

The setup check is practical calibration, not a lesson. It should be short enough that a returning user can immediately resume a piece.

## 3. Practice screen

### Layout proposal

| Area | Contents and purpose |
|---|---|
| Header | Piece name, selected part or hand, mode, current measure, and access to the local library. |
| Transport | Play/pause, tempo, loop selection, count-in, metronome, and accompaniment controls. |
| Timeline | Upcoming notes, durations, measure boundaries, a fixed play position, and advance hand-shift cues. |
| Main piano | Actual piano pitches, computer-key legends, active targets, pressed notes, and two virtual hand ranges. |
| Hand guidance | Lightweight hand outlines, piano-finger badges when available, optional computer-finger hints, and movement arrows attached to the piano. |
| Optional notation | The original musical notation with synchronized position and selectable measures. |
| Feedback | Immediate note information and a compact session summary with links to troublesome measures. |

The default view should make three things obvious: **which key to press, when to press it, and how long to hold it**. Exposing every annotation simultaneously is unnecessary. Notation and detailed guidance can be revealed without interrupting the session.

Computer-key legends belong on or beside their currently mapped piano keys. Musical pitch labels must remain distinct, for example a pitch label of C4 and a separate keycap showing the user's actual key legend. A mapping change updates those labels together with the virtual hand position. A depressed piano key must remain identifiable even when it falls outside the newly active range.

All controls must be reachable and operable with the keyboard. Focus must be visible. Playing input and text-entry input need distinct focus rules so that renaming a piece does not produce notes. Reserved transport commands must not conflict with configured musical keys. Losing focus pauses practice and releases active user notes.

### Color and motion

The initial proposal uses blue and amber to distinguish the two virtual hands. Hand labels, outlines, and position also communicate the distinction. Correctness uses an additional shape, outline, or brief label so color does not carry every meaning.

A per-note color scheme is an approved experiment for later evaluation. It should be compared with the hand-based scheme rather than combined into a confusing mixture of pitch, hand, finger, and accuracy colors.

Use restrained motion: note travel communicates time, and hand movement communicates a mapping transition. Provide reduced-motion behavior that preserves the same information. Prefer schematic hands over detailed animation that implies unsupported precision.

## 4. Adaptive keyboard mapping

### Mapping contract

Each virtual hand owns a fixed set of physical-key slots. During a mapping epoch, each slot maps to one exact piano pitch. A planned transition moves the hand range and installs a new slot-to-pitch mapping. The two hands may transition independently.

The user has confirmed that a physical key may represent C4 before a shift and D4 afterward. The design is therefore not limited to octave switching. The exact slot count, chromatic arrangement, physical positions, and comfortable span remain implementation hypotheses to resolve through an early interactive prototype.

Range planning uses score pitches, timing, and practice-hand assignments. It must work when no fingering metadata exists. The application activates normal planned movements automatically; the user does not need to shift octaves manually to follow a feasible passage. Missing finger annotations may limit detailed guidance, but must not disable visible hand repositioning.

The mapping plan must be derived from the score and selected practice section before the user performs it. It must not be derived from whichever key the user happens to press. Within a stable epoch, a wrong key produces its mapped wrong pitch and receives meaningful feedback.

### Planning objectives

The proposed planner should:

- Cover the required notes and simultaneous chord tones for each assigned hand.
- Keep mappings stable over understandable musical segments.
- Minimize unnecessary shifts and avoid mapping every successive target onto the same convenient key.
- Prefer transitions in rests or at other safe boundaries.
- Preview each shift early enough for the user to understand the new range.
- Detect held-note conflicts, overlapping targets, and unrepresentable passages before practice.
- Keep the original score unchanged and identify any separately approved practice adaptation.

Score staff and voice information can help propose hand assignments, but they must not be treated as infallible left/right-hand information. Cross-staff writing and ambiguous assignments require explicit handling. Users must be able to correct the practice assignment without editing the original source file.

### Held notes and repeated keys

A key-down creates a binding between its physical key, resolved pitch, sounding voice, mapping version, and onset time. Key-up releases that recorded voice. It never recalculates the note from the latest range position.

A held physical key cannot simultaneously start another pitch after a range shift. The planner must find a feasible transition or mark the conflict. Operating-system key-repeat events must not create new attacks. A genuine release and press is required to replay a note.

Simultaneous unisons may be represented as one assessed pitch with multiple source-note references, including when both hands share that pitch. A selected-hand exercise restricts valid input to that virtual hand's mapped region. When separate keys create separate sounding voices, retain their independent lifetimes so one release cannot stop another. One press must not satisfy unrelated later attacks of the same pitch. The target model must make these distinctions explicit rather than matching only on note name.

### Transition behavior

In Learn Notes, the application may wait at a planned shift boundary until the necessary keys are released, then show and activate the next range. The wait is part of guided practice and earns no timing penalty.

In Rhythm, shifts follow a precomputed timeline, preferably during rests. Input must resolve against the mapping active at its event time. The renderer must not decide mapping activation from animation frames. Early and late feedback must not silently choose whichever of two mappings makes a press correct.

A chord is a simultaneous target group. The application cannot move a hand window between chord tones and still describe the result as the original chord performance. Hardware reporting limits, insufficient range, and held-key collisions must produce an understandable diagnostic. Do not silently drop pitches, fold octaves, rewrite the arrangement, or convert chords into arpeggios.

### Layout and hardware support

The requirement is layout-independent operation, not a claim that every physical key combination is reportable on every device. Physical key identities drive mappings; operating-system layout information supplies legends where available. Calibration and user-editable labels cover missing information and unusual layouts. Remapping must support different keyboard shapes and reserved keys.

The setup check should exercise the actual combinations used by the proposed map. It may flag suspected or user-confirmed unsupported combinations. During practice, however, an absent event cannot distinguish a missed press from a hardware reporting limit: the application cannot detect an unreported press. Feedback must not claim to diagnose that cause. Store calibration evidence and each keyboard profile locally, and allow recalibration when the device or layout changes.

## 5. Practice modes and feedback

| Mode | Transport behavior | Assessment |
|---|---|---|
| Learn Notes | Waits for the required note or chord and supports safe mapping transitions. | Pitch and completion; no timing grade. |
| Rhythm | Runs continuously at the selected tempo using the planned ranges. | Pitch, note onset, and held duration, reported separately. |
| Listen | Demonstrates the supported score section and the same visual mapping. | No assessment. |

Tempo changes, loops, per-part or per-hand practice, optional accompaniment, metronome, and count-in belong in the initial product. They must operate on the same musical timeline. Accompaniment follows waits in Learn Notes so the user and demonstration do not diverge.

Wrong notes remain audible as the actual pitches the user played. Feedback should identify the mismatch without adding a harsh alarm. In Rhythm, distinguish wrong pitch, missing note, early or late onset, and early or late release. Do not count operating-system repeats as repeated mistakes or allow one performed note to satisfy multiple unrelated targets.

Use a documented timing tolerance and assess chord onsets within a defined window. Initial tolerance values are tuning proposals to test with beginners, not settled product commitments. Pauses, count-ins, focus changes, and explicitly excluded input combinations must not contaminate the score. Missing events during normal practice remain missing-note outcomes, without an unsupported claim about their physical cause.

Loop boundaries reset the relevant practice state, release user voices safely, and clearly indicate the next pass. Preserve source ties in the normalized model. A loop beginning inside a tied note needs an explicit target policy and test fixture; it must not create a hidden mandatory attack.

Results should lead to a next action: for example, identify measures with repeated pitch mistakes or unstable timing. Learn Notes must not show a fabricated rhythm score. Avoid reducing every session to an unexplained composite percentage.

## 6. Fingering and hand guidance

Keep four concepts separate:

1. **Virtual range position:** where the current mapping sits on the piano.
2. **Piano fingering information:** which piano finger an annotation recommends for a note.
3. **Recommended typing hand and finger:** which computer-keyboard hand and finger are suggested for a physical-key slot.
4. **Actual user technique:** which physical finger and motion the user performed, which this input method does not observe.

MusicXML permits fingering annotations but does not require them.[1] Preserve imported annotations and their provenance. Support local user edits without modifying the original score. Automatically suggested annotations, if introduced, must remain visibly marked as suggestions and independently editable.

Computer-finger hints are editable recommendations attached to physical-key slots. They remain stable when a virtual hand shifts and its pitches change. Show them optionally beside the computer-key legends in the same piano view, with an explicit computer-hand/finger label. Keep these hints visually distinct from piano-finger badges so a beginner cannot mistake a typing recommendation for a piano fingering. This adds guidance without introducing a separate keyboard mode or asserting that the user followed it.

An absent fingering is an explicit unknown state. Do not invent a finger badge merely to complete the illustration. Hand outlines can communicate range movement while withholding unsupported detailed poses. A valid range plan does not establish valid finger crossings, hand posture, or anatomical motion.

## 7. Import fidelity and initial support

MusicXML is the sole score-import family. Plain XML and compressed MXL are both required; MXL is a container for score data, so it needs deliberate archive handling rather than treatment as ordinary text.[2]

The importer produces a support report before practice. Rendering a symbol successfully does not prove that the practice engine interprets its musical behavior. Unsupported performance instructions must never disappear silently.

| Feature | Initial release target | Boundary or failure behavior |
|---|---|---|
| Plain MusicXML and MXL | Required, including container resolution and validation. | Report malformed archives, missing score files, and invalid input clearly. |
| Partwise piano scores | Required, with selectable pitched parts. | Other structures, including timewise scores, require a tested normalization path before being advertised. |
| Pitches, accidentals, rests, durations | Required. Preserve written spelling and sounding pitch separately. | Reject or isolate unsupported pitch systems. |
| Chords, voices, multiple staves | Required for the supported piano subset. | Preserve source timing; do not infer timing from visual placement. |
| Ties and explicit tempo changes | Required. | Test across measures, loop boundaries, and tempo changes. |
| Standard repeats and numbered endings | Required for the declared supported forms. | Validate playback order against fixtures. Unsupported navigation cannot be ignored. |
| D.C., D.S., coda, complex navigation | Deferred until explicitly implemented and tested. | Identify affected sections and prevent misleading practice or demonstration. |
| Fingering | Preserve source annotations and local edits. | Missing or ambiguous annotations remain unknown. |
| Grace notes, ornaments, tremolo | Deferred performance semantics. | Notation may remain visible, but affected playback requires an explicit support warning or exclusion. |
| Dynamics, articulation, pedal markings | Preserve and display where the renderer supports them. | Initial assessment concerns notes, onsets, and key-held duration; unsupported expressive playback is disclosed. |
| Unpitched parts and unusual notation | Outside the first fidelity subset. | Explain the limitation instead of manufacturing piano pitches. |

Maintain a corpus covering supported exporters, score versions, and musical features. Compatibility claims follow that corpus. Import success, notation success, faithful playback, and computer-keyboard playability are separate checks.

## 8. Conceptual data and system boundaries

| Model | Essential contents |
|---|---|
| SourceDocument | Original file identity, metadata, source locations, import diagnostics. |
| Score | Parts, voices, measures, pitches, musical durations, tempo, ties, repeats, source annotations. |
| PerformanceSequence | Ordered occurrences of score events after supported navigation is resolved. |
| PracticeSelection | Parts or hands, measure range, mode, tempo adjustment, loop and accompaniment settings. |
| KeyboardProfile | Physical-key slots, local legends, remapping, calibration results, recommended typing hand and finger. |
| MappingPlan | Per-hand epochs, exact pitch assignments, transition cues, feasibility diagnostics. |
| AnnotationOverlay | User hand assignments and fingering edits, with provenance. |
| SessionState | Transport position, active epoch, held-key bindings, active voices, current targets. |
| SessionResult | Relevant settings, assessed events, measure-level results, and detected limitations. |

The normalized score is the shared source for sound, timeline, feedback, and notation synchronization. Preserve a link from each performed event back to its source note and measure. Repeated measures require distinct performance-occurrence identities.

A single authoritative performance component owns transport, mapping activation, and input interpretation. UI code requests actions and displays snapshots. Parsing, planning, file access, and expensive summaries remain outside the audio callback. Sample data and bounded voice storage must be ready before playback.

The current implementation proposal is a native Rust application using SDL3, with native Verovio and resvg under evaluation for notation. This is not a user-approved language commitment. Keep engine, input, audio, rendering, and notation interfaces separable so feasibility results can change the implementation without rewriting the product contract. The companion technology document owns that comparison.

## 9. Performance and reliability criteria

Measure the qualities the product promises. Do not declare low latency or a small footprint from the choice of language or toolkit.

For each target operating system, record installer size, installed size, cold and warm startup, idle and practicing memory, active CPU use, frame pacing, audio underruns, and input-to-sound timing. Record hardware, sample rate, buffer configuration, build mode, and measurement method.

Distinguish application-observed input-to-mixed-sample timing from physical-key-to-audible-sound latency. The latter requires an appropriate end-to-end measurement setup. Report distributions and worst observed stalls rather than only averages. Measure notation startup and a large supported score separately from an empty session.

Set numerical release budgets after the feasibility baseline, before feature expansion. Record those budgets and the measured results in the project. A package that requires downloading samples or installing a runtime does not meet the offline installation requirement.

Recover cleanly from focus loss, audio-device failure, queue pressure, invalid imports, interrupted writes, and shutdown. None should leave notes sounding indefinitely or corrupt the original score. Save local state atomically where practical.

## 10. Initial task roadmap

Tasks are implementation proposals. Dependencies establish the order of evidence; they do not prevent independent work where interfaces are agreed.

| ID | Task | Dependencies | Done criteria |
|---|---|---|---|
| QW-001 | Establish native feasibility and measurement baseline. | None. | Build and run on all three operating systems; capture physical input; play bundled piano audio; demonstrate a native notation fixture with source-event synchronization; measure size, startup, memory, and input/audio timing; document provisional budgets and blockers. |
| QW-002 | Prototype adaptive mapping and ergonomics. | QW-001. | Two fixed physical regions control moving piano ranges; non-octave shifts visibly change labels and pitches; layout calibration/remapping and editable typing-finger hints work; beginner trials select a usable slot arrangement; held-note and chord-conflict examples are demonstrated. |
| QW-003 | Normalize MusicXML and establish fidelity corpus. | QW-001. | Plain and compressed fixtures produce expected score events; voices, chords, ties, tempo, supported repeats, and source references are verified; unsupported features generate specific diagnostics. |
| QW-004 | Implement deterministic planning and performance state. | QW-002, QW-003. | Plans are independent of performed keys; recorded inputs replay to identical mappings and judgements; key-up releases the original voice; repeats, collisions, and infeasible passages have defined outcomes. |
| QW-005 | Implement practice transport and feedback. | QW-004. | Learn Notes, Rhythm, Listen, tempo, loops, part/hand selection, accompaniment, count-in, and metronome share one timeline; mode-specific grading and loop-state tests pass. |
| QW-006 | Complete the piano-centered interface and guidance. | QW-002, QW-005. | Users can identify the next key, duration, and shift without a separate keyboard panel; all controls work by keyboard; typing-finger hints remain distinct from piano-finger guidance; source, edited, suggested, and unknown fingering states remain distinct; reduced-motion behavior is usable. |
| QW-007 | Integrate optional notation and synchronization. | QW-003, QW-005. | Supported notes, source measures, repeats, and loop selections stay aligned across notation, timeline, and sound; renderer outputs are checked on all three systems; disabling notation preserves practice behavior. |
| QW-008 | Add local library, progress, and recovery. | QW-003, QW-005, QW-006. | Imported sources remain intact; profiles, overlays, selections, and useful results survive restart; invalid or interrupted state is recoverable; no core operation requires network access. |
| QW-009 | Package and validate the release candidate. | QW-001 through QW-008. | Clean-machine offline installation succeeds on the declared OS/architecture matrix; performance budgets, asset/license checks, keyboard accessibility, audio recovery, and supported-score tests pass. |

QW-001 and QW-002 are decision gates before substantial feature implementation. They must expose mapping ergonomics, key-to-sound latency, notation synchronization feasibility, and three-platform distribution risks early. Later tasks turn those proofs into production behavior rather than postponing the first check of a fundamental dependency.

## 11. MVP gates

The first release is ready only when all of the following are true:

- **Interaction:** beginners can explain what a hand shift changes, follow a short phrase, and identify a wrong note without assistance. Evaluate adults and children separately where practical.
- **Mapping integrity:** no hidden remapping accepts arbitrary input; held notes, simultaneous chords, and impossible passages follow the documented rules.
- **Musical fidelity:** every advertised import feature passes the supported corpus, with explicit limitations for other features.
- **Synchronization:** piano, timeline, optional notation, assessment, and demonstration refer to the same event occurrence through tempo changes, repeats, waits, and loops.
- **Platform delivery:** the agreed packages run offline on clean systems without a developer toolchain or separate runtime installation.
- **Performance:** recorded results meet the budgets established after QW-001, including sustained practice rather than only startup demos.
- **Trust:** finger provenance, unknown information, layout calibration, and hardware limitations are visible where they affect the user.

## 12. Bounded future work

After the MVP gates, evaluate alternative color schemes, including per-note colors; a dedicated children's presentation; broader MusicXML fidelity; improved schematic hand movement; and better assistance with editable fingering. Any automatic fingering work must retain provenance and acknowledge its limitations.

Improve the mapping planner using observed difficult passages and beginner feedback. Measure whether new behavior reduces confusion before adding more automatic adaptation. Preserve the user's ability to understand why a key now produces a different pitch.

These are candidates, not commitments. They do not reopen the exclusions of MIDI, cloud accounts, browser delivery, mouse-play, or a full course curriculum.

## References

1. W3C, [MusicXML technical annotations](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/technical/) and [fingering](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/fingering/).
2. W3C, [Compressed MXL files](https://www.w3.org/2021/06/musicxml40/tutorial/compressed-mxl-files/) and [MusicXML reference](https://www.w3.org/2021/06/musicxml40/musicxml-reference/).
