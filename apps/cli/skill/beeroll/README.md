# BeeRoll skill for Claude

**Version:** 1.1.0
**Updated:** 2026-12-11
**Built from:** Cap CLI skill (`cap`, in `apps/cli/skill/cap` of the Cap source), 2026-12-11. That skill is still its own separate skill.

Teaches Claude to use the `beeroll` command tool that comes with BeeRoll Screen Recorder:
find your recordings, check how your microphone sounds, list your microphones and screens,
export to MP4, and edit a recording when you ask in plain words (cuts, zoom, titles, blur,
background, tall video for Shorts). Edits go on a copy, never on your recording. Claude asks you before it starts a recording or takes a screenshot.

## Install

Claude Code installs it for you from the BeeRoll member kit. By hand: copy this `beeroll`
folder into your Claude skills folder (`~/.claude/skills/beeroll`).

## License

AGPL-3.0, the same license as BeeRoll Screen Recorder and Cap. The full text is in the
BeeRoll source (`LICENSE`).
