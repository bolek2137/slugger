# BOOTSTRAP-001 — Initialize implementation toolchain

## Goal
Turn the documentation scaffold into a buildable monorepo without changing the agreed product architecture.

## Scope
- Create TypeScript/Vite browser client skeleton.
- Verify WebGL 2 + `regl` in Chromium and Firefox with a minimal render proof of concept.
- Create Rust server workspace and minimal executable.
- Establish shared protocol schema location and validation approach.
- Add formatting, lint, typecheck, unit-test and build commands.
- Add CI that runs applicable checks.
- Document exact supported toolchain versions and commands in `docs/DEVELOPMENT.md` and `docs/TESTING.md`.
- Ensure product version is read from root `VERSION` by both client and server.
- Add version consistency test/check.
- Preserve the documented directory boundaries.

## Non-goals
- Implement complete gameplay.
- Add client prediction.
- Select/implement final production transport unless needed for a minimal connectivity spike; document the decision separately.
- Deploy production.

## Acceptance criteria
- [ ] Client development build runs.
- [ ] Minimal WebGL 2/regl scene works in Chromium and Firefox.
- [ ] Rust server builds and starts.
- [ ] CI runs real repository checks.
- [ ] Root VERSION is injected/read by both components.
- [ ] Version mismatch test/check exists.
- [ ] All setup and test commands are verified and documented.
- [ ] License and third-party notices are preserved.

## Handover
Follow `docs/AGENT_WORKFLOW.md`.
