import { describe, expect, it } from 'vitest';
import { encodeClientInput } from './protocol';

describe('client input protocol', () => {
  it('includes discrete jump intent with movement input', () => {
    const message = JSON.parse(
      encodeClientInput(7, 0.5, -0.25, true),
    ) as Record<string, unknown>;
    expect(message).toEqual({
      type: 'input',
      sequence: 7,
      moveX: 0.5,
      moveZ: -0.25,
      jump: true,
      aimYaw: 0,
    });
  });

  it('includes cosmetic camera yaw when supplied', () => {
    const message = JSON.parse(
      encodeClientInput(9, 0, 0, false, Math.PI / 2),
    ) as Record<string, unknown>;
    expect(message.aimYaw).toBe(Math.PI / 2);
  });

  it('sends jump=false after the key is released', () => {
    const message = JSON.parse(encodeClientInput(8, 0, 0, false)) as Record<
      string,
      unknown
    >;
    expect(message.jump).toBe(false);
  });
});
