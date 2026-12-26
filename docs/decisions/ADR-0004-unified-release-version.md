# ADR-0004: One product version for client and server

- Status: Accepted
- Date: 2026-12-26

## Decision
Client and server always share one product release version. Root `VERSION` is the only source of truth. A release is a complete client/server pair from one commit, even when only one component changed.

## Consequences
- Build and release automation must inject/check the same version.
- Runtime handshake rejects incompatible product versions.
- Protocol compatibility ID remains separate.
- Rollback restores the complete previous pair.
