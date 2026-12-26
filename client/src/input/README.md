# Input boundary

Reserved for capturing keyboard/mouse state and emitting input/fire commands
(WASD, left mouse button, `1` railgun, `2` nailgun).

Not implemented in BOOTSTRAP-001. Input must never decide authoritative hit,
damage, health or knockback; commands are sent to the authoritative server via
the network boundary.
