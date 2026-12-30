import {
  computeAnimationState,
  inputForCameraYaw,
  NAILGUN_PROJECTILE_SPEED,
  playerColor,
  RAILGUN_RECOVERY_MS,
} from './game/contract';
import { DEFAULT_SERVER_URL } from './network/protocol';
import type {
  InputState,
  LifecycleState,
  MovementKeys,
  RenderPlayer,
  SampledPlayer,
  WeaponId,
} from './game/contract';
import { createMultiplayerClient } from './network';
import {
  createCameraController,
  createGameRenderer,
  cameraForward,
} from './renderer';
import { formatInitError } from './renderer/scene';
import { createCombatHUD } from './combat/hud';
import { createCombatAudio } from './combat/audio';
import {
  applyConfirmedShotFeedback,
  applyPredictedRailgunFeedback,
  RAILGUN_TRACE_DURATION_MS,
} from './combat/feedback';
import { projectileVelocity } from './renderer/projectileMotion';
import { productVersion } from './version';
import { createFpsMeter, measuredDeltaSeconds } from './framePacing';
import { attemptVersionReload, isVersionMismatch } from './versionReload';

const DEFAULT_INPUT: InputState = {
  moveX: 0,
  moveZ: 0,
  jump: false,
  aimYaw: 0,
};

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

// Previous animation state per player, used to detect landing transitions.
const previousAnimationStates = new Map<
  number,
  | 'idle'
  | 'walking'
  | 'jumping'
  | 'falling'
  | 'landing'
  | 'dead'
  | 'sleeping'
  | null
>();

function updateRenderPlayers(
  target: RenderPlayer[],
  sampled: readonly SampledPlayer[],
  localPlayerId: number | null,
): void {
  target.length = 0;
  for (const player of sampled) {
    // Skip the local player so they don't see their own model in first-person.
    if (player.playerId === localPlayerId) {
      continue;
    }
    const existing = target.find((p) => p.playerId === player.playerId);
    const previousState = previousAnimationStates.get(player.playerId) ?? null;
    const animationState = computeAnimationState(player, previousState);
    previousAnimationStates.set(player.playerId, animationState);
    if (existing) {
      existing.position = player.position;
      existing.velocity = player.velocity;
      existing.isLocal = player.playerId === localPlayerId;
      existing.animationState = animationState;
      existing.aimYaw = player.aimYaw;
      continue;
    }
    target.push({
      playerId: player.playerId,
      position: player.position,
      velocity: player.velocity,
      color: playerColor(player.playerId),
      isLocal: player.playerId === localPlayerId,
      animationState,
      aimYaw: player.aimYaw,
    });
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
    activeBeams: 0,
    activeProjectiles: 0,
    frameCpuMs: 0,
    fps: 0,
    lastError: null,
  };
}

/**
 * Consumes a queued Mouse 2 press into a single frame's jump intent.
 *
 * Press events are latched by the caller until the next animation frame, so a
 * quick press/release between frames is not lost. The queue is cleared when
 * consumed; holding Mouse 2 does not repeat because `mousedown` only queues
 * one press.
 */
export function computeJump(jumpQueued: boolean): {
  jump: boolean;
  jumpQueued: boolean;
} {
  if (jumpQueued) {
    return { jump: true, jumpQueued: false };
  }
  return { jump: false, jumpQueued: false };
}

/**
 * Computes wake/respawn intent from SPACE input and player lifecycle.
 *
 * - SLEEPING or DEAD: SPACE sends a wake/respawn command (consumed so it does
 *   not repeat until Space is released).
 * - ACTIVE or null: no intent.
 *
 * Returns `shouldWake` (true for exactly one frame on press), the consumed
 * `spacePressed` state and the updated `wakeConsumed` state.
 */
export function computeWake(
  lifecycle: LifecycleState | null,
  spacePressed: boolean,
  wakeConsumed: boolean,
): {
  shouldWake: boolean;
  spacePressed: boolean;
  wakeConsumed: boolean;
} {
  let shouldWake = false;
  let nextSpacePressed = spacePressed;
  let nextWakeConsumed = wakeConsumed;

  if (
    (lifecycle === 'sleeping' || lifecycle === 'dead') &&
    spacePressed &&
    !wakeConsumed
  ) {
    shouldWake = true;
    nextWakeConsumed = true;
    nextSpacePressed = false;
  }

  return {
    shouldWake,
    spacePressed: nextSpacePressed,
    wakeConsumed: nextWakeConsumed,
  };
}

