# Simulation boundary

Reserved for client-side snapshot interpolation and cosmetic-only effects
(beam, muzzle/shot visuals, provisional feedback) derived from authoritative
server state.

Not implemented in BOOTSTRAP-001. The MVP has no client-side gameplay
prediction and no authoritative movement, collision, weapons or pickups:
the server is the source of truth. This module must remain independent of
rendering and transport.
