# Weftover

https://weftover.com

A native weaving draft editor in Rust and egui. No web UI.

    nix run                 # run it
    nix develop             # dev shell: cargo run, cargo test
    nix flake check         # build and test the package
    nix build .#web         # static files for the browser, see deploy/

- `crates/core`: draft model, editing operations, undo, WIF, rendering, analysis,
  and the weave library (`structures/`). No UI code.
- `crates/app`: the app.

## Working on large drafts

- Drag on the cloth to select a block; pull a round handle to repeat it.
  It snaps to whole repeats (Shift for partial, double-click to fill).
- Drag the numbers to select ends or picks. Shift-click extends. Or type the range.
- Click or drag the map to move around. Ctrl+wheel zooms at the pointer.
- Type sequences: `1-4` run, `3x(...)` repeat, nested brackets, `1+3` both, `0` blank.

## Weave library

Entries are plain data in `structures/library.rs`. Tests check every one: it
parses, every thread interlaces, floats match the stated length, and it forms
the stated number of layers. Fonts: Source Sans 3 (SIL OFL, see
`crates/app/assets`).

## Sections, blocks and 3D

- Select a block, then Weave… puts a weave in that part only. `core/compose.rs`
  works out the fewest shafts that do both jobs and refuses past 32.
- Blocks tab: named pieces of cloth, threading or treadling, kept as WIF files
  in the data folder and usable in any draft.
- Loom > Huck lace designer: draw a block design; `core/huck.rs` works out the
  threading and lifts.
- 3D (key 4): `core/yarn.rs` estimates the washed shape, `core/drape.rs` moves
  the sheet, `app/scene.rs` draws it with the OpenGL that egui already uses.

## Sources

Weaves come from public-domain books, traditional practice and published
drafting rules; each entry names its source. Do not add copyrighted drafts or
another program's pattern files. See `reports/` and `research_notes/`.

## Next

- Printing / PDF of the full draft
- Profile drafts and block substitution
- Thread thickness and spacing per thread (preserved from WIF, not shown)
- macOS and Windows installers
- Loom control, per loom, with hardware to test on
