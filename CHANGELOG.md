# Changelog

## 0.1.0 — 2026-12-26

Initial implementation.

### Core (Rust)

- RPE / Official / PEC / extra.json / info.yml / info.txt / resource pack parsing.
- Exact beat triples, multi-BPM, offset semantics.
- 29 RPE easings, Bezier, clamping, block-area 101-entry easing table.
- Unified runtime snapshot (chart space, aspect handled by renderer).
- Edit commands with unknown-field errors; snapshot undo/redo; C ABI.
- 65 unit + 35 integration tests; 18 real samples round-trip regression.

### App (Swift)

- Project browser, editor workspace (preview / inspector / timeline).
- Metal renderer for background, lines, notes, holds, blocks.
- AVFoundation playback with audio clock; waveform peaks.
- Play mode with judgement; immersive recording (smart / direct / BPM fill).

### Build

- `xtool` project (Linux/macOS with Darwin SDK) and XcodeGen project (CI).
- GitHub Actions: Rust tests, Swift logic tests, unsigned IPA build + verification.
