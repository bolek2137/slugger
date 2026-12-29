import { describe, expect, it } from 'vitest';
import type { ScoreboardEntry } from '../game/contract';
import {
  SCOREBOARD_DISPLAY_WIDTH_PX,
  SCOREBOARD_FONT_PX,
  scoreboardRows,
  scoreboardSignature,
} from './scoreboard';

function entry(
  playerId: number,
  name: string,
  score: number,
  isLocal = false,
): ScoreboardEntry {
  return { playerId, name, score, isLocal };
}

describe('in-game scoreboard model', () => {
  it('keeps the compact panel size while using larger text', () => {
    expect(SCOREBOARD_DISPLAY_WIDTH_PX).toBe(300);
    expect(SCOREBOARD_FONT_PX.row).toBeGreaterThan(18);
    expect(SCOREBOARD_FONT_PX.title).toBeGreaterThan(25);
  });

  it('maps authoritative snapshot rows and marks the local player', () => {
    const rows = scoreboardRows([
      entry(1, 'PLAYER1', 3, true),
      entry(0, 'BOT', 1),
    ]);

    expect(rows).toEqual([
      { name: 'PLAYER1', score: 3, isLocal: true },
      { name: 'BOT', score: 1, isLocal: false },
    ]);
  });

  it('bounds the number of rendered rows', () => {
    const entries = Array.from({ length: 20 }, (_, index) =>
      entry(index + 1, `P${index + 1}`, index),
    );
    expect(scoreboardRows(entries)).toHaveLength(8);
  });

  it('changes its texture signature when scores or names change', () => {
    const initial = [entry(1, 'PLAYER1', 0, true)];
    expect(scoreboardSignature(initial)).toBe(
      scoreboardSignature([entry(1, 'PLAYER1', 0, true)]),
    );
    expect(scoreboardSignature(initial)).not.toBe(
      scoreboardSignature([entry(1, 'PLAYER1', 1, true)]),
    );
    expect(scoreboardSignature(initial)).not.toBe(
      scoreboardSignature([entry(1, 'RENAMED', 0, true)]),
    );
  });
});
