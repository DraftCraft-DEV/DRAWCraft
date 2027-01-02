<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/drawcraft-logo-dark.svg">
    <img src="docs/images/drawcraft-logo.svg" height="140" alt="DRAWCraft™: an engraved knight's helm with a feathered plume on a blue tile, beside the name DRAWCraft with DRAW in bold capitals">
  </picture>
</p>

<p align="center">
  <b>Open-source vector design for print, signage and cutting, built in pure Rust.</b>
</p>

<p align="center">
  Page layout, drawing, shaping and production output in one app that runs natively on macOS, Windows,
  Linux and FreeBSD, and in the browser via WebAssembly. By Design Engineering Ventures {D.E.V.}.
  Built on VectorCraft by the ArtCraft team.
</p>

<p align="center">
  <img alt="Status: in active development" src="https://img.shields.io/badge/status-in%20active%20development-2d5c9e?style=flat-square">
  <img alt="Written in pure Rust" src="https://img.shields.io/badge/pure-Rust-b83a24?style=flat-square&logo=rust&logoColor=white">
  <img alt="Runs on macOS, Windows, Linux, FreeBSD and the web" src="https://img.shields.io/badge/runs%20on-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20FreeBSD%20%C2%B7%20Web-555555?style=flat-square">
  <img alt="MCP server for agents" src="https://img.shields.io/badge/agents-MCP%20server-555555?style=flat-square">
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-555555?style=flat-square">
</p>

<p align="center">
  <a href="#status">Status</a> ·
  <a href="#files">Files</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#built-on-vectorcraft">Built on VectorCraft</a> ·
  <a href="#license-and-credits">License</a> ·
  <a href="https://github.com/DraftCraft-DEV/DraftCraft/blob/main/TRADEMARKS.md">Trademarks</a>
</p>

