# Configuration and Tuning

SLUGGER has two configuration boundaries. Keep authoritative gameplay rules on
the server and browser presentation/input tuning on the client. Do not scatter
tunable literals through implementation modules.

## Client config

`client/src/config.ts` is the single client tuning source. It currently exposes:

| Path | Default | Meaning |
| --- | ---: | --- |
| `camera.fovYDegrees` | `70` | Vertical field of view in degrees. |
| `camera.lookSensitivity` | `0.0015` | Mouse-look radians per mouse-count. Lower is slower. |
| `camera.eyeHeightM` | `1.6` | Eye/camera height above the player's feet. |
| `camera.minPitchRadians` | `-1.35` | Downward pitch clamp. |
| `camera.maxPitchRadians` | `1.35` | Upward pitch clamp. |
| `camera.arenaEdgeMarginM` | `0.5` | Camera X/Z margin from arena walls. |
| `weapons.fireInputCooldownMs` | `100` | Client spam guard only; server cadence remains authoritative. |
| `weapons.nailgun.projectileSpeedMps` | `30` | Cosmetic/server-mirrored nailgun speed. Must match server config. |
| `weapons.nailgun.cosmeticLifetimeMs` | `2000` | Client visual lifetime. |
| `weapons.nailgun.collisionRadiusM` | `0.15` | Cosmetic collision padding. Must match server collision radius. |
| `weapons.railgun.traceDurationMs` | `1000` | Cosmetic beam fade duration. |

Modules must import these values from `CLIENT_CONFIG` rather than re-declaring
them. `client/src/game/contract.ts` keeps protocol/gameplay constants needed for
serialization and compatibility; it re-exports config-backed weapon values where
existing callers expect them.

## Server config

Authoritative gameplay values remain in Rust:

- `server/src/sim/constants.rs` contains movement, weapon, projectile, gravity,
  and collision tuning constants.
- `SimulationConfig` and its nested config structs expose the runtime values.
- `server/server.cfg` is for server process/network/bot settings.

Client config must not be treated as authoritative. If a protocol-mirrored value
such as projectile speed or collision radius is changed, update the server
config/constants at the same time and run the full validation suite.

## Firing snapshots

Firing-time state is not a tuning value. `FiringSnapshot` captures an immutable
world-space origin and normalized direction once per shot. Do not add shooter
velocity to this contract; any future weapon with intentionally velocity-based
mechanics must define an explicit extension and document it.