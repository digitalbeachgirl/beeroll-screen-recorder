---
name: beeroll
description: >-
  Use the beeroll command tool whenever the person mentions BeeRoll Screen Recorder, their screen
  recordings, a test recording, how their microphone or voice sounds, which microphone or screen
  BeeRoll can see, exporting a recording to MP4, taking a screenshot, or editing a recording:
  cut the start, end or middle, zoom in, add a title or text, blur something private, change the
  background, make it tall for Shorts, hide the camera. Edits go on a copy. BeeRoll works only on
  this computer: no account, no upload, no sharing link. Always ask the person before starting or
  stopping a recording.
license: AGPL-3.0-only
metadata:
  version: "1.1.0"
  updated: "2026-12-11"
  based_on: "cap (Cap CLI skill, apps/cli/skill/cap in the Cap source, AGPL-3.0), built from it 2026-12-11, the original stays live"
---

# BeeRoll Screen Recorder: the beeroll command tool

BeeRoll Screen Recorder installs a small command tool named `beeroll` beside the app. Use it
instead of clicking through the app or guessing where files are. Everything stays on this
computer. There is no account, upload or sharing link. If a command answers "BeeRoll works only
on your computer", that feature does not exist in BeeRoll: say so plainly and do not look for a
sign-in page.

## Where the tool is

| Computer | Path |
|---|---|
| Windows | `%LOCALAPPDATA%\Programs\BeeRoll Screen Recorder\beeroll.exe` |
| Mac | `/Applications/BeeRoll Screen Recorder.app/Contents/MacOS/beeroll` |

It is not on the PATH. Call it by its full path, in quotes (the folder name has spaces).
In PowerShell: `& "$env:LOCALAPPDATA\Programs\BeeRoll Screen Recorder\beeroll.exe" --version`.
If the file is missing, BeeRoll is not installed or is an older version: help the person
install the newest BeeRoll first.

Add `--json` to any command for output you can read. Read `beeroll guide --json` once if you
need the full list of commands and fields. Do not guess fields.

## What you can do without asking

| Task | Command |
|---|---|
| List recordings, newest first | `beeroll recordings list --json` |
| List microphones | `beeroll targets mics --json` |
| List screens, windows, cameras | `beeroll targets screens --json` (also `windows`, `cameras`) |
| Check a recording is complete | `beeroll project validate "<path>.cap" --json` |
| Export a recording to MP4 | `beeroll export "<path>.cap" -o "<file>.mp4" --json` |
| Check readiness | `beeroll doctor --json` |

A recording is a folder that ends in `.cap`. Use the `path` from `recordings list`.

## Check how a recording sounds

The person often asks "how does my voice sound?" after a test recording.

1. Find the newest recording: `beeroll recordings list --json`, take the first one. Tell the
   person its name and time so they know you picked the right one.
2. Save its microphone track as a WAV file in a temporary folder:
   `beeroll export "<path>.cap" --tracks microphone -o "<temp folder>" --json`
   This writes `Microphone.wav` in that folder. (It may print many progress lines. Wait for it.)
3. Measure it with the script in this skill's `scripts` folder:
   - Windows: `powershell -ExecutionPolicy Bypass -File "<skill folder>\scripts\wav_level.ps1" "<temp folder>\Microphone.wav"`
   - Mac: `python3 "<skill folder>/scripts/wav_level.py" "<temp folder>/Microphone.wav"`
   It prints the length, the peak level and the average level in dBFS (0 is the loudest possible).
4. Explain it in plain words:

| Peak level | What it means | What to tell them |
|---|---|---|
| -1 dBFS or higher | Too loud, the voice may crackle | Move the microphone input volume down a little, record again |
| -12 to -1 dBFS | Good | Their level is fine |
| -20 to -12 dBFS | A bit quiet | Fine to use. BeeRoll's Studio Sound can lift it. Or move input volume up a little |
| below -20 dBFS | Too quiet | Move the input volume up, or move closer to the mic, record again |
| no sound (-inf) | Nothing was recorded | Check the right microphone was picked in BeeRoll (`targets mics`) |

The numbers measure level only. You cannot hear the recording. Ask the person to play it and
tell you if they hear crackle, echo or hum. On Windows the input volume is in Settings, System,
Sound, Input. On a Mac it is System Settings, Sound, Input.

## Edit a recording

The person can ask in plain words: "cut the first 3 seconds", "zoom in at 0:05", "add a title",
"blur my email", "make the background purple", "make it tall for Shorts". You make the change
with BeeRoll's own editor settings, then export a new MP4. Use the Bash tool for these steps
(Claude Code has Bash on Windows and Mac). Below, `$B` is the tool path from the table above.

**Always work on a copy.** Never change the person's recording itself unless they say so in
this chat. Never write over an MP4 that already exists without asking.

