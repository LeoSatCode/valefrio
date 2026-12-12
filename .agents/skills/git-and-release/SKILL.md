---
name: git-and-release
description: Valefrio version control and release hygiene - when and how to commit, commit message style, LF line endings via .gitattributes, what is gitignored, where shared skills live, and the .releaseignore rule for player builds. Use before any commit, push, packaging or Steam build work.
---

# Git and release for Valefrio

## Repository
- Remote `origin`: https://github.com/LeoSatCode/valefrio, branch `main`. Two people push to it: Leonardo (with Claude Code) and Matheus (with Antigravity).
- **Before starting work, run `git fetch` and check `git log main..origin/main`.** Bring in the other person's commits (`git merge --ff-only origin/main` when possible) before editing, so nobody works on a stale copy.
- Never force-push, rebase or reset `main`. Never create a new remote, key or token unless the user asks.
- **Commit or push only when the user explicitly asks.** First run `git status` and `git log --oneline -5`, and do not sweep someone else's unfinished work into your commit without saying so.
- **Commit messages:** English, imperative subject under about 70 characters, a blank line, a short body explaining what and why, and the attribution trailer the session tells you to use.
- Stage files by name when only some changes belong to the commit.

## Art sources
- Every file a build script needs must be inside the repository. Textures go **next to their FBX** with the same file name the FBX references (for example `assets/weapons/GreatSword.png`). Blender's FBX importer falls back to the FBX folder when the absolute path stored in the file does not exist.
- Commit regenerated `.glb` files together with the source change that produced them.
- **Source `.blend` files made by the user** are copied into `Models/<name>/` (tracked, never shipped) with their textures, and scripts work on the copy. `Models/the_thing/the_thing_rigged.blend` is the rigged and animated working file: commit it whenever the animation script changed it, together with the exported GLB.
- Skills are part of the work: when a feature adds or changes know-how, the skill update goes in the same commit (see `add-mechanic`, "keep the skills current").
- **Downloaded asset packs** (sound packs, texture packs): keep the whole pack and its `.zip` in `tools/.cache/` (ignored), never in `assets/`, which ships whole to players. Copy only the files actually used into `assets/`, with descriptive names, add the pack's license file next to them (`assets/audio/KENNEY_*_LICENSE.txt`) and list each file with its original name in `CREDITS.md`.
- Generated assets (`tools/build_sounds.py`) are committed like regenerated `.glb` files: the output together with the script change.

## Line endings
- `.gitattributes` sets `* text=auto eol=lf` and marks binaries (`*.png`, `*.glb`, `*.fbx`, `*.blend`, `*.wav`, `*.ogg`, `*.ttf`, `*.webp`).
- This machine's Git has `core.autocrlf` on, so "LF will be replaced by CRLF" warnings are expected and harmless.

## What stays out of git (`.gitignore`)
- `/target`, `*.blend1`, `Models/**/*.fbm/`, `tools/.cache/`, `screenshots/`, `__pycache__/`.
- `.claude/` and everything in `.agents/` except `rules/` and `skills/`: local agent settings.
- **Shared skills live in `.agents/skills/<name>/SKILL.md` and are tracked**, so every agent (Antigravity, Claude Code and others) sees the same know-how. Do not keep private copies elsewhere: they drift.
- `AGENTS.md` and `.agents/rules/valefrio.md` **are** tracked: they are the shared handoff for other agents. Keep them in sync when workflows or decisions change.

## Player builds (`.releaseignore`)
- A player build ships only the `valefrio` executable, `assets/` (minus internal files), `CREDITS.md` and `THIRD_PARTY_LICENSES.txt`.
- **Never ship:** `.claude/`, `.agents/`, `CLAUDE.md`, `AGENTS.md`, `GEMINI.md`, `README.md`, `docs/`, `tools/`, `Models/`, source or `target/` internals.
- Any packaging script must read `.releaseignore` and **fail** if a matching path reaches the output.
- **Player data is not part of a build:** the saved volumes live in `%APPDATA%\Valefrio\audio.cfg`, written by the game itself. Never ship a default `audio.cfg`, and never commit one: without the file, every level starts at 100%.
- Before a Steam release: credits and third-party licenses (port `tools/build_licenses.py` from Vat 4), Mixamo animations never as loose files, and the Steam AI-content disclosure.
