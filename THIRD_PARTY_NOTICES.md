# Third-party notices

## GLSL shader sources (Core/shaders/)

The ten built-in shaders (`chromatic`, `circle_blur`, `fisheye`, `glitch`,
`grayscale`, `noise`, `pixel`, `radial_blur`, `shockwave`, `vignette`) are
copied from Phi-TKC-render-lib (`prpr/src/core/shaders`), which is licensed
under **GPL-3.0-only**.

- Source: https://github.com/... (Phi-TKC-render-lib, provided in the workspace)
- License: GNU General Public License v3.0 only
- These files remain under GPL-3.0-only. They are used here to read parameter
  defaults (`// %...%` annotations) and are not linked into the MIT-licensed
  application binary.
- The shader sources also carry attribution comments for upstream inspiration
  (godotshaders.com / shadertoy.com); those notices are preserved in the files.

## Reference projects consulted (not copied)

- Phi-TKC-render-lib (GPL-3.0-only) — format semantics, easing functions,
  block-area math, judgement windows.
- ReChigros (GPL-3.0) — cross-verification of coordinates and controls.
- Phi-TKC (GPL-3.0) — visual design parameters.

No source code from these projects is copied into the MIT-licensed Rust core
or Swift app, except the shader files listed above.

## stb_vorbis (App/COgg/stb_vorbis.inc)

Ogg Vorbis decoder, public domain (dual-licensed MIT / public domain) by
Sean Barrett and contributors. https://github.com/nothings/stb

The wrapper in `App/COgg/ogg_decode.c` is part of this project (MIT).
