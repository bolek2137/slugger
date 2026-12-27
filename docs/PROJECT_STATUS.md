| Task | Status | Commit | Branch |
|------|--------|--------|--------|
| COMBAT-001 | ✅ Integrated | 513daaf | work/combat-001-health |
| WEAPON-001 | ✅ Integrated | 00c2eb0 | work/weapon-001-railgun |
| WEAPON-002 | ✅ Integrated | 25a2267 | work/weapon-002-nailgun |
| NETWORK-002 | ✅ Integrated | ad5e20f | work/network-002-combat |
| CLIENT-002 | ✅ Integrated | 240b568 | work/client-002-combat-ui |
| CHARACTER-001 | ✅ Integrated | 383e94a | work/renderer-002-character |
| PROJECTILE-001 | ✅ Integrated | 6b4f92f | work/server-002-projectile |
| PROJECTILE-HITBOX-001 | ✅ Integrated | e979014 | work/server-005-projectile-hitbox |
| AUDIO-001 | ✅ Integrated | 146e8cc | work/client-003-audio |
| PLAYTEST-001 | 🔄 Running | — | work/test-003-playtest |

### CHARACTER-001 — Humanoid Character Model with Head/Body Hitboxes

- **Status:** ✅ Integrated into `main` at commit `383e94a` (merge from `work/renderer-002-character`).
- **Task spec:** `docs/tasks/CHARACTER-001.md`
- **Worktree:** `/home/aiagent/slugger-character` (branch `work/renderer-002-character`, base `63389dd`)
- **Dependencies:** RENDERER-001, SIMULATION-001 (both complete).
- **Checks:** `cargo test` 230+ pass, `cargo clippy --all-targets -D warnings` PASS, `cargo fmt --check` PASS, `cargo build --release` PASS; `npm test` 57 pass, `format:check` PASS, `lint` PASS, `build` PASS; `./scripts/check.sh` 11/11 PASS.
- **Key changes:** `RenderPlayer`/`SampledPlayer` gain `hitbox` rendering; `DamageEvent.hit_location` (`Head` | `Body`); `HitboxConfig` constants; `Hitbox`/`PlayerHitboxes` types; `compute_player_hitboxes()` returns `None` for sleeping/dead; railgun uses hitboxes; nailgun differentiates head (30) vs body (5) damage.

### PROJECTILE-001 — Server-Authoritative Projectile System with Swept Collision

- **Status:** ✅ Integrated into `main` at commit `6b4f92f` (merge from `work/server-002-projectile`).
- **Task spec:** `docs/tasks/PROJECTILE-001.md`
- **Worktree:** `/home/aiagent/slugger-projectile` (branch `work/server-002-projectile`, base `63389dd`)
- **Dependencies:** CHARACTER-001 (provides `hit_location` interface), COMBAT-001, WEAPON-001/002, NETWORK-002 (all complete).
- **Checks:** `cargo test` all pass, `cargo clippy --all-targets -D warnings` PASS, `cargo fmt --check` PASS, `cargo build --release` PASS; `./scripts/check.sh` 11/11 PASS.
- **Key changes:** Swept segment-vs-hitbox collision in `projectile.rs`; `ProjectileHit.hit_location` field; headshot=30 HP / body=5 HP damage differentiation; sleeping players cannot be hit; wall occlusion; `ProjectileSpawn`/`ProjectileImpact` protocol messages.

### PROJECTILE-HITBOX-001 — Projectile Collision, Hitboxes and Edge Cases

- **Status:** ✅ Integrated into `main` at commit `e979014` (merge from `work/server-005-projectile-hitbox`).
- **Task spec:** `docs/tasks/PROJECTILE-HITBOX-001.md`
- **Worktree:** `/home/aiagent/slugger-projectile-hitbox` (branch `work/server-005-projectile-hitbox`)
- **Dependencies:** CHARACTER-001 ✅, PROJECTILE-001 ✅ — both complete.
- **Checks:** `cargo test` 234+ pass, `cargo clippy --all-targets -D warnings` PASS, `cargo fmt --check` PASS, `cargo build --release` PASS; `npm test` 57 pass, `format:check` PASS, `lint` PASS, `build` PASS; `./scripts/check.sh` 11/11 PASS.
- **Key changes:** Swept segment-vs-hitbox nailgun projectile collision; swept segment-vs-wall collision; projectile position set to actual impact point; earliest collision wins (wall or player); head/body hitbox differentiation; sleeping/dead players excluded; projectile owner excluded; range/lifetime clipping; 26 projectile unit tests including edge cases (tangent, zero-length segment, wall corner, ceiling collision); Dev-only hitbox visualization toggle (head=cyan, body=orange, 'H' key); performance benchmarks: tick time < 2 ms avg, < 5 ms worst under 8-player load; 4 perf tests pass.

### AUDIO-001 — Headshot Bone-Crunch Sound

- **Status:** ✅ Integrated into `main` at commit `146e8cc` (merge from `work/client-003-audio`).
- **Task spec:** `docs/tasks/AUDIO-001.md`
- **Worktree:** `/home/aiagent/slugger-audio` (branch `work/client-003-audio`)
- **Dependencies:** CHARACTER-001 ✅, PROJECTILE-001 ✅, NETWORK-002 ✅, CLIENT-002 ✅ — all complete.
- **Checks:** `npm --prefix client run test` passes, `cargo test` passes, `./scripts/check.sh` 11/11 PASS.
- **Key changes:** `playHeadshotSound()` added to combat audio; Web Audio API synthesis (oscillator + noise burst, no external assets); `DamageEvent.hit_location = Head` triggers bone-crunch sound; purely cosmetic; server decides all outcomes.
