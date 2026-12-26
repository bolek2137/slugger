import { createRenderer } from './renderer/createRenderer';
import { formatInitError } from './renderer/scene';
import { productVersion } from './version';

function showError(message: string): void {
  const errorElement = document.getElementById('error');
  if (errorElement) {
    errorElement.textContent = message;
    errorElement.hidden = false;
  }
  window.__SLUGGER_WEBGL2_ERROR__ = message;
}

function start(): void {
  const version = productVersion();
  window.__SLUGGER_VERSION__ = version;

  const versionElement = document.getElementById('version');
  if (!versionElement) {
    showError('Client bootstrap failed: #version element is missing.');
    return;
  }
  versionElement.textContent = version;

  const canvas = document.getElementById('scene');
  if (!(canvas instanceof HTMLCanvasElement)) {
    showError(
      'WebGL 2 initialization failed: #scene canvas element is missing.',
    );
    return;
  }

  canvas.addEventListener('webglcontextlost', (event) => {
    event.preventDefault();
    showError(
      'WebGL 2 context was lost. Reload the page to restore rendering.',
    );
  });

  try {
    const renderer = createRenderer(canvas);
    renderer.render();
  } catch (error) {
    showError(`WebGL 2 initialization failed: ${formatInitError(error)}`);
  }
}

start();
