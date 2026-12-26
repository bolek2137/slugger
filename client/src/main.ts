import {
  DEFAULT_SERVER_URL,
  inputForCameraYaw,
  playerColor,
} from './game/contract';
import type {
  GameRenderer,
  InputState,
  MovementKeys,
  RenderPlayer,
  SampledPlayer,
} from './game/contract';
import { createMultiplayerClient } from './network';
import { createCameraController, createGameRenderer } from './renderer';
import { formatInitError } from './renderer/scene';
import { productVersion } from './version';

const DEFAULT_INPUT: InputState = { moveX: 0, moveZ: 0 };

function showError(message: string, webglFailure = false): void {
  const errorElement = document.getElementById('error');
  if (errorElement) {
    errorElement.textContent = message;
    errorElement.hidden = false;
  }
  if (webglFailure) {
    window.__SLUGGER_WEBGL2_ERROR__ = message;
  }
}

function serverUrlFromLocation(): string {
  const fallback = DEFAULT_SERVER_URL;
  try {
    const candidate = new URLSearchParams(window.location.search).get('server');
    if (!candidate) {
      return fallback;
    }
    const parsed = new URL(candidate);
    if (parsed.protocol !== 'ws:' && parsed.protocol !== 'wss:') {
      throw new Error('server URL must use ws:// or wss://');
    }
    return parsed.toString();
  } catch (error) {
    showError(`Invalid server URL: ${formatInitError(error)}`);
    return fallback;
  }
}

function updateRenderPlayers(
  target: RenderPlayer[],
  sampled: readonly SampledPlayer[],
  localPlayerId: number | null,
): void {
  target.length = sampled.length;
  for (let index = 0; index < sampled.length; index += 1) {
    const player = sampled[index];
    const existing = target[index];
    if (existing && existing.playerId === player.playerId) {
      existing.position = player.position;
      existing.velocity = player.velocity;
      existing.isLocal = player.playerId === localPlayerId;
      continue;
    }
    target[index] = {
      playerId: player.playerId,
      position: player.position,
      velocity: player.velocity,
      color: playerColor(player.playerId),
      isLocal: player.playerId === localPlayerId,
    };
  }
}

function createDebugState(serverUrl: string): SluggerDebugState {
  return {
    connected: false,
    localPlayerId: null,
    serverTick: 0,
    snapshotSequence: 0,
    interpolationBufferSize: 0,
    serverUrl,
    tickRate: 0,
    snapshotRate: 0,
    protocolVersion: 0,
    players: [],
    drawCalls: 0,
    playerInstances: 0,
    frameCpuMs: 0,
    lastError: null,
  };
}

