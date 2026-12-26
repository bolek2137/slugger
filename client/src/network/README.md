# Network boundary

Reserved for the transport adapter that receives authoritative snapshots/events
and sends input/fire commands, plus the version handshake that rejects
incompatible product versions.

Not implemented in BOOTSTRAP-001. Transport choice and fallback policy must be
verified in Chromium and Firefox before implementation. Keep WebSocket /
WebTransport details behind this adapter and independent from future voice
transport, per `docs/ARCHITECTURE.md`.
