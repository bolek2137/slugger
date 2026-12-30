declare const __SLUGGER_VERSION__: string;

interface SluggerDebugPlayer {
  playerId: number;
  position: { x: number; y: number; z: number };
  velocity: { x: number; y: number; z: number };
  aimYaw: number;
}

interface SluggerDebugState {
  connected: boolean;
  localPlayerId: number | null;
  serverTick: number;
  snapshotSequence: number;
  interpolationBufferSize: number;
  serverUrl: string;
  tickRate: number;
  snapshotRate: number;
  protocolVersion: number;
  players: SluggerDebugPlayer[];
  drawCalls: number;
  playerInstances: number;
  /** Number of live railgun traces currently being rendered. */
  activeBeams: number;
  /** Number of live cosmetic nailgun projectiles. */
  activeProjectiles: number;
  /** CPU time spent in the renderer for the most recent frame. */
  frameCpuMs: number;
  /** Latest windowed frames-per-second measurement. */
  fps: number;
  lastError: string | null;
}

interface Window {
  /** Set on successful startup to the product version from root VERSION. */
  __SLUGGER_VERSION__?: string;
  /** Set on WebGL 2 / regl initialization failure to a human-readable message. */
  __SLUGGER_WEBGL2_ERROR__?: string;
  /** Read-only runtime diagnostics used by browser/multiplayer verification. */
  __SLUGGER_GAME__?: SluggerDebugState;
}
