# BeeRoll Screen Recorder - notice of modification

BeeRoll Screen Recorder is a modified version of **Cap** by Cap Software, Inc.

- Original project: https://github.com/CapSoftware/Cap
- Base commit: 2d1ea51b096e903298a41b3ba085635b5dd557bd
- Modified: 2026-12-03 by Amplif-AI Your Business
- Source code of this modified version: it comes with the download, as a zip file
  beside the installer (`BeeRoll-Screen-Recorder-source.zip`). If you pass the
  installer on, pass that zip on with it.

BeeRoll Screen Recorder is not made, endorsed or supported by Cap Software, Inc.

## Changes (2026-12-03)

Changes are to the desktop app (`apps/desktop-gpui`) and a few shared crates.

- Local-only: no sign-in, accounts, plans, pricing links or license server. Stored
  server URLs, sessions and plans are ignored.
- Removed from the interface: Instant mode, share links and uploads, upload
  integrations, Notes / Meetings, the Library window, the CLI, License, Feedback
  and Changelog settings pages, the Help menu, and links to cap.so.
- No update checks or update installs. No telemetry and no log or feedback uploads.
- Renamed to BeeRoll Screen Recorder, with the identifier
  `com.amplifaiyourbusiness.beerollscreenrecorder`, a separate app data folder and
  new icons.
- No built-in Dictionary word. Wording that named Cap, macOS items on Windows, or
  meeting notes was changed. The About text names this version's source zip.
- `CAP_GPUI_MUTE_AUDIO=1` also silences the app's own start and stop sounds.
- Windows opens no console window.
- Removed because no right to pass them on came with the source: the Apple macOS
  wallpapers, the 10 bundled music tracks (and their 4 copies under `apps/cli`)
  and the welcome music. On Windows the MacBook notch options and the macOS cursor
  styles are hidden.
- A small Windows installer was added
  (`apps/desktop-gpui/packaging/windows/beeroll-setup.cs`, built by
  `scripts/build-beeroll-windows.py`). Updater, deep-link scheme, CLI sidecar and
  Cap-specific installer hooks are removed.

Much of the code behind removed features is still in the source, but is no longer
reachable from the interface.

## License

BeeRoll Screen Recorder stays under the licenses of the original project: the GNU
Affero General Public License v3.0 (AGPLv3), with the exceptions listed in
`LICENSE`. `LICENSE` and the `licenses` folders are unchanged. Copyright (c)
2023-present Cap Software, Inc. and its contributors for the original work. There
is no warranty.

## Third-party notices

Third-party parts keep their own licenses. In the installed app their texts are in
the `licenses` folder.

| Part | License | Text and source |
|---|---|---|
| FFmpeg libraries, gyan.dev `7.1-full_build-shared` | GPL v3 | `licenses/ffmpeg/`. Source of FFmpeg 7.1, x264 and x265 is in the source zip under `third-party-source/ffmpeg/`, with `SOURCES.txt` listing every other library and version in that build. Build notes: https://www.gyan.dev/ffmpeg/builds/ |
| Camera (`cap-camera*`) and screen (`scap-*`) crates | MIT | `licenses/LICENSE-MIT` |
| Microsoft ONNX Runtime 1.24.4, DirectML build (Windows) | MIT, with its own third-party list | `licenses/onnxruntime/` |
| Microsoft DirectML 1.15.4 (`DirectML.dll`) | Microsoft software license terms (redistributable) | `licenses/directml/` |
| MODNet person outline model (camera blur on Windows) | Apache-2.0 | `licenses/modnet/`, https://github.com/ZHKKKe/MODNet |
| Microsoft DirectX Shader Compiler | LLVM and Microsoft terms | `licenses/dxc/` |
| Microsoft Visual C++ runtime files | Microsoft redistributable terms | https://visualstudio.microsoft.com/license-terms/ |
| Nemotron diarization, WeSpeaker (model notices) | see folder | `licenses/nemotron-3-diarization/`, `licenses/wespeaker-campplus/` |
| Rust libraries | each owner's license | `licenses/rust/THIRD-PARTY-RUST-NOTICES.txt` |
| GPUI (patched Zed code, including its GPL parts), gifski, imagequant | Apache-2.0, GPL v3, AGPL v3 | in the source zip under `third-party-source/` |
| Fonts Geist and Source Serif 4 | SIL Open Font License 1.1 | the license is embedded in each font |
| Background pictures (blue, cities, dark, orange, purple), app sounds, icons | no separate credit in the original project; covered by its `LICENSE` line for all other content | as shipped by the original project |
| macOS-style cursor drawings in `crates/cursor-info/assets/mac` | no separate credit in the original project | still in the source; not offered in the Windows interface |