> [!IMPORTANT]
> **Trademarks.** DRAWCraft™, its logo and its app icon are claimed trademarks of
> [Design Engineering Ventures](https://github.com/DraftCraft-DEV) (the D.E.V. family). They are claimed,
> not registered. The family's list is in [TRADEMARKS.md](https://github.com/DraftCraft-DEV/DraftCraft/blob/main/TRADEMARKS.md)
> and the terms of use are in the
> [brand agreement](https://github.com/DraftCraft-DEV/DraftCraft/blob/main/docs/brand/BRAND-AGREEMENT.md).
> The source code stays under MIT OR Apache-2.0; the marks are not covered by that licence.

> [!NOTE]
> **DRAWCraft™ is a fork.** It's [VectorCraft](https://github.com/storytold/vectorcraft), the ArtCraft team's
> open-source vector illustration app, grown in a new direction by
> [Design Engineering Ventures {D.E.V.}](https://draftcraft.dev), founded by SkryxDev and WithShalom Studios.
> It is not made, endorsed or supported by the ArtCraft team, and it is not affiliated with Corel. CorelDRAW,
> Illustrator and the other product names here are their owners' trademarks, used only to say which files and
> workflows DRAWCraft works with.

## What DRAWCraft is for

VectorCraft follows the workflow of an illustration app: one canvas, artboards, live appearance. DRAWCraft keeps
all of that, and every file VectorCraft reads and writes, and adds the things a sign shop, a laser or vinyl
cutter, an engraver or a print shop reaches for in page-layout drawing apps:

- **Pages and master layers:** multi-page documents, a page sorter, layers shown on every page.
- **Rulers and guidelines** built for page layout, with snapping to pages, guides and objects.
- **Drawing and shaping tools** in a page-layout style: pick, shape, freehand and Bézier, smart fill; weld, trim,
  intersect and boundary as one-click commands; art placed inside a shape and edited there.
- **Interactive effects:** blend, contour, envelope and extrude, live and editable.
- **Production output:** cut contours, hairlines, plotter and cutter output (PLT/HPGL), laser and engraving
  output, print merge, barcodes, bleed and marks.
- **CorelDRAW files:** `.cdr` drawings opened as editable pages, layers and objects (already in, from VectorCraft).

Each feature is built clean-room, from public documentation, under the rules in [`AGENTS.md`](AGENTS.md), and
named in DRAWCraft's own words.

## A look around

These screenshots are of VectorCraft, which today's DRAWCraft matches feature for feature.

<table>
<tr>
<td width="50%" valign="top">
  <img src="docs/images/shot-2-ribbons.png" alt="Three live blend ribbons clipped to the artboard, one selected with its key paths showing; the Layers panel lists the clip group, the blends and the selected blend's two key paths" width="100%">
  <p align="center"><sub><b>Live Blends and Layers</b>: editable key paths, smooth colour, every object a row</sub></p>
</td>
<td width="50%" valign="top">
  <img src="docs/images/shot-4-bezier.png" alt="Direct Selection tool showing anchor points and Bézier handles on a crescent built with Pathfinder, with the contextual task bar below it" width="100%">
  <p align="center"><sub><b>Pen and Direct Selection</b>: real Bézier anchors and handles, plus a contextual task bar</sub></p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
  <img src="docs/images/shot-7-dimensions.png" alt="A bracket drawing in the light theme with linear, angular, diameter and radius dimensions; the Dimension tool is active and the Properties panel shows the selected dimension's units, precision and style" width="100%">
  <p align="center"><sub><b>Dimension tool</b>: lengths, angles and radii that follow the art they measure · <code>examples/bracket-drawing.vectorcraft</code></sub></p>
</td>
<td width="50%" valign="top">
  <img src="docs/images/shot-3-sheet.png" alt="Four artboards in the light UI theme: Pathfinder, Gradient Mesh, radial Repeat and Envelope Distort" width="100%">
  <p align="center"><sub><b>Multiple artboards, light theme</b>: Pathfinder · Gradient Mesh · live radial Repeat · Envelope Distort · <code>examples/feature-sheet.vectorcraft</code></sub></p>
</td>
</tr>
</table>

## Files

| | Opens | Saves or exports |
|---|---|---|
| **DRAWCraft** `.drawcraft` | yes | yes (the native format) |
| VectorCraft `.vectorcraft` | yes | yes |
| CorelDRAW `.cdr` (versions 1 to 27), `.cdt` templates | yes | no (exports CMX, PDF, SVG, EPS, `.ai`, EMF and DXF, which CorelDRAW reads) |
| Corel Presentation Exchange `.cmx` | yes | yes |
| SVG / SVGZ, PDF (PDF/X), EPS, DXF, EMF / WMF | yes | yes |
| Illustrator `.ai` | yes (the PDF part and the structure of the editing data) | yes (PDF-compatible, or legacy version 7 with layers and groups) |
| PSD / PSB, PNG, JPEG, GIF, BMP, TIFF, Targa, WebP | yes | PNG, JPEG, WebP, GIF, TIFF, layered PSD |
| Affinity `.af`, `.afdesign`, `.afpub` | yes | no |

**One format, two names.** `.drawcraft` is DRAWCraft's native format. VectorCraft was called DrawCraft
from 30 September to 1 October 2026, then renamed itself and dropped that name; its old files kept the
`.drawcraft` extension, so every VectorCraft still opens it as a legacy file name. A DRAWCraft file is a
VectorCraft document of the current version, so DRAWCraft and VectorCraft open each other's files, and
DRAWCraft's additions (pages, master layers) will be extra data that VectorCraft keeps without reading.
VectorCraft marks a file named `.drawcraft` as converted and offers to save it as `.vectorcraft`; nothing
in it is lost.
Details: [file-format-parity.md](docs/file-format-parity.md).

**CorelDRAW files** are read by the `craft-cdr` library from [storytold/craft-libs](https://github.com/storytold/craft-libs)
(MIT OR Apache-2.0), built from public format descriptions with every record layout's source recorded in its
`PROVENANCE.md`. DRAWCraft pins it on its own; see [`UPSTREAM.md`](UPSTREAM.md).

## Why DRAWCraft

- **Fast.** Multithreaded SIMD rendering off the UI thread. 20,000 shapes render in about 27 ms at full retina
  resolution while the interface stays at 120 fps.
- **Exact.** Exact curve booleans (no "cannot perform operation"), unlimited undo by structural sharing,
  property-tested file round trips, and units and precision a CAD user would accept.
- **Open.** A documented native format (JSON), first-class SVG, PDF, EPS and DXF, and no lock-in: every file
  saves to formats other apps read.
- **Agent-native.** Every menu item, tool gesture, panel and dialog can be driven over a JSON control channel and an
  **MCP server**, so Claude and other agents can draw, edit and export the way a person does.
- **Everywhere.** One codebase for the desktop apps and the same UI in the browser.

## Quick start

```sh
git clone https://github.com/DraftCraft-DEV/DRAWCraft
cd DRAWCraft

cargo run --release -p vectorcraft                          # desktop app
cargo run --release -p vectorcraft -- examples/dusk-poster.vectorcraft
cargo run --release -p vectorcraft -- --control 7979        # + JSON control channel
cargo run --release -p vectorcraft-cli -- mcp               # MCP server (stdio)
cargo run --release -p vectorcraft-cli -- run --in examples/ribbons.vectorcraft --export out.pdf   # headless batch
cd apps/vectorcraft-web && trunk build --release            # web build → dist/web
cargo xtask ci                                              # fmt, clippy, tests, layering, wasm, vendor names
```

The crates and Cargo packages keep VectorCraft's names (`vectorcraft-*`) so that DRAWCraft can keep taking
VectorCraft's releases; the programs (`drawcraft`, `drawcraft-cli`), product name, icon and file extension are DRAWCraft's. Fonts, graphics processors and
Wayland: see [`docs/development.md`](docs/development.md).

### Use it from Claude Code and other agents

For the open window, turn on *Let AI agents use this window* and Allow Agent Control in Preferences › AI
Integrations, then register the CLI by its absolute path:

```sh
claude mcp add drawcraft -- /absolute/path/to/drawcraft-cli mcp
```

To run without a window and keep the agent to one project's files, give both folders, as existing absolute
paths:

```sh
claude mcp add drawcraft-headless -- /absolute/path/to/drawcraft-cli mcp --automation-read-root /work/project --automation-write-root /work/project/out
```

The details are in [`docs/mcp.md`](docs/mcp.md) and [`docs/control-protocol.md`](docs/control-protocol.md).

## Status

**DRAWCraft starts again here (2026-12-28)** from VectorCraft **v0.27.0**. Today it is VectorCraft with
DRAWCraft's name, icon, logo and credits, `.drawcraft` as the native save extension, and a GitHub link where
VectorCraft shows its community Discord. Next come pages and master layers, a page sorter, page-layout rulers and
guidelines, then the page-layout tools and interactive effects.

Everything inherited from VectorCraft is where VectorCraft is: **alpha**, with about 96% of an illustration app's
menu items, tools, effects and formats present and feature depth around 79% (VectorCraft's own, self-assessed
numbers in [ROADMAP.md](ROADMAP.md) and [docs/target-app-parity.md](docs/target-app-parity.md); the ranked gaps
are in [docs/gaps.md](docs/gaps.md)).

Agent and contributor rules (clean room, the asset policy, no panics in shipped code, quality gates) are in
[`AGENTS.md`](AGENTS.md). Every bundled asset is listed with its licence in [`ASSETS.md`](ASSETS.md).

## Built on VectorCraft

DRAWCraft would not exist without [VectorCraft](https://github.com/storytold/vectorcraft) and the
[ArtCraft](https://getartcraft.com/) team's other Crafting Apps, whose engine, renderer, file formats and
interface it inherits. DRAWCraft is pinned to a VectorCraft release and moves to each new release on purpose
([`UPSTREAM.md`](UPSTREAM.md) says which and how). Features that aren't specific to DRAWCraft are written so they
can be offered to VectorCraft. If you want the illustration app itself, use VectorCraft.

## License and credits

DRAWCraft, like VectorCraft, is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your
option. Copyright (c) 2026 ArtCraft Team and the VectorCraft contributors, and Design Engineering Ventures
{D.E.V.} and the DRAWCraft contributors. Required notices are in [NOTICE](NOTICE).

DRAWCraft is made by [Design Engineering Ventures {D.E.V.}](https://draftcraft.dev), founded by SkryxDev
([SkryxDev.com](https://skryxdev.com)) and WithShalom Studios.

Bundled fonts, icons, images and other assets keep their own open licenses; each one is listed with its author,
source and license in [ASSETS.md](ASSETS.md). The DRAWCraft™ logo and app icon are the exception: they are
D.E.V. trademarks under [their brand terms](assets/app-icon/LICENSE.txt), made by WithShalom Studios, and not
covered by the code licence.

The app icon (an engraved knight's helm on DRAWCraft blue, `#2d5c9e`) and the DRAWCraft logo are original artwork
for DRAWCraft, generated in code by [`packaging/knight-icon.mjs`](packaging/knight-icon.mjs) and
[`packaging/drawcraft-logo.mjs`](packaging/drawcraft-logo.mjs); the icon's palette and files are in
[`assets/app-icon/`](assets/app-icon/README.md).

The ArtCraft name, wordmark and logos are trademarks of the ArtCraft Team. Under
[`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt), forks must remove them, so DRAWCraft carries none
of them (only that licence text is kept, for reference).
