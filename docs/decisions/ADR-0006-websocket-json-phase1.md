# ADR-0006: WebSocket with JSON for Phase 1 multiplayer

- Status: Accepted for Phase 1
- Date: 2026-12-26

## Context

MILESTONE-001 needs reliable two-player connectivity in current Chromium and Firefox before transport optimization. WebTransport offers useful datagram semantics but introduces browser-capability and QUIC/TLS operational questions. The protocol must remain replaceable.

## Decision

Use WebSocket (RFC 6455) with validated JSON text messages for Phase 1. The browser uses its native WebSocket API. The Rust server uses an isolated Tokio WebSocket adapter. Input and snapshots are ordered/reliable in this milestone. Versioned contracts and stale tick/sequence rejection preserve correctness.

WebTransport is deferred until measured requirements and a browser/deployment spike justify it. Voice remains independent.

## Consequences

- Simple local development, broad browser compatibility and easy protocol debugging.
- Head-of-line blocking is possible under packet loss; Phase 1 measures basic latency/jitter before reconsidering transport.
- Protocol serialization is intentionally isolated from simulation and renderer modules.
- Binary encoding may replace JSON later without changing gameplay APIs.