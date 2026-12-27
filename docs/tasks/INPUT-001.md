# INPUT-001 — Correct SLUGGER Controls and End-to-End Input Handling

## Goal

Implement the definitive SLUGGER control scheme across client, network protocol and authoritative server:

| Input | Action | Player state |
|-------|--------|--------------|
| Mouse 1 (left button) | Fire selected weapon | Alive / Active |
| Mouse 2 (right button) | Jump | Alive / Active |
| Space | Wake up / Respawn | Sleeping / Dead |
| W | Move forward | Active |
| S | Move backward | Active |
| A | Move left | Active |
| D | Move right | Active |

These bindings are canonical. No old conflicting bindings (notably Space-as-jump) may remain.

## Context

- Current bindings (from `client/src/main.ts`): Space = jump, Mouse 1 = fire, no Mouse 2 binding.
- `computeJumpWake()` in `main.ts` conflates Space-driven jump and wake; it must be split.
- `InputState.jump` currently means "jump via Space"; it now means "jump via Mouse 2".
- `WakeCommand` exists in client `combat.ts`/`protocol.ts` and `game_contract.rs`, but the **server cannot decode or handle it**: `server/src/protocol.rs` `ClientMessage` has no `WakeCommand` variant, `server/src/network/world.rs` `WorldCommand` has no wake variant, and `server/src/network/session.rs` does not handle wake messages.
- Dead players auto-respawn on the next tick (no Sleeping state in production); the task requires Dead → Sleeping transition with auto-respawn after `SLEEPING_MAX_MS` (5 s) and voluntary wake via Space.

## Scope

- Client: rework `main.ts` input handling (Mouse 1 fire, Mouse 2 jump, Space wake, WASD movement), suppress context menu and Space scroll, clear input on focus loss/pointer unlock.
- Client contract: `InputState.jump` semantic documented as Mouse 2 jump press.
- Client network: `setMovementInput` sends immediately on change (already fixed); `sendWakeCommand` already exists; keep both.
- Server protocol: add `WakeCommand` to `ClientMessage` enum + `WakeCommandMessage` struct; bump `PROTOCOL_VERSION`; update all serializers/deserializers.
- Server simulation: Dead → Sleeping transition on death; auto-respawn sleeping after `SLEEPING_MAX_MS`; wake command respawns early; `respawn_player` accepts Sleeping.
- Server network: handle `ClientMessage::WakeCommand` in `session.rs`; add `WorldCommand::WakeCommand` variant in `world.rs`.
- Tests: client unit tests (input mapping), server unit tests (jump/wake/fire rules), browser integration (Chromium + Firefox).

## Non-goals

- Changing weapon balance, damage, railgun charge semantics, or nailgun cadence.
- Changing movement physics values (gravity, jump velocity, arena dimensions).
- Client-side gameplay prediction.

## Owner

Lead agent (shared client/server protocol boundary).

## Base commit

`main` commit `bb699af` (docs: record 0.2.0 release).

## Worktree / branch

`/home/aiagent/slugger-input` / `work/input-001-controls`

## Dependencies

- `main` at `bb699af` (all Phase 2/3 tasks integrated, green `./scripts/check.sh`).
- COMBAT-001, WEAPON-001, WEAPON-002, MOVEMENT-001, NETWORK-002, NETWORK-003 (complete).

## Owned files

Client:
- `client/src/main.ts` (input bindings: Mouse 1 fire, Mouse 2 jump, Space wake)
- `client/src/game/contract.ts` (`InputState.jump` documentation)
- `client/src/network/socket.ts` (no change expected; `sendWakeCommand` exists)
- `client/src/network/index.ts` (no change expected; immediate-send already fixed)
- `client/src/network/protocol.ts` (documentation comment for `ClientInput.jump`)

Server:
- `server/src/protocol.rs` (`ClientMessage` enum, `WakeCommandMessage`, `PROTOCOL_VERSION`)
- `server/src/game_contract.rs` (documentation; `WakeCommand` already exists)
- `server/src/sim/mod.rs` (Dead → Sleeping transition, auto-respawn sleeping, wake respawn)
- `server/src/sim/lifecycle.rs` (sleeping state helpers)
- `server/src/network/session.rs` (handle `ClientMessage::WakeCommand`)
- `server/src/network/world.rs` (`WorldCommand::WakeCommand` variant + handler)

