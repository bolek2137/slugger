export const VERTEX_SHADER = `#version 300 es
precision highp float;

in vec2 aPosition;
in vec3 aColor;

out vec3 vColor;

void main() {
  vColor = aColor;
  gl_Position = vec4(aPosition, 0.0, 1.0);
}
`;

export const FRAGMENT_SHADER = `#version 300 es
precision highp float;

in vec3 vColor;
out vec4 outColor;

void main() {
  outColor = vec4(vColor, 1.0);
}
`;

/** One full-viewport clip-space triangle with distinct per-vertex colors. */
export const TRIANGLE_POSITIONS = new Float32Array([
  -0.8, -0.7, 0.8, -0.7, 0.0, 0.8,
]);
export const TRIANGLE_COLORS = new Float32Array([
  1.0, 0.25, 0.2, 0.2, 0.9, 0.35, 0.25, 0.45, 1.0,
]);
export const TRIANGLE_VERTEX_COUNT = TRIANGLE_POSITIONS.length / 2;
export const CLEAR_COLOR: [number, number, number, number] = [
  0.07, 0.09, 0.12, 1.0,
];

/** Converts an unknown thrown value into a clear, human-readable diagnostic. */
export function formatInitError(error: unknown): string {
  if (error instanceof Error) {
    return error.message || error.name;
  }
  if (typeof error === 'string' && error.length > 0) {
    return error;
  }
  return String(error);
}
