# Development Guide

## Current status

This repository is a documentation-first scaffold. The implementation toolchain, package scripts, Rust workspace and CI commands must be established in the bootstrap task. Until then, do not invent test/build commands or claim they ran.

## Technology direction

- Browser client: TypeScript.
- Build/dev server: Vite.
- Graphics: WebGL 2 + `regl`.
- Shaders: GLSL ES 3.00 where appropriate.
- Server: Rust with Tokio as the initial async runtime direction.
- Audio: Web Audio API.
- Browser targets: current Chromium and Firefox.
- License: AGPL-3.0-or-later for original code.

## Coding principles

- Prefer small explicit modules and interfaces.
- Avoid unnecessary frameworks, ECS, scene graphs and hidden lifecycle machinery.
- Keep simulation independent from rendering and transport.
- Centralize gameplay constants and units.
- Avoid allocations in hot loops.
- Handle errors explicitly; do not silently swallow protocol or simulation errors.
- Keep dependencies lean and justified.
- Preserve third-party licenses/notices.

## Setup

The bootstrap task must document:
- Supported OS/toolchain versions.
- Exact install commands.
- Exact development commands.
- Exact formatting/lint/typecheck/test/build commands.
- Local server/client startup.
- Local two-client test procedure.

Update this document as soon as those commands exist. The commands in documentation must be verified against the repository.
