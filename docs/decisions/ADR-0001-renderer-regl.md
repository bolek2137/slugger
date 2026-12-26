# ADR-0001: WebGL 2 and regl

- Status: Accepted for MVP foundation
- Date: 2026-12-26

## Context
The project wants a low-level, hackable renderer inspired by the engineering discipline of id Tech, without adopting a full game engine.

## Decision
Use WebGL 2 with `regl` as the initial rendering abstraction. Keep renderer architecture explicit and project-owned. No scene graph or full game engine.

## Consequences
- Direct control over shaders, buffers, batching and render passes.
- Less engine machinery and fewer hidden abstractions.
- Must verify `regl` WebGL 2 requirements/support in the bootstrap proof of concept and test Chromium/Firefox.
- If a blocking incompatibility is discovered, document evidence and propose a narrowly scoped alternative.
