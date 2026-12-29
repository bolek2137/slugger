import { describe, expect, it } from 'vitest';
import { computeAnimationState } from './contract';

describe('computeAnimationState', () => {
  const basePlayer = (
    overrides: Partial<Parameters<typeof computeAnimationState>[0]> = {},
  ): Parameters<typeof computeAnimationState>[0] => ({
    playerId: 1,
    name: 'PLAYER1',
    position: { x: 0, y: 1, z: 0 },
    velocity: { x: 0, y: 0, z: 0 },
    lifecycle: 'active',
    health: 100,
    score: 0,
    sleepingStartTick: null,
    aimYaw: 0,
    ...overrides,
  });

  it('returns sleeping when lifecycle is sleeping', () => {
    const player = basePlayer({
      lifecycle: 'sleeping',
      velocity: { x: 5, y: 0, z: 0 },
    });
    expect(computeAnimationState(player, null)).toBe('sleeping');
  });

  it('returns dead when lifecycle is dead', () => {
    const player = basePlayer({
      lifecycle: 'dead',
      velocity: { x: 5, y: 0, z: 0 },
    });
    expect(computeAnimationState(player, null)).toBe('dead');
  });

  it('returns idle when grounded and stationary', () => {
    const player = basePlayer({ velocity: { x: 0, y: 0, z: 0 } });
    expect(computeAnimationState(player, null)).toBe('idle');
  });

  it('returns walking when grounded and moving', () => {
    const player = basePlayer({ velocity: { x: 2, y: 0, z: 0 } });
    expect(computeAnimationState(player, null)).toBe('walking');
  });

  it('returns jumping when airborne with positive vertical velocity', () => {
    const player = basePlayer({ velocity: { x: 0, y: 5, z: 0 } });
    expect(computeAnimationState(player, null)).toBe('jumping');
  });

  it('returns falling when airborne with negative vertical velocity', () => {
    const player = basePlayer({ velocity: { x: 0, y: -5, z: 0 } });
    expect(computeAnimationState(player, null)).toBe('falling');
  });

  it('returns landing when transitioning from jumping to grounded', () => {
    const player = basePlayer({ velocity: { x: 0, y: 0, z: 0 } });
    expect(computeAnimationState(player, 'jumping')).toBe('landing');
  });

  it('returns landing when transitioning from falling to grounded', () => {
    const player = basePlayer({ velocity: { x: 0, y: 0, z: 0 } });
    expect(computeAnimationState(player, 'falling')).toBe('landing');
  });

  it('does not return landing when already idle and grounded', () => {
    const player = basePlayer({ velocity: { x: 0, y: 0, z: 0 } });
    expect(computeAnimationState(player, 'idle')).toBe('idle');
  });

  it('does not return landing when already walking and grounded', () => {
    const player = basePlayer({ velocity: { x: 2, y: 0, z: 0 } });
    expect(computeAnimationState(player, 'walking')).toBe('walking');
  });

  it('treats very small horizontal speed as idle', () => {
    const player = basePlayer({ velocity: { x: 0.01, y: 0, z: 0 } });
    expect(computeAnimationState(player, null)).toBe('idle');
  });
});
