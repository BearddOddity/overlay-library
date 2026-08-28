# Overlay Library

Browse every browser-source overlay you have — built-in widgets and your own —
and copy its URL into OBS or Meld in one click.

Standalone Tauri v2 + React app — also vendored into
[StreamerSuite](https://github.com/BearddOddity/StreamerSuite) as one of its
launcher tools (see StreamerSuite's `VENDORING.md`).

Building and editing overlays lives in a separate sibling app,
[Overlay Editor](https://github.com/BearddOddity/overlay-editor) — this repo
split off the Maker/Canvas screens there once they grew well past "a couple of
buttons in a list screen." Overlay Library is the browse-and-copy tool.

## What it does

- **Lists every overlay in one place**, split into built-in widgets and the
  custom ones you've added or built.
- **Shows a live thumbnail of each**, rendered in a scaled-down iframe against
  a checkerboard so you can see the transparency, rather than a static
  screenshot that drifts out of date.
- **Copies the browser-source URL** to your clipboard with one button, ready to
  paste into an OBS or Meld Browser Source.
- **Adds your own files** — any HTML, image, or text file you point it at is
  copied into the app's overlay folder and served on the same local URL
  scheme.
- **Sends a test alert** to the alerts overlay, so you can check placement and
  styling without waiting for a real follow.
- **Marks editable overlays.** Anything built in Overlay Editor is badged as a
  Widget or a Canvas so you know it can be opened and changed there.

Overlays are served from a local HTTP server with a per-install random token in
the URL path (stored in `overlay_token.txt` in the app's data directory), so
the URL isn't guessable by anything else on your machine.

## Requirements

- [Node.js](https://nodejs.org) 20 or newer and the
  [Rust toolchain](https://rustup.rs), plus your platform's
  [Tauri v2 system dependencies](https://v2.tauri.app/start/prerequisites/).
- Streaming software with a browser source — OBS Studio or Meld Studio.

Developed and tested on Windows 10/11. macOS and Linux builds should work —
Tauri supports both — but aren't regularly exercised.

## Running it

```sh
npm install
npm run tauri dev
```

`npm run tauri build` produces a release build.

## Project layout

| Path | What's in it |
|---|---|
| `src/App.tsx` | The built-in and custom overlay lists, previews, and copy buttons |
| `src/useOverlays.ts` | Overlay listing, URL building, clipboard, add and remove |
| `src/useLiveSources.ts` | The live data keys overlays can bind to |
| `src-tauri/src/overlay_manager.rs` | Overlay storage, the template and canvas renderers, and the generated overlay HTML |
| `src-tauri/src/local_server.rs` | The standalone local server: `/custom-overlay/{token}/{file}` and the `/data-ws` live-data socket |
| `src/design-system/` | Shared UI kit, vendored from StreamerSuite (see below) |

## Branches

**Hard rule: `main` is the standalone product and the only branch anyone builds or ships from — the StreamerSuite integration must never be merged into or otherwise land on `main`.**

- `main` — the standalone app. Build and run it independently, as above.
- `streamersuite-integration` — the StreamerSuite-adapted version. Where this
  standalone build runs its own lightweight overlay server, the integration
  branch uses StreamerSuite's shared `server.rs` custom-overlay routes instead.
  Not independently buildable; it's the staging copy for what's vendored into
  StreamerSuite's `src/apps/overlay-library/`.

`src/design-system/` is vendored from StreamerSuite's own
`src/design-system/` (the shared UI kit used by StreamerSuite's
launcher-native tools). Keep it in sync manually when StreamerSuite's design
system changes.

## Known issue: the standalone overlay URLs point at the wrong port

The standalone server binds port **61850**
(`local_server.rs`, `OVERLAY_SERVER_PORT`), but the frontend builds overlay
URLs against **53735** (`src/useOverlays.ts`, `SERVER`) — StatusForge's shared
widget server, which is what the StreamerSuite-integrated build talks to.

In a standalone build with no StatusForge or StreamerSuite running, the copied
URLs therefore point at a port with nothing listening, and the previews stay
blank. Until that's reconciled, either run the app alongside StreamerSuite, or
change `SERVER` in `src/useOverlays.ts` to `http://127.0.0.1:61850` for a
standalone build.

## Limitations

- **No built-in overlays ship with the standalone build.** The `widgets/`
  directory of built-in overlays lives in StreamerSuite; standalone, only
  overlays you add or build yourself appear.
- Live-data binding needs a source publishing values — Stream Timer, Alerts &
  Events, and StatusForge all do, when they're running.
- Adding an overlay **copies** the file rather than linking it, so later edits
  to the original aren't picked up — re-add it, or edit it in Overlay Editor.
  Removing an overlay deletes that copy (and its settings sidecar), never your
  original.