1. **Pick the recording.** `"$B" recordings list --json`. The list is newest first, and a copy
   you made earlier also counts as new: skip names that end in "edited by Claude" unless the
   person means one of them. Tell the person the name and time you picked.
2. **Make the copy** next to it, then give the copy its own name:
   `cp -R "<path>.cap" "<path> edited by Claude.cap"`
   In the copy, open `recording-meta.json` and change `pretty_name` to the old name plus
   ` edited by Claude` (use your file edit tool). Without this the copy shows the same name as
   the original in BeeRoll's list.
3. **Read the settings** into a file: `"$B" project config get "<copy>.cap" --json > cfg.json`
4. **Change only what was asked** in `cfg.json` (fields in the table below). Keep every other
   field as it is.
5. **Save the whole file back:** `"$B" project config set "<copy>.cap" --settings-json "$(cat cfg.json)"`
   `set` replaces ALL settings. A field you leave out goes back to its default. So always
   get, change, then set the full file. Never build the JSON from scratch.
6. **Check it saved:** run step 3 again and look for your change.
7. **Export:** `"$B" export "<copy>.cap" -o "<new file>.mp4" --json` (it prints many progress
   lines, wait for the end). Then tell the person where the MP4 is and what you changed. If
   `ffmpeg` is on the computer, pull one frame
   (`ffmpeg -ss <seconds> -i "<new file>.mp4" -frames:v 1 frame.png`) and look at it before you
   say it worked. If not, ask the person to watch it.

**Times.** In `timeline.segments`, `start` and `end` are seconds of the ORIGINAL recording.
Zoom, text and blur times are seconds of the FINISHED video (after cuts).

| They ask | Change in `cfg.json` |
|---|---|
| Cut the start | `timeline.segments[0].start` = seconds to skip |
| Cut the end | last segment's `end` = its `end` minus the seconds to drop |
| Cut out a middle part (6 s to 8 s) | Split the one segment into two copies of it: first `start` 0 `end` 6, second `start` 8 `end` (old end). Keep every other field in each |
| Zoom in | Add to `timeline.zoomSegments`: `{"start":4,"end":8,"amount":2,"mode":{"manual":{"x":0.5,"y":0.5}}}`. `amount` 1.5 to 3. `x`,`y` from 0 to 1 (0,0 = top left) |
| Title or text on screen | Add to `timeline.textSegments`: `{"start":0,"end":3,"content":"My title","center":{"x":0.5,"y":0.12},"size":{"x":0.6,"y":0.12},"fontSize":56,"color":"#ffffff","backgroundColor":"#000000"}` |
| Blur something private | Add to `timeline.maskSegments`: `{"start":2,"end":5,"track":0,"enabled":true,"maskType":"sensitive","center":{"x":0.3,"y":0.5},"size":{"x":0.35,"y":0.35},"feather":0.1,"opacity":1,"pixelation":1016,"darkness":0.5,"fadeDuration":0,"keyframes":{"position":[],"size":[],"intensity":[]}}`. `center` and `size` are parts of the screen from 0 to 1 |
| Plain color background | `background.source` = `{"type":"color","value":[30,90,220],"alpha":255}` (red, green, blue, 0 to 255) |
| Gradient background | `background.source` = `{"type":"gradient","from":[255,190,40],"to":[120,40,160],"angle":135}` |
| BeeRoll wallpaper | `background.source` = `{"type":"wallpaper","path":"<full path to a .jpg>"}`. Windows: the wallpapers are in `%LOCALAPPDATA%\Programs\BeeRoll Screen Recorder\assets\backgrounds\` (blue, cities, dark, orange, purple). Mac: NOT TESTED, look inside the app under `Contents/Resources` |
| More space, round corners, shadow | `background.padding` (0 to 40), `background.rounding` (0 to 100), `background.shadow` (0 to 100) |
| Tall video for Shorts or Reels | `aspectRatio` = `"vertical"` (9:16). The other values `"square"`, `"wide"` (16:9), `"classic"`, `"tall"` are NOT TESTED: check the exported size before you say it worked |
| Hide the camera bubble | `camera.hide` = `true` |

Captions: this tool does not make them. Tell the person to use the captions part of BeeRoll's
own editor. For anything not in this table, read the field names in `cfg.json` first; never
guess a field.

## Ask first, every time

Never start, stop or take anything with the screen or microphone unless the person asked for it
in this chat, for this time. Before you run any of these, say what it will do and wait for a yes:

- `beeroll record start ...` (records the screen and, with `--mic`, their microphone)
- `beeroll record stop ...`
- `beeroll screenshot ...` (a picture of their screen can show private things)

Recording needs a target: `--screen <id>` or `--window <id>` from `beeroll targets`. Prefer that
the person records with the BeeRoll app itself. It is easier, and they see what is recorded.

## Not in BeeRoll

Upload, share links, library, analytics, accounts and the MCP server are Cap online features.
BeeRoll turned them off. Never send the person to cap.so.