Tests:
- `client/src/main.test.ts` (input mapping tests — replace `computeJumpWake` tests)
- `client/src/network/protocol.test.ts` (if needed)
- `server/src/sim/mod.rs` tests (jump, wake, sleeping)
- `server/src/sim/lifecycle.rs` tests (sleeping → active respawn)
- `server/src/protocol.rs` tests (wake command decode)

Do not edit:
- `client/src/combat/*` (combat UI/audio owned by CLIENT-002/AUDIO-001)
- `client/src/renderer/*` (renderer owned by VISUAL-001/CAMERA-001)
- `server/src/sim/motion.rs` (movement physics unchanged)
- `server/src/sim/constants.rs` (movement constants unchanged)
- `server/src/sim/railgun.rs`, `nailgun.rs`, `projectile.rs` (weapon mechanics unchanged)

## Interfaces and assumptions

- `InputState { moveX, moveZ, jump }` — `jump` is a discrete press from Mouse 2 (edge-detected, one jump per press).
- `WakeCommand { sequence }` — sent via `sendWakeCommand()` when Space pressed while sleeping/dead.
- Server validates: active player can jump when grounded && jump_ready; sleeping/dead player cannot jump; sleeping player can wake; dead player can wake/respawn; active player cannot wake.
- `SLEEPING_MAX_MS` = 5000 ms (5 s) — sleeping players auto-respawn after this.
- `respawn_player` accepts `LifecycleState::Sleeping` (currently requires `Dead`).
- Protocol version bump required (new message type `wakeCommand`).

## Acceptance criteria

- [ ] Mouse 1 fires the selected weapon (railgun charge + nailgun cadence unchanged).
- [ ] Mouse 2 initiates a jump (server validates grounded + jump_ready; holding does not repeat).
- [ ] Space does nothing while active; requests wake/respawn when sleeping or dead.
- [ ] No old conflicting bindings remain (no Space-as-jump, no right-click context menu in game).
- [ ] Client and server agree on all input semantics (protocol version consistent).
- [ ] Focus loss and pointer-lock transitions do not leave controls stuck.
- [ ] Existing weapon mechanics, movement, and lifecycle rules unchanged.
- [ ] Chromium and Firefox browser verification passes.
- [ ] `docs/PROJECT_STATUS.md`, `docs/TESTING.md`, control specs updated.

## Testing requirements (mandatory)

**Client unit tests:**
- Mouse 1 creates a fire action.
- Mouse 2 creates a jump press.
- Space creates a wake request.
- Space while active does nothing.
- Mouse 2 while sleeping does nothing.
- Mouse 1 while sleeping does nothing.
- Keyboard repeat does not generate repeated wake requests.
- Mouse held state cleared on focus loss.
- Pointer-lock loss does not leave controls stuck.
- Movement keys still work.

**Server unit tests:**
- Active player can jump when eligible.
- Active player cannot jump while airborne.
- Sleeping player cannot jump.
- Dead/sleeping player cannot fire.
- Active player cannot wake/respawn using Space.
- Sleeping player can request wake-up.
- Maximum sleeping duration remains five seconds.
- Duplicate wake requests cannot produce duplicate lifecycle transitions.
- Invalid/stale input sequence numbers handled correctly.

**Browser integration (Chromium + Firefox, two clients):**
- Left click fires; right click jumps; Space does nothing while alive; after death Space wakes; player reappears at server-selected spawn; others see same result; controls work after pointer-lock loss/reacquisition.

**Exact commands:**
- `npm --prefix client run test`
- `npm --prefix client run typecheck`
- `npm --prefix client run format:check`
- `npm --prefix client run lint`
- `npm --prefix client run build`
- `cargo test --manifest-path server/Cargo.toml`
- `cargo clippy --manifest-path server/Cargo.toml --all-targets -- -D warnings`
- `cargo fmt --manifest-path server/Cargo.toml -- --check`
- `cargo build --manifest-path server/Cargo.toml --release`
- `./scripts/check.sh`

## Documentation requirements (mandatory)

- `docs/TESTING.md` — add browser input verification procedure if changed.
- `docs/PROJECT_STATUS.md` — record INPUT-001.
- Control specification docs updated (remove Space-as-jump references).
- Relevant ADRs if protocol/architecture changes.

## Expected completion report

Use format in `docs/AGENT_WORKFLOW.md`.
