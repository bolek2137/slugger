export const WEBGL2_CONTEXT_ATTRIBUTES: WebGLContextAttributes = {
  alpha: false,
  antialias: true,
  depth: false,
  stencil: false,
  // Keeps the diagnostic canvas readable for screenshots and automated checks.
  preserveDrawingBuffer: true,
};

/**
 * Explicitly acquires a WebGL 2 context. regl's own context factory requests WebGL 1,
 * so the context must be created here and passed to regl.
 */
export function createWebGL2Context(
  canvas: HTMLCanvasElement,
): WebGL2RenderingContext {
  let gl: WebGL2RenderingContext | null;
  try {
    gl = canvas.getContext('webgl2', WEBGL2_CONTEXT_ATTRIBUTES);
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    throw new Error(`canvas.getContext("webgl2") threw an error: ${reason}`, {
      cause: error,
    });
  }

  if (!gl) {
    throw new Error(
      'WebGL 2 is unavailable: canvas.getContext("webgl2") returned null. ' +
        'Enable WebGL 2 / hardware acceleration in the browser settings.',
    );
  }

  return gl;
}
