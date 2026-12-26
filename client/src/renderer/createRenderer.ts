import createREGL, { type DrawCommand, type Regl } from 'regl';
import { createWebGL2Context, WEBGL2_CONTEXT_ATTRIBUTES } from './context';
import {
  CLEAR_COLOR,
  formatInitError,
  FRAGMENT_SHADER,
  TRIANGLE_COLORS,
  TRIANGLE_POSITIONS,
  TRIANGLE_VERTEX_COUNT,
  VERTEX_SHADER,
} from './scene';

export interface Renderer {
  render(): void;
  destroy(): void;
}

/** Creates the minimal WebGL 2 + regl proof-of-scene on the given canvas. */
export function createRenderer(canvas: HTMLCanvasElement): Renderer {
  const gl = createWebGL2Context(canvas);

  // regl 2.1.1 types describe a WebGLRenderingContext; wrapping the explicit WebGL 2
  // context is supported at runtime and is required for GLSL ES 3.00 shaders.
  let regl: Regl;
  try {
    regl = createREGL({
      gl: gl as unknown as WebGLRenderingContext,
      attributes: WEBGL2_CONTEXT_ATTRIBUTES,
    });
  } catch (error) {
    throw new Error(
      `regl could not wrap the WebGL 2 context: ${formatInitError(error)}`,
      {
        cause: error,
      },
    );
  }

  let drawTriangle: DrawCommand;
  try {
    drawTriangle = regl({
      vert: VERTEX_SHADER,
      frag: FRAGMENT_SHADER,
      attributes: {
        aPosition: TRIANGLE_POSITIONS,
        aColor: TRIANGLE_COLORS,
      },
      count: TRIANGLE_VERTEX_COUNT,
      primitive: 'triangles',
      depth: { enable: false },
    });
  } catch (error) {
    regl.destroy();
    throw new Error(
      `regl could not compile the WebGL 2 test scene: ${formatInitError(error)}`,
      {
        cause: error,
      },
    );
  }

  let destroyed = false;

  return {
    render(): void {
      if (destroyed) {
        return;
      }
      regl.clear({ color: CLEAR_COLOR, depth: 1 });
      drawTriangle();
    },
    destroy(): void {
      if (destroyed) {
        return;
      }
      destroyed = true;
      regl.destroy();
    },
  };
}
