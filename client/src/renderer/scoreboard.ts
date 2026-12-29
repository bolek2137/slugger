/** In-game WebGL scoreboard overlay.
 *
 * The scoreboard is rasterized into an offscreen canvas and composited as a
 * textured WebGL quad. It is part of the game frame, not an HTML overlay.
 */

import type { DrawCommand, Regl } from 'regl';
import type { ScoreboardEntry } from '../game/contract';

type ReglBuffer = ReturnType<Regl['buffer']>;
type ReglTexture = ReturnType<Regl['texture']>;

export const SCOREBOARD_DISPLAY_WIDTH_PX = 300;
export const SCOREBOARD_FONT_PX = {
  title: 34,
  subtitle: 20,
  row: 26,
} as const;

const CANVAS_WIDTH = 512;
const CANVAS_HEIGHT = 256;
const MAX_ROWS = 8;
const MARGIN_PX = 16;

export interface ScoreboardRow {
  name: string;
  score: number;
  isLocal: boolean;
}

/** Bounded row model used by the in-game scoreboard. */
export function scoreboardRows(
  entries: readonly ScoreboardEntry[],
): ScoreboardRow[] {
  return entries.slice(0, MAX_ROWS).map((entry) => ({
    name: entry.name,
    score: entry.score,
    isLocal: entry.isLocal,
  }));
}

/** Stable signature so the texture is only redrawn when content changes. */
export function scoreboardSignature(
  entries: readonly ScoreboardEntry[],
): string {
  return entries
    .map(
      (entry) =>
        `${entry.playerId}:${entry.name}:${entry.score}:${entry.isLocal ? 1 : 0}`,
    )
    .join('|');
}

export interface ScoreboardRenderer {
  render(
    entries: readonly ScoreboardEntry[],
    width: number,
    height: number,
  ): void;
  destroy(): void;
}

interface QuadProps {
  positions: ReglBuffer;
  texture: ReglTexture;
}

export function createScoreboardRenderer(regl: Regl): ScoreboardRenderer {
  const canvas = document.createElement('canvas');
  canvas.width = CANVAS_WIDTH;
  canvas.height = CANVAS_HEIGHT;
  const context = canvas.getContext('2d');
  if (!context) {
    throw new Error('2D canvas is required for the in-game scoreboard');
  }

  const quadBuffer = regl.buffer({
    data: new Float32Array(6 * 4),
    usage: 'dynamic',
  });
  const texture = regl.texture({
    data: canvas,
    min: 'linear',
    mag: 'linear',
    wrap: 'clamp',
  });

  const drawQuad: DrawCommand = regl({
    vert: `#version 300 es
precision highp float;
layout(location = 0) in vec2 aPosition;
layout(location = 1) in vec2 aUv;
out vec2 vUv;
void main() {
  vUv = aUv;
  gl_Position = vec4(aPosition, 0.0, 1.0);
}
`,
    frag: `#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D uTexture;
out vec4 outColor;
void main() {
  outColor = texture(uTexture, vUv);
}
`,
    attributes: {
      aPosition: {
        buffer: quadBuffer,
        stride: 4 * 4,
        offset: 0,
      },
      aUv: {
        buffer: quadBuffer,
        stride: 4 * 4,
        offset: 2 * 4,
      },
    },
    uniforms: {
      uTexture: regl.prop<QuadProps, 'texture'>('texture'),
    },
    count: 6,
    primitive: 'triangles',
    depth: { enable: false },
    blend: {
      enable: true,
      func: {
        srcRGB: 'src alpha',
        dstRGB: 'one minus src alpha',
        srcAlpha: 1,
        dstAlpha: 'one minus src alpha',
      },
    },
  });

  let lastSignature: string | null = null;

  const redraw = (entries: readonly ScoreboardEntry[]): void => {
    const rows = scoreboardRows(entries);
    context.clearRect(0, 0, CANVAS_WIDTH, CANVAS_HEIGHT);
    context.fillStyle = 'rgba(8, 12, 17, 0.82)';
    context.fillRect(0, 0, CANVAS_WIDTH, CANVAS_HEIGHT);
    context.strokeStyle = 'rgba(126, 227, 199, 0.45)';
    context.lineWidth = 3;
    context.strokeRect(1.5, 1.5, CANVAS_WIDTH - 3, CANVAS_HEIGHT - 3);

    context.fillStyle = '#7ee3c7';
    context.font = `700 ${SCOREBOARD_FONT_PX.title}px system-ui, sans-serif`;
    context.textAlign = 'left';
    context.fillText('SCOREBOARD', 22, 40);
    context.fillStyle = '#8c9ab5';
    context.font = `${SCOREBOARD_FONT_PX.subtitle}px system-ui, sans-serif`;
    context.fillText(
      `${entries.length} PLAYER${entries.length === 1 ? '' : 'S'}`,
      22,
      64,
    );

    context.font = `${SCOREBOARD_FONT_PX.row}px system-ui, sans-serif`;
    rows.forEach((row, index) => {
      const y = 84 + index * 23;
      context.fillStyle = row.isLocal ? '#7ee3c7' : '#f2f5fa';
      context.textAlign = 'left';
      const name =
        row.name.length > 20 ? `${row.name.slice(0, 19)}…` : row.name;
      context.fillText(name, 22, y);
      context.textAlign = 'right';
      context.fillText(String(row.score), CANVAS_WIDTH - 22, y);
    });
    texture({ data: canvas });
  };

  return {
    render(entries, width, height) {
      if (entries.length === 0 || width <= 0 || height <= 0) {
        return;
      }
      const signature = scoreboardSignature(entries);
      if (signature !== lastSignature) {
        redraw(entries);
        lastSignature = signature;
      }

      const displayWidth = Math.min(SCOREBOARD_DISPLAY_WIDTH_PX, width * 0.45);
      const displayHeight = displayWidth / 2;
      const margin = Math.min(MARGIN_PX, width * 0.03, height * 0.03);
      const leftPx = width - margin - displayWidth;
      const rightPx = width - margin;
      const topPx = margin;
      const bottomPx = margin + displayHeight;

      const x0 = (2 * leftPx) / width - 1;
      const x1 = (2 * rightPx) / width - 1;
      const y0 = 1 - (2 * bottomPx) / height;
      const y1 = 1 - (2 * topPx) / height;
      const vertices = new Float32Array([
        x0,
        y0,
        0,
        1,
        x1,
        y0,
        1,
        1,
        x0,
        y1,
        0,
        0,
        x0,
        y1,
        0,
        0,
        x1,
        y0,
        1,
        1,
        x1,
        y1,
        1,
        0,
      ]);
      quadBuffer.subdata(vertices);
      drawQuad({ positions: quadBuffer, texture });
    },

    destroy() {
      quadBuffer.destroy();
      texture.destroy();
    },
  };
}
