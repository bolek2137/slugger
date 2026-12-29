# AUDIO-002 — Rewarding Synth Sound Palette

## Goal

Make the game's synthesized audio more pleasant and impactful, with a distinct headshot cue that feels rewarding rather than painful.

## Context

The current sounds are simple oscillator/noise bursts. The headshot is a low descending sawtooth, which can sound harsh and does not provide a strong reward signal. All audio is cosmetic and triggered by server-confirmed events.

## Scope

- Add richer envelopes, filtering, layered harmonics and controlled levels.
- Redesign weapon fire/hit, damage, death, respawn, pickup and headshot sounds.
- Make the headshot a short low impact plus a bright major-chord chime/sparkle.
- Keep the audio cosmetic; no gameplay or protocol changes.
- Update audio tests and docs.

## Non-goals

- External audio assets or streaming music.
- Spatial/3D audio.
- Changing server events, hit detection or combat outcomes.

## Owner

Lead / integration.

## Base commit

`423e6de`. Branch commit `d0b2155`; integrated at merge commit `2ca8f47`; released as 0.35.0 at `10ff411`.

## Worktree / branch

`/home/aiagent/slugger-audio2` / `work/audio-002-rewarding-sound`.

## Dependencies

- AUDIO-001 headshot sound path.
- Existing Web Audio tests.

## Owned files

- `client/src/combat/audio.ts`
- `client/src/combat/audio.test.ts`
- `docs/AUDIO.md` (new)
- `docs/TESTING.md`, `docs/PROJECT_STATUS.md`
- this task file

## Interfaces and assumptions

- `CombatAudio` public API remains unchanged.
- No external assets; sounds are synthesized at runtime.
- Browser autoplay policy still requires a user gesture to unlock audio.

## Acceptance criteria

- [x] Weapon fire/hit sounds have richer, less harsh envelopes and layers.
- [x] Headshot has a distinct low impact and bright major-chord reward cue.
- [x] Damage, death, respawn and pickup sounds are updated.
- [x] Audio tests cover the new headshot layers and all existing sound types.
- [x] Client tests, typecheck, lint, format and `./scripts/check.sh` pass.
- [x] Browser smoke test loads and plays sounds without console errors.

## Testing requirements

- **Functionality to test:** all sound methods; headshot layer/frequency/volume; destroyed behavior; rapid headshots.
- **Test levels:** Vitest unit tests with mocked Web Audio; Playwright browser smoke test.
- **Edge cases:** destroyed context, suspended context, repeated headshots.
- **Exact commands:** `npm --prefix client run test`, `npm --prefix client run typecheck`, `npm --prefix client run lint`, `npm --prefix client run format:check`, `./scripts/check.sh`.
- **Required regressions:** existing audio/HUD tests must remain green.
- **Manual verification:** listen to each cue in a browser and confirm the headshot is distinct and pleasant.

## Documentation requirements

- Document the new sound palette and headshot cue in `docs/AUDIO.md`.
- Update `docs/TESTING.md` and `docs/PROJECT_STATUS.md`.

## Expected completion report

Use `docs/AGENT_WORKFLOW.md` format with branch/worktree/base/final commits, exact commands/results and limitations.