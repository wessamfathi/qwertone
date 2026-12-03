# Qwertone: tech stack decision and comparison

**Date:** 2026-12-03  
**Status:** Provisional recommendation for implementation planning, subject to validation.  
**Related document:** [App design, initial tasks, and future work](DESIGN.md)

Rust has been requested for consideration, not definitively selected. This document recommends a starting architecture, explains its costs, and identifies the evidence needed to commit to it. Nothing here claims a measured installer size or input-to-sound latency.

## 1. Confirmed constraints

These requirements take precedence over framework convenience:

| Requirement | Consequence for the implementation |
| --- | --- |
| Open-source desktop application for macOS, Windows, and Linux | Build, package, and verify native releases on all three platforms. |
| Fully offline operation | Bundle required sounds, fonts, and application resources. Import, playback, practice, and progress must work without network access. |
| Native application with a small installation and responsive audio | No Electron, browser engine, or webview. Measure the complete package and the actual audio path. |
| No separately installed application dependencies | Ship required application libraries with each package. Do not expect users to install Rust, SDL, Verovio, or a language runtime. |
| Physical computer keyboard as the only musical input | No mouse-triggered piano notes and no MIDI input. Pointer interaction can still operate ordinary UI controls. |
| MusicXML import | Support plain MusicXML and its compressed MXL container, with explicit import diagnostics. |
| Dynamic virtual hand positions | The same physical key can represent a different note after a virtual hand shifts. Its displayed note label must update accordingly. |
| Optional full notation, finger guidance, and a practice timeline | Keep notation, musical timing, guidance, and feedback synchronized through one score model. |

The product is a practice tool for beginners of different ages. It is not a course platform. The full behavior and scope live in [DESIGN.md](DESIGN.md).

## 2. Provisional recommendation

Use **Rust for the application core, SDL3 for desktop input/windowing/2D rendering/audio, and native Verovio for notation**. Display Verovio's SVG output through Rust's `resvg` renderer as cached textures.

| Responsibility | Proposed implementation |
| --- | --- |
| Practice state, mapping, scoring, transport, persistence | Rust modules with no dependency on rendering details |
| Window, events, physical keyboard input, 2D composition | SDL3 through a narrowly used Rust binding |
| Audio device and PCM delivery | SDL3 audio; an app-owned sample player and voice mixer |
| MusicXML interpretation and full score layout | Native C++ Verovio behind an app-owned safe interface |
| Staff-page rasterization | `resvg`/`usvg`/`tiny-skia`, cached by layout and display scale |
| App text | Bundled UI font and cached text rendering; validate SDL_ttf before selecting the final text implementation |
| Data | Original imported files, versioned local JSON, and disposable derived caches |
| Build | Cargo for Rust, a pinned native build for SDL3 and Verovio, platform release jobs |

This is a Rust application with native C/C++ dependencies. It is not a pure Rust stack.

Rust's ownership system checks memory-management rules at compile time. That is useful for maintaining clear ownership of samples, active voices, imported scores, and worker messages. It does not automatically make a program faster or make its audio callback safe from allocation and contention. Those remain architectural responsibilities. [Rust ownership documentation](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html).

