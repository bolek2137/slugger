# RAILGUN-FEEDBACK-001 — Recovery Timing and Quake-Style Shot Trace

## Objective

Add authoritative railgun post-shot recovery (3s) and render an authoritative Quake-style railgun beam trace (1s fade) visible to shooter and observers.

## Scope

- Server: 3s post-shot recovery after confirmed railgun fire; reject fire during recovery (tick-based, 120 Hz).
- Protocol/contracts: include authoritative shot origin/end/weapon/shooter in shot result so clients can render the same trace.
- Client: render 1s fading railgun trace from server shot events (bright core + subtle glow); keep rendering cosmetic-only.
- Docs: record recovery duration and trace behavior.

## Non-goals

- No change to 2s railgun charge duration.
- No change to railgun damage/knockback rules.
- No new weapon models/animations.

## Owner / Files

- Server: `server/src/sim/railgun.rs`, `server/src/game_contract.rs`, `server/src/protocol.rs`, `server/src/network/world.rs`, tests.
- Client: `client/src/game/contract.ts`, `client/src/main.ts`, `client/src/renderer/gameRenderer.ts`, tests.
- Docs: `docs/GAME_RULES.md`, `docs/PROJECT_STATUS.md`, this task file.

## Decisions / Source

- Recovery duration selected: **3000 ms (3 s, 360 ticks at 120 Hz)**. Source: user instruction in task assignment (2026-12-27); documented in `RAILGUN_RECOVERY_MS`.

## Acceptance criteria

- Railgun still charges for 2s.
- After a confirmed shot, server rejects fire for 3s recovery.
- Recovery uses deterministic 120 Hz tick timing.
- Server shot event includes authoritative origin/end for trace rendering.
- Shooter and other clients render the same trace endpoint.
- Trace lasts 1000ms and fades smoothly to zero.
- Expired traces removed; multiple traces coexist.
- No regression to railgun hit/damage/knockback or other weapons.

## Tests

- Server railgun unit tests: charge, fire, recovery block, premature fire rejection, recovery completion.
- Existing server suite (`cargo test`) passes.
- Client typecheck/tests pass (`npm --prefix client run typecheck && npm --prefix client run test`).

## Report

- Fill in on completion with commits, files, commands/results, and verification notes.
