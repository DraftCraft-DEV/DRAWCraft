# Upstream and pins

DRAWCraft is VectorCraft ([storytold/vectorcraft](https://github.com/storytold/vectorcraft), MIT OR Apache-2.0)
plus DRAWCraft's own commits. It follows VectorCraft's **releases**, not its `main`, and moves to a new one on
purpose.

## Pins

| What | Pinned at | Since |
|---|---|---|
| VectorCraft | tag **`v0.27.0`** (`afcec8a033`), released 2026-12-21 | 2026-12-28 |
| `craft-cdr` (`.cdr` / `.cmx` reading) | [storytold/craft-libs](https://github.com/storytold/craft-libs) **`98f178f25fc331ed06c91f17f8c5dab3624b22d8`** | 2026-12-28 |

The `upstream-pin` branch always points at the pinned VectorCraft tag; `main` is `upstream-pin` plus DRAWCraft's
commits, joined to the October 2026 DRAWCraft history (see Remotes and history).

### `craft-cdr`, pinned on its own

`.cdr` support comes from `craft-cdr` in upstream craft-libs, held at its own `rev` on its own line in
`Cargo.toml`, separate from the craft-libs `rev` VectorCraft pins for its other crates (owner, 2026-12-28).
DraftCraft uses the same `rev`, so both apps read `.cdr` files alike. It is not vendored or forked.

- Today it is the same commit VectorCraft v0.27.0 builds with, so it is the tested one.
- Move it only in its own PR: read craft-libs' log for `crates/cdr` and `crates/codepage` between the two
  revs, run the `.cdr` tests (`cargo nextest run -p vectorcraft-engine cdr cmx`), and change the `rev` in
  DRAWCraft and DraftCraft together.
- `craft-cdr` is built from public format descriptions (Kaitai Struct `coreldraw_cdr.ksy`, MIT; PKWARE's
  APPNOTE; RFC 1951; the `file` magic database; PRONOM), each record layout's source recorded in its
  `PROVENANCE.md`. No libcdr or other GPL/LGPL/MPL code.
- This is a deliberate exception to `AGENTS.md` rule 10 (all craft-libs crates at one `rev`): the revs are
  equal today and may differ after a VectorCraft release moves the shared one.

### DXF and DWG: moving to DraftCraft's codecs

The owner decided (2026-12-28) that DRAWCraft reads and writes DXF and DWG with DraftCraft's own
codecs (DraftCraft-DEV/DraftCraft: `draftcraft-dxf`, `draftcraft-dwg`), not upstream's `craft-dxf` and
`craft-dwg`. Until that lands, `crates/cad` still uses upstream's two crates at the craft-libs rev above.

The move is its own pull request, for two reasons:

- `crates/cad` reads drawings through `craft_dxf::model` and writes them through `craft_dxf::drawing`.
  DraftCraft's model-level DXF lives in `draftcraft-io`, which depends on DraftCraft's document model.
- DraftCraft is first to expose a crate free of DraftCraft's document, render and egui crates. It would
  hold the DXF model and writer and the DWG to DXF bridge.

DRAWCraft then pins that crate by DraftCraft rev on its own line, as with `craft-cdr`, and replaces the
adapter in `crates/cad`.

## Names and the native format

These are the owner's decisions of 2026-12-29.

- **`.drawcraft` is DRAWCraft's native format.** New files save as `.drawcraft`, and DRAWCraft keeps reading and writing `.vectorcraft` files.
- **Renaming happens in two stages.**
  1. While DRAWCraft is being built, rename what people and the operating system see: the programs, app id, settings folder, installers, and the `VECTORCRAFT_` environment variables. The old variable names still work, except the five that would point DRAWCraft at VectorCraft's settings or control channel (`CONFIG_DIR`, `NO_PREFS`, `CONTROL_PORT`, `CONTROL_TOKEN`, `CONTROL_TOKEN_FILE`; see `docs/development.md`).
  2. Before DRAWCraft goes public, take one last update from upstream. Then rename the packages, crates, folders and types from `vectorcraft-*` to `drawcraft-*`.

  After the second stage, upstream releases are ported by hand rather than merged.
- **What is never renamed:**
  - the pinned `craft-*` libraries, `craft-vectorcraft-format` among them;
  - the interchange names VectorCraft reads: the `.vectorcraft` extension, the `format` header, `application/x-vectorcraft`, and the `vectorcraft://` agent addresses;
  - credit lines naming VectorCraft.

## Identities

The operating system knows DRAWCraft by these values. Once a release has shipped with them they never change: a
new UpgradeCode or component GUID would make Windows install a second DRAWCraft beside the first instead of
upgrading it, and a new app id or settings folder would lose every user's settings.

| What | Value |
|---|---|
| App id, settings folder, Flatpak and macOS bundle id | `dev.draftcraft.drawcraft` |
| MSI UpgradeCode | `84869A72-13FA-42F3-943D-CA7A366240A5` |
| MSI component GUIDs | `0032FC28-D1A2-4342-9793-7491839CAF53`, `66582BF3-9031-4683-9D67-060FE29E5453` |
| Thumbnail handler CLSID | `{AC2FB68E-251A-43C6-A757-C4E37C49843A}` |
| Registry key | `Software\DRAWCraft` |
| Reserved for the `DRAWCraft.Document` and `DRAWCraft.Template` ProgIDs and their components | `0EA3B685-DC23-44A8-9B11-44AAFB24C753`, `A41122CB-FD98-48FF-93F3-FA59DCE910F4`, `7AE9F8C3-CE2E-4349-90EA-2636897E2B8A` |

The reserved GUIDs are not used yet; take them, in that order, when DRAWCraft registers its file types, and
never make new ones for that. [`packaging/dev-family.json`](packaging/dev-family.json) lists these values with
those of the other DEV apps and of VectorCraft, which DRAWCraft must never use; its tests (`cargo test -p xtask
packaging`) check the installers against it, and `cargo xtask family` compares it with the sibling repositories'
copies.

### Known overlaps with VectorCraft

These are shared with VectorCraft, or left open, because the fix is not DRAWCraft's to make alone:

- **`.drawcraft` thumbnails on Windows.** Windows keeps one thumbnail handler per extension, and VectorCraft
  v0.27.0 registers one for `.drawcraft` too: whichever app was installed last shows those thumbnails.
- **The updater's folder on macOS.** The pinned craft-update keeps its records and downloads in a folder named
  after the app (`~/Library/Application Support/DRAWCraft`). On a case-insensitive volume that is VectorCraft's
  legacy `DrawCraft` settings folder, which VectorCraft v0.27.0 still reads `ui.json` from. DRAWCraft's updater
  writes no `ui.json` there, so nothing is read by the wrong app today. It needs a folder-name override in
  craft-update's `App`, so the updater can use `dev.draftcraft.drawcraft` as the settings do.
- **In-place updates of an installed (MSI) copy.** The pinned craft-update recognises an app's uninstall entry
  only under upstream's publisher, and DRAWCraft's package names Design Engineering Ventures. Until the
  craft-libs pin compares the publisher with the app's developer, an MSI copy is offered the release page
  (Download) instead of Update and Restart (`msi_update_needs_download` in `crates/ui-egui/src/lib.rs`, which
  turns itself off once craft-update finds the entry).

## Remotes and history

| Remote | Repository | Push |
|---|---|---|
| `origin` | [DraftCraft-DEV/DRAWCraft](https://github.com/DraftCraft-DEV/DRAWCraft): DRAWCraft itself | pull requests into `main` |
| `upstream` | [storytold/vectorcraft](https://github.com/storytold/vectorcraft): VectorCraft | never (`no-push`) |
| `staging` | [DraftCraft-DEV/DRAWCraft-staging](https://github.com/DraftCraft-DEV/DRAWCraft-staging): where the v0.27.0 restart was first pushed | not used |

```sh
git remote add upstream https://github.com/storytold/vectorcraft
git remote set-url --push upstream no-push    # never push to upstream
git config remote.upstream.tagOpt --no-tags   # upstream's v* tags would clash with DRAWCraft's
```

`DraftCraft-DEV/DRAWCraft` is WithShalom Studios' DRAWCraft repository (created 28 October 2026,
formerly `withshalom/drawcraft`), moved into DraftCraft-DEV with its history. That history is the
record of the name's first use. Two tags mark it:

- `withshalom-first-use-2026-10-29`: commit `ad599fce7e`, the first use of the name, logo and icon;
- `withshalom-drawcraft-2026-10`: the October work's last commit.

On 29 December 2026 DRAWCraft restarted from VectorCraft v0.27.0. `main` joins the two histories with
an `ours` merge (`d23923b627`): its files are exactly v0.27.0's, and the October history stays reachable
under it. Nothing was force-pushed.

## Moving to a new VectorCraft release

Only stable tags (`vX.Y.Z`), never nightlies. Each release is **merged** into `main` through a pull request,
never rebased. The 29 December 2026 restart from v0.27.0 was DRAWCraft's one and only rebase. From then on,
`main` is public and holds the record of the name's first use, so its history is never rewritten and never
force-pushed.

```sh
git fetch upstream --tags
git switch -c upstream/vNEW origin/main
git merge --no-ff vNEW -m "Merge VectorCraft vNEW"
# resolve; keep the craft-cdr line's rev as it is in this file
```

Then run the checks in `AGENTS.md` (a moderate `-j`, such as 2 or 3: an all-core build ran out of memory
here), update the table above, and open a PR into `main`. Merge it with a merge commit, not a squash or a
rebase, so the release's own commits stay in `main`'s history. After it merges, move `upstream-pin` to the
tag and push it (a fast-forward):

```sh
git push origin vNEW^{commit}:refs/heads/upstream-pin
```

DRAWCraft's own changes are always `git diff upstream-pin main`, and its own commits
`git log --no-merges upstream-pin..main`.

## Keeping upstream merges easy


- Until the full renaming stage (see Names and the native format), don't rename `vectorcraft-*` crates or
  modules. Names users and the operating system see are renamed in the first stage.
- Don't edit upstream's English strings or translation catalogs: the product name is swapped at lookup
  (`vectorcraft_ui_egui::i18n::brand`).
- Never bump the native format's `VERSION`: VectorCraft would refuse our files. DRAWCraft's additions are
  optional document fields.
- Put new work in new crates and files beside upstream's.
