# NETWORK-003 — Network Interfaces for Movement and Jump Commands

## Goal

Extend the client/server network protocol to carry jump/wake intents alongside movement input. Jump commands are validated server-side; client never decides grounded state or jump eligibility. Wake commands from sleeping state are routed through the same combat message channel.

## Context

Binding contracts: `client/src/game/contract.ts` (InputCommand, ClientCombatMessage, ServerCombatEvent, WakeCommand), `client/src/network/combat.ts`, `client/src/network/socket.ts`, `server/src/game_contract.rs` (InputCommand), `server/src/protocol.rs`, `server/src/network/combat.rs`, `docs/NETWORK_PROTOCOL.md`, ADR-0002 (server-authoritative), ADR-0007 (WebSocket JSON).

Current state (from code inspection):
- `InputCommand` has `player_id`, `sequence`, `state: InputState` (move_x, move_z only)
- `ClientCombatMessage` = `WeaponSelection | FireCommand | WakeCommand`
- `ServerCombatEvent` = `ShotResult | DamageEvent | DeathEvent | SleepingEvent | RespawnEvent | PickupEvent`
- Client sends movement input via `client.setMovementInput(input)`
- Server receives input via `Simulation::set_input(InputCommand)`
- WakeCommand already exists for sleeping respawn

Phase 3 requirements:
- Jump intent sent with movement input (same message, not separate)
- Server validates jump against grounded state and jump_ready
- No duplicate jump activation from held key (server rejects jump when not eligible)
- Grounded/airborne state synchronized via snapshots (PlayerState.grounded)
- Wake command already exists; ensure it doesn't conflict with jump

## Scope

- Add `jump: bool` to `InputCommand` (server) and `InputState` (client)
- Add jump validation in `server/src/sim/mod.rs` `set_input` or `step`
- Extend `server/src/protocol.rs` to serialize/deserialize jump flag
- Client sends jump flag with movement input
- Server includes `grounded` in PlayerSnapshot
- Wake command remains separate (already exists)
- Unit tests for jump command validation
- Integration tests for jump command over network

## Non-goals

- Client-side jump prediction
- Separate jump command message (jump rides with movement input)
- Reliable delivery for jump (movement inputs are replaceable/sequenced)

## Owner

Networking agent (Rust server + TypeScript client)

## Base commit

`main` commit `4e6a098`

## Worktree / branch

`/home/aiagent/slugger-network-003` / `work/network-003-movement`

## Dependencies

- `main` at `4e6a098`
- MOVEMENT-001 (defines jump eligibility, grounded state, jump_ready)
- NETWORK-002 (existing combat message routing infrastructure)

## Owned files

Client:
- `client/src/game/contract.ts` (InputState jump field, InputCommand jump field)
- `client/src/network/combat.ts` (if needed for jump routing)
- `client/src/network/socket.ts` (if movement input encoding changes)
- `client/src/main.ts` (send jump flag with input)

Server:
- `server/src/game_contract.rs` (InputCommand jump field, PlayerState grounded field)
- `server/src/protocol.rs` (movement input serialization with jump)
- `server/src/network/combat.rs` (if movement input routed through combat)
- `server/src/sim/mod.rs` (jump validation in step/set_input)
- `server/tests/network_jump.rs` (new)

Do not edit:
- `client/src/combat/` (combat UI/audio owned by CLIENT-002/AUDIO-001)
- `server/src/voice_chat.rs` (voice chat, separate concern)

## Interfaces and assumptions

- `InputState.jump: bool` — client-side jump intent (true on press frame)
- `InputCommand.jump: bool` — server-validated jump intent
- `PlayerState.grounded: bool` — server-authoritative, included in snapshots
- `PlayerState.jump_ready: bool` — server-authoritative, not in snapshots (internal)
- Jump processed in `Simulation::step()` when `grounded && jump_ready`
- `jump_ready` set false after jump, set true when client releases jump (server tracks via jump=false in subsequent inputs)
- Movement inputs remain replaceable/sequenced (not reliable)
- WakeCommand remains separate message type
- Server rejects jump when not grounded or not jump_ready

## Acceptance criteria

- [ ] Jump flag sent with movement input from client
- [ ] Server validates jump against grounded state
- [ ] Server rejects jump when airborne
- [ ] Server rejects jump when jump_ready is false
- [ ] Holding jump flag does not cause repeated jumps (server requires jump=false between jumps)
- [ ] Grounded state included in PlayerSnapshot
- [ ] Wake command unchanged (still separate message)
- [ ] No duplicate jump from held key
- [ ] Chromium verification performed

## Testing requirements (mandatory)

**Functionality to test:** jump command serialization, server jump validation, grounded snapshot, jump_ready tracking, wake command unchanged

**Test levels:**
- Unit tests: InputCommand jump field, InputState jump field, server jump validation
- Integration tests: client sends jump, server validates, snapshot includes grounded
- Network tests: jump command over WebSocket (if test harness exists)

**Edge cases and failure conditions:**
- Jump flag true while airborne (rejected)
- Jump flag true on consecutive ticks (second rejected until jump=false seen)
- Wake command while active (ignored or error)
- Movement input without jump flag (normal walking)

**Exact commands to execute:**
- `cargo test --manifest-path server/Cargo.toml` (server tests)
- `cargo clippy --manifest-path server/Cargo.toml --all-targets -D warnings`
- `cargo fmt --manifest-path server/Cargo.toml --check`
- `npm --prefix client run test` (client tests)
- `npm --prefix client run typecheck`
- `./scripts/check.sh` (full validation)

**Required regression tests:**
- All existing network tests continue to pass
- All existing CLIENT-002 combat network tests continue to pass
- All existing simulation tests continue to pass

**Manual verification:** Two real browser clients - jump command transmitted, grounded state synchronized

## Documentation requirements (mandatory)

**Testing documentation:** No new `docs/TESTING.md` commands required

**Other documentation:**
- `docs/NETWORK_PROTOCOL.md` — jump command in movement input, grounded in snapshot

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