/** Returns true only when the local player is active and may fire. */
export function canFireForLifecycle(lifecycle: LifecycleState | null): boolean {
  return lifecycle === 'active';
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

  let renderer: ReturnType<typeof createGameRenderer>;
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

  // FPS is measured over a window and published at the same bounded cadence.
  const fpsMeter = createFpsMeter();

  // Combat state.
  const hud = createCombatHUD();
  hud.setVersion(version);
  const audio = createCombatAudio();
  let selectedWeapon: WeaponId = 'railgun';
  let lastFireTime = 0;
  let predictedRailgunBeam: number | null = null;
  let railgunRecoveryEndMs = 0;
  let localLifecycle: LifecycleState | null = null;
  const FIRE_COOLDOWN_MS = 100; // client-side spam guard; server validates cadence.

  // Jump / wake input state.
  // jumpQueued latches a Mouse 2 press until the next animation frame, so a
  // quick press/release between frames is not lost while walking or standing.
  let jumpQueued = false;
  // spacePressed is edge-detected: true only on the frame Space transitions
  // from released to pressed, so holding Space does not repeat wake requests.
  let spacePressed = false;
  // wakeConsumed suppresses a wake on the frame immediately after a wake
  // command is sent (prevents duplicate respawns). Releasing Space re-arms it.
  let wakeConsumed = false;

  const keyBindings: Readonly<
    Record<string, keyof MovementKeys | 'weapon' | 'wake'>
  > = {
    KeyW: 'forward',
    ArrowUp: 'forward',
    KeyS: 'backward',
    ArrowDown: 'backward',
    KeyA: 'left',
    ArrowLeft: 'left',
    KeyD: 'right',
    ArrowRight: 'right',
    Digit1: 'weapon',
    Digit2: 'weapon',
    Space: 'wake',
  };

  // Tracks which weapon key maps to which weapon id.
  const weaponKeyMap: Readonly<Record<string, WeaponId>> = {
    Digit1: 'railgun',
    Digit2: 'nailgun',
  };

  const setKey = (code: string, pressed: boolean): void => {
    const binding = keyBindings[code];
    if (!binding) {
      return;
    }
    if (binding === 'weapon' && pressed) {
      const weaponId = weaponKeyMap[code];
      if (weaponId) {
        selectedWeapon = weaponId;
        hud.setWeapon(weaponId);
        void client.sendWeaponSelection(weaponId);
      }
      return;
    }
    if (binding === 'wake') {
      if (pressed) {
        spacePressed = true;
      } else {
        spacePressed = false;
        // Releasing Space re-arms wake after it has been consumed.
        wakeConsumed = false;
      }
      return;
    }
    keys[binding as keyof MovementKeys] = pressed;
  };

  // Last known positions of all players (for hit-effect placement).
  const playerPositions = new Map<
    number,
    { x: number; y: number; z: number }
  >();

  function handleFire(): void {
    const now = performance.now();
    if (!canFireForLifecycle(localLifecycle)) {
      return;
    }
    if (now - lastFireTime < FIRE_COOLDOWN_MS) {
      return;
    }
    lastFireTime = now;

    const cameraState = camera.state();
    const aim = cameraForward(cameraState.yaw, cameraState.pitch);
    const aimDirection: { x: number; y: number; z: number } = {
      x: aim[0],
      y: aim[1],
      z: aim[2],
    };
    const viewTick = client.diagnostics.serverTick;

    // Send intention to the authoritative server (never decides the outcome).
    void client.sendFireCommand(selectedWeapon, aimDirection, viewTick);

    // Cosmetic feedback predicted locally.
    const forwardArray: [number, number, number] = [aim[0], aim[1], aim[2]];

    if (selectedWeapon === 'railgun') {
      // Unlock audio on the user gesture and show immediate cosmetic
      // feedback. The server remains authoritative for the hit; the
      // confirmed result reconciles the beam endpoint and skips duplicate
      // sound for the local shooter.
      audio.unlock();
      if (now >= railgunRecoveryEndMs) {
        predictedRailgunBeam = applyPredictedRailgunFeedback(
          renderer,
          audio,
          [
            cameraState.position.x,
            cameraState.position.y,
            cameraState.position.z,
          ],
          forwardArray,
        );
      }
    } else {
      // Nailgun projectile: cosmetic linear movement along the same
      // fire-time eye/aim world ray used by the authoritative server. Do not
      // add shooter velocity: a strafing player's shot must keep a fixed world
      // trajectory instead of tracking the player model.
      const originArray: [number, number, number] = [
        cameraState.position.x,
        cameraState.position.y,
        cameraState.position.z,
      ];
      const velocity = projectileVelocity(
        forwardArray,
        NAILGUN_PROJECTILE_SPEED,
      );
      renderer.spawnProjectile(originArray, velocity, selectedWeapon, 2000);
      audio.playNailgunFire();
    }
  }

  window.addEventListener('keydown', (event) => {
    if (event.code) {
      if (event.code === 'KeyH') {
        renderer.toggleHitboxes();
        return;
      }
      if (keyBindings[event.code]) {
        event.preventDefault();
        setKey(event.code, true);
      }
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
    jumpQueued = false;
    spacePressed = false;
  });

  // Left mouse button fires the selected weapon (replaces SPACE as fire).
  // Right mouse button (button 2) queues a jump. Mouse-up intentionally does
  // not clear the queue: a quick click between frames must still jump.
  canvas.addEventListener('mousedown', (event) => {
    if (event.button === 0) {
      event.preventDefault();
      handleFire();
    } else if (event.button === 2) {
      event.preventDefault(); // suppress context menu on right-click
      jumpQueued = true;
    }
  });
  canvas.addEventListener('contextmenu', (event) => {
    event.preventDefault();
  });

  const stop = (): void => {
    if (stopped) {
      return;
    }
    stopped = true;
    client.close();
    camera.destroy();
    renderer.destroy();
    hud.destroy();
    audio.destroy();
  };
  window.addEventListener('beforeunload', stop);

  void client.connect(serverUrl).catch((error: unknown) => {
    const message = `Multiplayer connection failed: ${formatInitError(error)}`;
    const detail = client.diagnostics.lastError ?? message;
    if (isVersionMismatch(detail) && attemptVersionReload()) {
      debug.lastError =
        'Game version changed on the server; reloading the latest client…';
      return;
    }
    debug.lastError = message;
    showError(message);
  });

  // Wire authoritative combat events to the HUD, audio and renderer.
  // The client never decides a hit — it only renders what the server confirms.
  client.onShotResult((event) => {
    if (event.weaponId !== 'railgun') {
      // Nailgun hits are resolved later by the projectile simulation; its
      // fire-time shotResult is always a miss. Damage events drive feedback.
      return;
    }
    hud.onShotResult(event);
    if (event.shooterId === client.localPlayerId) {
      railgunRecoveryEndMs = performance.now() + RAILGUN_RECOVERY_MS;
      if (predictedRailgunBeam !== null) {
        const updated = renderer.updateBeam(
          predictedRailgunBeam,
          [event.origin.x, event.origin.y, event.origin.z],
          [event.end.x, event.end.y, event.end.z],
          RAILGUN_TRACE_DURATION_MS,
        );
        predictedRailgunBeam = null;
        if (updated) {
          // The local shooter already heard the predicted discharge; avoid
          // doubling the sound when the authoritative result arrives.
          return;
        }
        // The predicted beam expired before confirmation; render the
        // authoritative trace but keep the sound single.
        applyConfirmedShotFeedback(event, renderer, audio, false);
        return;
      }
    }
    // Remote shooters and any unpredicted local shot use the authoritative
    // trace and sound together.
    applyConfirmedShotFeedback(event, renderer, audio);
  });

  client.onProjectileSpawn((event) => {
    if (event.ownerId === client.localPlayerId) {
      return;
    }
    renderer.spawnProjectile(
      [event.position.x, event.position.y, event.position.z],
      [event.velocity.x, event.velocity.y, event.velocity.z],
      event.weaponId,
      2000,
    );
    if (event.weaponId === 'nailgun') {
      audio.playNailgunFire();
    }
  });

  client.onDamageEvent((event) => {
    hud.onDamageEvent(event);
    const targetPos = playerPositions.get(event.targetId);
    if (targetPos) {
      const isKill = event.remainingHealth <= 0;
      renderer.spawnHitEffect(
        [targetPos.x, targetPos.y, targetPos.z],
        isKill ? 'kill' : 'wound',
        400,
      );
    }
    // Local player took damage: update health and play the damage-taken sound.
    if (event.targetId === client.localPlayerId) {
      hud.setHealth(event.remainingHealth);
      audio.playDamageTaken();
    }
  });

  client.onDeathEvent((event) => {
    hud.onDeathEvent(event);
    if (event.playerId === client.localPlayerId) {
      audio.playDeath();
    }
  });

  client.onRespawnEvent((event) => {
    hud.onRespawnEvent(event);
    if (event.playerId === client.localPlayerId) {
      audio.playRespawn();
    }
  });

  client.onPickupEvent((event) => {
    hud.onPickupEvent(event);
    if (event.collectedBy === client.localPlayerId) {
      audio.playPickup();
    }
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
    debug.activeBeams = rendererStats.activeBeams;
    debug.activeProjectiles = rendererStats.activeProjectiles;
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
        existing.aimYaw = player.aimYaw;
      } else {
        debug.players[index] = {
          playerId: player.playerId,
          position: { ...player.position },
          velocity: { ...player.velocity },
          aimYaw: player.aimYaw,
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
    const deltaSeconds = measuredDeltaSeconds(now, lastFrameAt);
    lastFrameAt = now;

    const measuredFps = fpsMeter.sample(now);
    if (measuredFps !== null) {
      hud.setFps(measuredFps);
      debug.fps = measuredFps;
    }

    const sampled = client.sample(now);
    for (const player of sampled) {
      playerPositions.set(player.playerId, { ...player.position });
    }
    const local = sampled.find(
      (player) => player.playerId === client.localPlayerId,
    );
    localLifecycle = local?.lifecycle ?? null;
    if (local) {
      hud.setHealth(local.health);
    }
    const cameraState = camera.update(local?.position ?? null, deltaSeconds);

    // Jump from the queued Mouse 2 press. The queue is consumed even if the
    // button was already released, so quick clicks while walking are not lost.
    const jumpResult = computeJump(jumpQueued);
    jumpQueued = jumpResult.jumpQueued;
    const jump = jumpResult.jump;

    // Wake / respawn from Space (only when sleeping or dead).
    // Active players pressing Space do nothing.
    let shouldWake = false;
    if (
      local &&
      (local.lifecycle === 'sleeping' || local.lifecycle === 'dead') &&
      spacePressed &&
      !wakeConsumed
    ) {
      shouldWake = true;
      wakeConsumed = true;
      spacePressed = false;
    }

    const baseInput = client.session
      ? inputForCameraYaw(keys, cameraState.yaw)
      : DEFAULT_INPUT;
    const input: InputState = {
      ...baseInput,
      jump,
      aimYaw: cameraState.yaw,
    };
    client.setMovementInput(input);

    if (shouldWake) {
      void client.sendWakeCommand();
    }
    updateRenderPlayers(renderPlayers, sampled, client.localPlayerId);

    renderer.resize();
    renderer.render({
      serverTick: client.diagnostics.serverTick,
      camera: cameraState,
      players: renderPlayers,
      scoreboard: sampled.map((player) => ({
        playerId: player.playerId,
        name: player.name,
        score: player.score,
        isLocal: player.playerId === client.localPlayerId,
      })),
      deltaSeconds,
    });
    updateDiagnostics(now, sampled);
    const network = client.diagnostics;
    hud.setConnectionState(debug.connected, network.connectionState);
    requestAnimationFrame(frame);
  };

  requestAnimationFrame(frame);
}

start();
