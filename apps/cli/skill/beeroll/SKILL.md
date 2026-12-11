---
name: beeroll
description: >-
  Use the beeroll command tool whenever the person mentions BeeRoll Screen Recorder, their screen
  recordings, a test recording, how their microphone or voice sounds, which microphone or screen
  BeeRoll can see, exporting a recording to MP4, or taking a screenshot. BeeRoll works only on this
  computer: no account, no upload, no sharing link. Always ask the person before starting or
  stopping a recording.
license: AGPL-3.0-only
metadata:
  version: "1.0.0"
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
