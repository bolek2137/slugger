//! Authoritative gameplay simulation boundary (documentation only in BOOTSTRAP-001).
//!
//! This module is reserved for the fixed-timestep, server-authoritative simulation:
//! player movement and bouncing, arena collision, weapons, health, pickups, respawn
//! and bounded hit-rewind history (ADR-0002, `docs/ARCHITECTURE.md`,
//! `docs/NETWORK_PROTOCOL.md`).
//!
//! Boundary rules:
//! - Simulation code here must not depend on Tokio, network transports, sockets,
//!   serialization of transport frames, or any rendering/graphics API.
//! - Simulation state is owned by the server; the browser client never decides
//!   authoritative positions, hits, damage, health or knockback.
//! - Simulation is driven by explicit fixed ticks and deterministic inputs so rules
//!   can be tested headlessly without starting a server or a listener.
//! - Protocol schema, transport adapters and lifecycle/signal handling live outside
//!   this module.
//!
//! No gameplay, physics, weapons, health or transport is implemented in this
//! bootstrap task; those are scoped to subsequent simulation/combat/network tasks.
