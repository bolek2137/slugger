# AUDIO-001 — Headshot Bone-Crunch Sound

## Goal

Add a bone-crunching sound effect played on the client when the server confirms a headshot hit via `DamageEvent.hit_location = Head`. The sound is purely cosmetic; the server decides all authoritative outcomes. The client plays the sound only when it receives an authoritative DamageEvent with hit_location = Head.

## Context

Binding contracts: `client/src/game/contract.ts` (PROTOCOL_VERSION=2, DamageEvent with hit_location), `server/src/game_contract.rs` (DamageEvent with hit_location), `docs/GAME_RULES.md`, `docs/ARCHITECTURE.md`, ADR-0002 (server-authoritative).

Existing on `main`:
- `client/src/combat/audio.ts` — combat audio (oscillator/noise-based synthesis, no external assets)
- `client/src/combat/audio.test.ts` — audio tests
- `client/src/combat/ui.ts` — combat UI
- `client/src/combat/hud.ts` — HUD

Gap to fill:
- Headshot detection: client listens for DamageEvent with hit_location = Head
- Bone-crunch sound synthesis: Web Audio API oscillator + noise burst for bone-crunch effect
- Sound plays only on server-confirmed headshots (never client-predicted)

## Scope

- Headshot sound detection from DamageEvent.hit_location = Head in combat network message handling
- Bone-crunch sound synthesis (Web Audio API: oscillator + noise burst, no external assets)
- Sound plays through existing audio context infrastructure
- Configurable volume, pitch variation for bone-crunch effect
- Integration with existing combat audio system in `client/src/combat/audio.ts`
- Sound is cosmetic only; server decides all outcomes

## Non-goals

- External audio assets (all synthesis via Web Audio API)
- Body hit sounds (separate task if needed)
- 3D spatial audio
- Client-side headshot prediction

## Owner

Client agent (TypeScript browser audio)

## Base commit

`main` commit `4e6a098`

## Worktree / branch

`/home/aiagent/slugger-audio` / `work/client-003-audio`

## Dependencies

- `main` at `4e6a098` (COMBAT-001, WEAPON-001, WEAPON-002, NETWORK-002, CLIENT-002 all merged)
- CHARACTER-001 (provides head hitbox definitions)
- PROJECTILE-001 (adds hit_location field to DamageEvent)
- NETWORK-002 (DamageEvent delivered over network)
- CLIENT-002 (existing combat audio infrastructure)

## Owned files

Client:
- `client/src/combat/audio.ts` (add bone-crunch sound synthesis + headshot trigger)
- `client/src/combat/audio.test.ts` (add headshot sound tests)
- `client/src/network/combat.ts` (route DamageEvent hit_location = Head to audio system, if not already handled by CLIENT-002)

Do not edit:
- `server/` (server is authoritative; no server changes needed for audio)
- `client/src/network/socket.ts` (transport owned by NETWORK-002/CLIENT-002)
- `server/src/voice_chat.rs` (voice chat, separate concern)

## Interfaces and assumptions

- `DamageEvent` includes `hit_location` field (`Head` | `Body`) from PROJECTILE-001
- Client receives DamageEvent over WebSocket via NETWORK-002 combat message handling
- Client plays bone-crunch sound only when hit_location = Head
- Sound is cosmetic; server decides all authoritative outcomes
- Uses existing Web Audio API context from `client/src/combat/audio.ts`
- No external audio assets; all sound synthesized from oscillators and noise

## Acceptance criteria

- [ ] Client detects DamageEvent with hit_location = Head from network messages
- [ ] Bone-crunch sound plays on server-confirmed headshots
- [ ] No sound plays on body hits (hit_location = Body)
- [ ] No sound plays when client predicts headshot but server says body/miss
- [ ] Sound uses Web Audio API synthesis (no external assets)
- [ ] Sound volume and pitch are reasonable (not painful, not silent)
- [ ] Integration with existing combat audio context
- [ ] Chromium verification performed

## Testing requirements (mandatory)

**Functionality to test:** headshot detection from DamageEvent, bone-crunch sound synthesis, no sound on body hits, audio context integration

**Test levels:**
- Unit tests: headshot hit_location detection, bone-crunch sound synthesis parameters, audio context lifecycle
- Integration tests: DamageEvent → audio playback pipeline
- Browser tests: Chromium - headshot sound plays on network headshot event

**Edge cases and failure conditions:**
- DamageEvent with hit_location = Head triggers sound
- DamageEvent with hit_location = Body does not trigger sound
- AudioContext suspended/resumed correctly
- Multiple rapid headshots (sound overlapping or retriggering)
- Web Audio API unavailable (graceful degradation)

**Exact commands to execute:**
- `npm --prefix client run test` (client tests)
- `npm --prefix client run format:check`
- `npm --prefix client run lint`
- `npm --prefix client run build`
- `./scripts/check.sh` (full validation)

**Required regression tests:**
- All existing combat audio tests continue to pass
- All existing CLIENT-002 combat UI tests continue to pass

## Documentation requirements (mandatory)

**Testing documentation:** No new `docs/TESTING.md` commands required

**Other documentation:** `docs/ARCHITECTURE.md` (headshot audio subsystem), `docs/GAME_RULES.md` (headshot audio feedback)

**New fixtures/scripts/CI checks:** No new CI checks required

## Expected completion report

Use the format in `docs/AGENT_WORKFLOW.md`. The report MUST include:
- Task ID and summary
- Files modified
- Branch, worktree, base commit, final commit
- Tests added/changed
- Exact commands executed and actual results
- Untested behavior and why it remains untested
- Documentation updated
- Known limitations and remaining blockers
- Clear status: implemented/compiled/unit-tested/integration-tested/browser-verified/performance-tested/production-verified as applicable