function start(): void {
  const version = productVersion();
  window.__SLUGGER_VERSION__ = version;

  const versionElement = document.getElementById('version');
  if (versionElement) {
    versionElement.textContent = version;
  }

  const canvas = document.getElementById('scene');
  if (!(canvas instanceof HTMLCanvasElement)) {
    showError(
      'WebGL 2 initialization failed: #scene canvas element is missing.',
      true,
    );
    return;
  }

  canvas.addEventListener('webglcontextlost', (event) => {
    event.preventDefault();
    showError(
      'WebGL 2 context was lost. Reload the page to restore rendering.',
      true,
    );
  });

  let renderer: GameRenderer;
  try {
    renderer = createGameRenderer(canvas);
  } catch (error) {
    showError(`WebGL 2 initialization failed: ${formatInitError(error)}`, true);
    return;
  }

  const camera = createCameraController(canvas);
  const client = createMultiplayerClient();
  const serverUrl = serverUrlFromLocation();
  const debug = createDebugState(serverUrl);
  window.__SLUGGER_GAME__ = debug;

  const connectionElement = document.getElementById('connection');
  const playersElement = document.getElementById('players');
  const keys: MovementKeys = {
    forward: false,
    backward: false,
    left: false,
    right: false,
  };
  const renderPlayers: RenderPlayer[] = [];
  let lastFrameAt = performance.now();
  let lastDomUpdateAt = 0;
  let stopped = false;

  const keyBindings: Readonly<Record<string, keyof MovementKeys>> = {
    KeyW: 'forward',
    ArrowUp: 'forward',
    KeyS: 'backward',
    ArrowDown: 'backward',
    KeyA: 'left',
    ArrowLeft: 'left',
    KeyD: 'right',
    ArrowRight: 'right',
  };

  const setKey = (code: string, pressed: boolean): void => {
    const binding = keyBindings[code];
    if (!binding) {
      return;
    }
    keys[binding] = pressed;
  };

  window.addEventListener('keydown', (event) => {
    if (keyBindings[event.code]) {
      event.preventDefault();
      setKey(event.code, true);
    }
  });
  window.addEventListener('keyup', (event) => {
    if (keyBindings[event.code]) {
      event.preventDefault();
      setKey(event.code, false);
    }
  });
  window.addEventListener('blur', () => {
    keys.forward = false;
    keys.backward = false;
    keys.left = false;
    keys.right = false;
  });

  const stop = (): void => {
    if (stopped) {
      return;
    }
    stopped = true;
    client.close();
    camera.destroy();
    renderer.destroy();
  };
  window.addEventListener('beforeunload', stop);

  void client.connect(serverUrl).catch((error: unknown) => {
    const message = `Multiplayer connection failed: ${formatInitError(error)}`;
    debug.lastError = message;
    showError(message);
  });

  const updateDiagnostics = (
    now: number,
    sampled: readonly SampledPlayer[],
  ): void => {
    const network = client.diagnostics;
    const rendererStats = renderer.diagnostics();
    debug.connected = network.connectionState === 'connected';
    debug.localPlayerId = client.localPlayerId;
    debug.serverTick = network.serverTick;
    debug.snapshotSequence = network.snapshotSequence;
    debug.interpolationBufferSize = network.bufferedSnapshots;
    debug.drawCalls = rendererStats.drawCalls;
    debug.playerInstances = rendererStats.playerInstances;
    debug.frameCpuMs = rendererStats.frameCpuMs;
    debug.lastError = network.lastError ?? debug.lastError;

    if (client.session) {
      debug.tickRate = client.session.tickRate;
      debug.snapshotRate = client.session.snapshotRate;
      debug.protocolVersion = client.session.protocolVersion;
    }

    debug.players.length = sampled.length;
    for (let index = 0; index < sampled.length; index += 1) {
      const player = sampled[index];
      const existing = debug.players[index];
      if (existing && existing.playerId === player.playerId) {
        existing.position.x = player.position.x;
        existing.position.y = player.position.y;
        existing.position.z = player.position.z;
        existing.velocity.x = player.velocity.x;
        existing.velocity.y = player.velocity.y;
        existing.velocity.z = player.velocity.z;
      } else {
        debug.players[index] = {
          playerId: player.playerId,
          position: { ...player.position },
          velocity: { ...player.velocity },
        };
      }
    }

    if (now - lastDomUpdateAt < 100) {
      return;
    }
    lastDomUpdateAt = now;

    if (connectionElement) {
      connectionElement.textContent = debug.connected
        ? `Connected · player ${String(client.localPlayerId ?? '?')}`
        : `Connection: ${network.connectionState}`;
    }
    if (playersElement) {
      playersElement.textContent = `Players: ${String(sampled.length)}`;
    }
  };

  const frame = (now: number): void => {
    if (stopped) {
      return;
    }
    const deltaSeconds = Math.min(Math.max((now - lastFrameAt) / 1000, 0), 0.1);
    lastFrameAt = now;

    const sampled = client.sample(now);
    const local = sampled.find(
      (player) => player.playerId === client.localPlayerId,
    );
    const cameraState = camera.update(local?.position ?? null, deltaSeconds);
    const input = client.session
      ? inputForCameraYaw(keys, cameraState.yaw)
      : DEFAULT_INPUT;
    client.setMovementInput(input);
    updateRenderPlayers(renderPlayers, sampled, client.localPlayerId);

    renderer.resize();
    renderer.render({
      serverTick: client.diagnostics.serverTick,
      camera: cameraState,
      players: renderPlayers,
    });
    updateDiagnostics(now, sampled);
    requestAnimationFrame(frame);
  };

  requestAnimationFrame(frame);
}

start();
