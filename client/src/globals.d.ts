declare const __SLUGGER_VERSION__: string;

interface Window {
  /** Set on successful startup to the product version from root VERSION. */
  __SLUGGER_VERSION__?: string;
  /** Set on WebGL 2 / regl initialization failure to a human-readable message. */
  __SLUGGER_WEBGL2_ERROR__?: string;
}