SDL3 provides cross-platform access to audio, keyboard input, and graphics, and officially supports the three target desktop platforms. The reason to start with it is the compact integration surface for this particular 2D instrument-like application, not an unmeasured claim that it beats every alternative. [SDL3 overview](https://wiki.libsdl.org/SDL3/FrontPage).

### Rust binding risk

The `sdl3` crate explicitly states that parts of SDL3 support may be incomplete. It also links a system shared SDL3 library by default; enabling a source build or arranging private bundled libraries is a deliberate release-build choice. Validate the required input, renderer, audio, dialog, and device-event APIs before committing. A small missing call can be wrapped locally; broad gaps would justify using C++ directly. [Rust SDL3 documentation and feature flags](https://docs.rs/sdl3/latest/sdl3/).

## 3. Architectural boundaries

Keep platform code replaceable without turning every operation into an abstraction.

**The Rust practice core** owns score selection, the current performance position, note matching, held-key state, hand positions, user options, loops, and results. Its deterministic logic should run without opening a window or an audio device.

**The main/UI thread** owns the window and render resources. It pumps timestamped input into the authoritative performance core and renders snapshots. The core orders events, updates practice state, and produces audio commands. Use an explicit event-dispatch and presentation strategy to minimize input delay; rendering and presentation can still delay event processing. Measure event-to-audio-command latency under load. A separate audio callback does not remove that risk. SDL keyboard events expose a physical scancode, a layout-dependent keycode, a timestamp, and a repeat indicator. Use those fields deliberately instead of treating text characters as physical keys. [SDL keyboard event reference](https://wiki.libsdl.org/SDL3/SDL_KeyboardEvent).

**The audio path** owns the active voice state and produces PCM from already available samples. Send compact commands through a bounded queue. Do not put XML parsing, score engraving, file reads, logging, UI locks, or unbounded allocation in the callback. Queue-overflow behavior must release voices safely rather than silently losing note-off commands.

**The import/notation worker** owns its Verovio toolkit and performs parsing, layout, timing extraction, and SVG production. It returns Rust-owned data and render results. Background work must be cancellable at useful boundaries, and stale results must not replace the current score after a later import.

**The persistence layer** writes progress and settings away from the audio path. It must not depend on either SDL objects or Verovio pointers.

These boundaries make it possible to replace SDL audio with another backend, or move the application shell to C++, without redesigning what a note, practice session, or hand shift means.

## 4. Dynamic mapping and input correctness

Store physical key identity separately from its printed label and current musical assignment. A keyboard layout change must not silently rearrange the user's finger positions.

Store suggested physical typing hand/finger in a `KeyboardProfile`, separately from piano fingering. A virtual hand shift changes musical assignments; it does not rewrite the physical finger recommendations.

A mapping state records each virtual hand's position and the note assigned to each active physical key. When a hand shifts, update the keyboard labels, virtual piano highlights, upcoming prompts, and feedback targets together. Do not infer the musical assignment independently in each view.

On key-down, resolve the mapping once and store the resulting note/voice identity. On key-up, release that recorded voice even if the virtual hand has moved meanwhile. Ignore operating-system key repeat for note attacks. Define clear release/reset behavior for focus loss, pause, score replacement, and audio-device interruption.

The app cannot infer a key press the keyboard never reports. A missing event alone cannot distinguish a missed key from a hardware limitation. Test practical chord combinations during calibration; adapt or exclude suspected or user-confirmed unsupported combinations rather than automatically penalizing them. Preserve the calibration result. Dynamic mapping solves range access; it does not guarantee that every arrangement is physically playable.

## 5. MusicXML is more than XML parsing

Verovio provides a native C++ toolkit and an official plain C function interface. Use a small app-owned safe Rust wrapper around the required C entry points, with an explicit handle lifetime, error handling, and output ownership. Extend that boundary with a C++ façade only where necessary. This does not require JavaScript or a browser. [Verovio native library and C interface](https://book.verovio.org/installing-or-building-from-sources/library.html).

A generic XML parser, or a Rust crate that maps MusicXML tags into types, is not a replacement for musical interpretation and engraving. MusicXML carries timing through divisions, durations, chords, and forward/backward cursor movement. It also distinguishes sounding ties from their drawn notation. [MusicXML timing tutorial](https://www.w3.org/2021/06/musicxml40/tutorial/midi-compatible-part/), [MusicXML note semantics](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/note/).

Create one canonical imported-score snapshot, then a performed timeline that represents the chosen repeat/navigation path. Preserve:

- Original file bytes and import diagnostics.
- Source note identity and its mapping to the engraving engine's element identity.
- Written pitch spelling separately from sounding pitch.
- Rational beat onsets and durations, parts, voices, staves, rests, and chord groups.
- Tie chains, tempo changes, and repeat occurrences.
- Imported fingering, user corrections, and suggested fingering as distinct provenance.

Use that model for audio demonstration, note targets, timeline positions, and feedback. Keep an explicit mapping back to displayed notation. Do not run separate importers that silently disagree about which note happens next.

Tied continuations should not demand another attack. Repeated passages need distinct performance occurrences even when they refer to the same written note. Tempo changes require piecewise beat-to-time conversion. Simultaneous unisons can share one assessed pitch target with separate notation references. The selected hand restricts eligible input; one attack must never satisfy unrelated later attacks.

Verovio exposes timing and expansion maps as well as SVG output. Evaluate those APIs when creating the adapter; do not assume generated IDs are stable across reimports or that every MusicXML construct is preserved. Its own input documentation describes conversion and container constraints. [Verovio toolkit methods](https://book.verovio.org/toolkit-reference/toolkit-methods.html), [supported inputs](https://book.verovio.org/toolkit-reference/input-formats.html).

MusicXML fingering is optional. Staff membership is not sufficient evidence for hand assignment, and finger numbers do not specify a complete hand trajectory. Preserve imported information and clearly label application-generated guidance. [MusicXML technical notation](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/technical/), [fingering semantics](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/fingering/).

Verovio already handles MXL. Add a separate archive reader only if a concrete import or source-preservation requirement needs it. Keep custom parsing focused on metadata and unsupported annotations, rather than gradually building an unplanned second score engine.

## 6. Audio design and measurement

Start with one bundled piano sample set and an app-owned polyphonic sample player. Load and decode required sample data before practice. Give note release an envelope, define voice limits and stealing behavior, and provide an immediate all-notes-off operation.

SDL3 can open an audio device and associated stream with a callback that supplies PCM. The application still controls its mixer, buffering strategy, and recovery behavior. Do not confuse an API's availability with a measured latency guarantee. [SDL audio stream API](https://wiki.libsdl.org/SDL3/SDL_OpenAudioDeviceStream).

Use the audio playback position as the reference for timed practice, with an explicit relationship to input timestamps and display time. Where the backend does not expose a reliable device-playhead measurement, document the estimate and calibration method. The animation clock must not become the musical authority.

Measure the whole input-to-sound path and its variability. Also record callback scheduling, buffer configuration, underruns, device changes, and performance during score import and window activity. A requested buffer size alone is not the final latency: queued audio, conversion, the operating system, and the output device can contribute.

Start tests with built-in or wired output to establish a reproducible baseline. Treat wireless output as a separate user configuration. Set numerical release budgets after measuring representative hardware. Neither Rust nor C++ guarantees responsiveness when the application queues excessive audio or blocks input processing.

## 7. Rendering and resource choices

Draw the practice timeline, hand guides, keyboard, and controls using the app's native 2D renderer. Use `resvg` for optional notation pages, then upload the resulting images as SDL textures. `resvg` supports static SVG and uses `tiny-skia`; it is not an animated browser DOM. [resvg project](https://github.com/linebender/resvg), [tiny-skia project](https://github.com/linebender/tiny-skia).

Cache notation by score revision, layout, and display scale. Rasterize visible pages or tiles as needed. Draw the playhead and changing feedback separately. Re-layout after meaningful score or viewport changes, not for each frame. Retain the source SVG and element geometry needed for highlighting.

Bundle the selected UI font and Verovio's required font/resources. SDL_ttf is a candidate for text; it wraps FreeType and HarfBuzz and has additional dependencies. Count those in the package budget instead of assuming font rendering comes free with SDL. [SDL_ttf documentation](https://wiki.libsdl.org/SDL3_ttf/FrontPage).

A custom SDL interface also owns keyboard navigation, focus indication, scaling, text entry, and accessibility integration. A successful animated piano display does not prove that the surrounding app is usable. Treat basic accessibility and high-DPI behavior as acceptance criteria during the first UI work.

## 8. Local data

Use explicit schema versions for settings, score metadata, practice sessions, finger corrections, and mapping presets. JSON with Serde is a reasonable starting format because the data remains inspectable and migration logic can be explicit. [Serde documentation](https://serde.rs/).

Keep imported originals separate from derived caches and user edits. Cache keys should include the source fingerprint, importer version, and relevant options. A cache can be rebuilt; a user's corrections and practice history cannot.

Write through temporary files and replace only after a successful write, using platform-appropriate behavior. Recover gracefully from a missing score, an older schema, or an interrupted write. A database is unnecessary until actual query or data-volume needs justify one. No account or network service is required for these functions.

## 9. Comparison of the viable native approaches

The judgments below are engineering assessments for Qwertone, not benchmark results.

| Approach | Advantages for this app | Costs and uncertainties | Decision |
| --- | --- | --- | --- |
| **Rust + SDL3 + Verovio** | Rust-owned practice model; one platform library for events, rendering, and audio; native score engine | Rust SDL3 coverage must be verified; native build integration remains; custom UI/accessibility work | Provisional recommendation |
| **C++20 + SDL3 + Verovio** | Direct use of SDL and Verovio; fewer language boundaries; strong fit for an experienced C++ team | Manual lifetime/concurrency discipline; app still needs the same audio, import, and UI verification | Direct fallback if Rust integration costs outweigh its benefits |
| **Rust + winit + wgpu + CPAL + Verovio** | Independent windowing, GPU, and audio components; flexible rendering and audio choices | More integration points; custom UI remains; dependency and backend complexity must be measured | Reserve for a demonstrated SDL limitation |

`winit` handles windowing/events, `wgpu` supplies a cross-platform graphics API, and CPAL provides low-level audio streams and device configuration. They are credible components, but selecting all three does not by itself deliver better latency or a smaller package. [winit](https://github.com/rust-windowing/winit), [wgpu](https://github.com/gfx-rs/wgpu), [CPAL](https://docs.rs/cpal/latest/cpal/).

C++ is not a downgrade if it makes the maintained native system simpler. Choose it if the Rust prototype requires extensive raw bindings, makes packaging unreliable, or slows delivery without a compensating maintenance benefit. Preserve the same score, mapping, and timing architecture.

The modular Rust alternative becomes preferable if a concrete audio-device requirement or rendering feature cannot be met cleanly through SDL. Replace the affected boundary based on evidence rather than changing the whole stack for ecosystem preference.

Electron and webview approaches are outside the confirmed requirements. General desktop frameworks are not needed for this decision unless the custom UI's accessibility or development cost proves unacceptable. Reopening that choice should follow an observed problem and a focused comparison.

## 10. Packaging and licenses

Produce self-contained application packages for a declared platform matrix. Bundle the application-owned shared libraries and resources, or selectively link libraries statically where appropriate. Do not adopt a blanket rule that every dependency must be statically linked.

Self-contained means users do not install Qwertone's application dependencies separately. It does not mean independence from operating-system APIs, audio/graphics drivers, or all Linux system libraries. Choose minimum OS/distro versions and supported CPU architectures, then test on clean machines without development tools.

For native dependencies, use pinned source/vendor builds or a controlled private-library build. Verify runtime library discovery inside each package. Build-time downloads and compiler requirements must not become first-launch downloads or end-user setup steps.

| Component/resource | License fact to preserve |
| --- | --- |
| SDL3 | zlib license, documented by [SDL](https://wiki.libsdl.org/SDL3/FrontPage) |
| Verovio | LGPLv3, with distribution/linking requirements described in [its licensing documentation](https://book.verovio.org/introduction/licensing.html) |
| resvg | MIT or Apache-2.0, according to [its repository](https://github.com/linebender/resvg) |
| tiny-skia | BSD-3-Clause, according to [its repository](https://github.com/linebender/tiny-skia) |
| Bravura | OFL-1.1, according to [its repository](https://github.com/steinbergmedia/bravura) |
| Piano recordings and UI fonts | Separate asset licenses; record the exact chosen files and any modifications |

The app's own open-source license remains to be selected. A permissively licensed Rust wrapper does not change Verovio's license. Keep third-party notices, exact component versions, and asset provenance in the release process. Determine the linking arrangement alongside the application license.

The compact FreePats Upright Piano KW and the larger Salamander Grand Piano are candidate sources with documented CC0 and CC BY 3.0 terms respectively. They are not yet selected assets, and the final sound/size tradeoff requires listening and package measurement. [FreePats piano sources](https://freepats.zenvoid.org/Piano/acoustic-grand-piano.html).

## 11. Validation gates before commitment

The implementation sequence is in [DESIGN.md](DESIGN.md). These gates determine whether the provisional stack is acceptable.

| Gate | Required evidence |
| --- | --- |
| Native integration | A reproducible release build and offline launch on all target platforms; required SDL APIs available without pervasive unsafe glue |
| Musical input | Correct attack/release, repeat filtering, focus-loss recovery, simultaneous keys, layout labels, and remapping while notes are held |
| Audio | Measured latency distribution and stable playback under UI/import load; bounded work in the callback; device-loss recovery |
| MusicXML interpretation | A fixture collection covering chords, multiple voices, ties, repeats/endings, tempo changes, tuplets, rests, cross-staff writing, and missing fingering |
| Score synchronization | Written note IDs, repeated occurrences, timeline targets, and highlighted notation agree; unsupported semantics produce visible diagnostics |
| Rendering and usability | Smooth practice motion, readable high-DPI text, bounded notation cache growth, keyboard focus/navigation, and an assessed accessibility path |
| Distribution | Measured compressed and installed sizes, startup time, memory use, bundled-resource completeness, and license inventory |

Use representative scores from more than one exporter, plus small manually inspectable fixtures. Test the musical rules and lifecycle transitions that could misgrade a user or leave a note sounding. Do not create large test suites that simply mirror drawing code.

After the spike, record the actual hardware, OS, compiler/dependency versions, score sizes, audio configuration, and results. Then set explicit acceptance budgets for latency, variation, install size, memory, startup, and frame pacing. Until those measurements exist, numerical targets remain proposals rather than promises.

## 12. Decisions still open

- Final Rust versus C++ selection after the native integration spike.
- Exact dependency versions, enabled features, and static/shared linking choices.
- Supported OS/distro/architecture matrix and release-package formats.
- UI text/accessibility implementation and bundled fonts.
- Piano sample selection, sample format, and package-size budget.
- Application license and distribution notices.
- Explicit handling of score constructs that cannot yet be played or graded faithfully.

The default next implementation decision is to validate the Rust + SDL3 path while retaining C++20 + SDL3 as the direct fallback. Product scope, dynamic mapping behavior, and score correctness remain the same whichever language is chosen.
