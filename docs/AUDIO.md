# Audio Design

## Principles

- All sound is synthesized at runtime with Web Audio; there are no external audio assets.
- Audio is cosmetic. Server snapshots/events decide when a cue plays.
- Short envelopes and gentle compression keep layered cues clear without clipping.
- The mix uses filtered noise for texture and musical intervals for readability.

## Sound palette

| Cue | Design |
|---|---|
| Railgun fire | Immediate high-frequency crack, filtered saw sweep and low sine body |
| Railgun body hit | Short filtered impact with a small metallic tick |
| Railgun kill | Deeper low boom with a descending triangle layer |
| Nailgun fire | Short mechanical pulse with slight pitch variation to avoid fatigue |
| Nailgun hit | Brief bright tick with high-passed noise |
| Damage taken | Low, soft downward thump |
| Death | Descending low sweep and filtered rumble |
| Respawn | Gentle C5–E5–G5–C6 arpeggio |
| Pickup | Short rising chime with a soft harmonic |
| Headshot | Low impact plus C6–E6–G6–C7 major-chord reward chime and shimmer |

## Headshot reward cue

The headshot sound is intentionally distinct from body hits. A short low impact
provides weight, while a bright C-major arpeggio supplies the positive reward.
The cue is brief enough to remain clear during rapid fire and avoids the harsh
low-only "bone crunch" used previously.

## Implementation

- `client/src/combat/audio.ts` owns the synth graph and the `CombatAudio` API.
- `client/src/combat/hud.ts` triggers cues only from authoritative events.
- The AudioContext is unlocked by a user gesture and closed on teardown.
- Unit tests mock Web Audio to verify cue layers, headshot chord, levels, and
  destroyed/suspended context behavior.