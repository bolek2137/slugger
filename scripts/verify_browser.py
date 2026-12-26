#!/usr/bin/env python3
"""Browser WebGL2/regl smoke test for the built SLUGGER client.

Serves client/dist locally and checks Chromium and Firefox with Playwright.
"""

from __future__ import annotations

import argparse
import http.server
import os
import struct
import threading
import zlib
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "client" / "dist"
VERSION_FILE = ROOT / "VERSION"

CHROMIUM_ARGS = [
    "--use-gl=angle",
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
]
FIREFOX_PREFS = {
    "webgl.force-enabled": True,
    "webgl.disabled": False,
    "webgl.enable-webgl2": True,
    "gfx.webrender.software": True,
}


def png_distinct_colors(data: bytes) -> int:
    """Count distinct 8-bit pixel values in a non-interlaced PNG screenshot."""
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("not a PNG")
    pos = 8
    idat = bytearray()
    width = height = bit_depth = color_type = interlace = None
    while pos < len(data):
        length = struct.unpack(">I", data[pos : pos + 4])[0]
        kind = data[pos + 4 : pos + 8]
        chunk = data[pos + 8 : pos + 8 + length]
        pos += 12 + length
        if kind == b"IHDR":
            width, height, bit_depth, color_type, _, _, interlace = struct.unpack(
                ">IIBBBBB", chunk
            )
        elif kind == b"IDAT":
            idat.extend(chunk)
        elif kind == b"IEND":
            break
    if bit_depth != 8 or interlace != 0:
        raise ValueError("unsupported PNG format")
    channels = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[color_type]
    raw = zlib.decompress(bytes(idat))
    stride = width * channels
    prev = bytearray(stride)
    colors: set[bytes] = set()
    off = 0
    for _ in range(height):
        filt = raw[off]
        off += 1
        line = bytearray(raw[off : off + stride])
        off += stride
        if filt == 1:
            for i in range(channels, stride):
                line[i] = (line[i] + line[i - channels]) & 255
        elif filt == 2:
            for i in range(stride):
                line[i] = (line[i] + prev[i]) & 255
        elif filt == 3:
            for i in range(stride):
                a = line[i - channels] if i >= channels else 0
                line[i] = (line[i] + ((a + prev[i]) >> 1)) & 255
        elif filt == 4:
            for i in range(stride):
                a = line[i - channels] if i >= channels else 0
                b = prev[i]
                c = prev[i - channels] if i >= channels else 0
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pr = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                line[i] = (line[i] + pr) & 255
        elif filt != 0:
            raise ValueError(f"unsupported PNG filter {filt}")
        for x in range(0, stride, channels):
            colors.add(bytes(line[x : x + channels]))
        prev = line
    return len(colors)


def start_server() -> tuple[http.server.ThreadingHTTPServer, str]:
    if not DIST.is_dir():
        raise SystemExit(f"missing client build: {DIST} (run npm --prefix client run build)")
    class QuietHandler(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *args: object, **kwargs: object) -> None:
            super().__init__(*args, directory=str(DIST), **kwargs)  # type: ignore[arg-type]

        def log_message(self, *_args: object) -> None:
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), QuietHandler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    return server, f"http://127.0.0.1:{server.server_port}/"


def check_browser(
    playwright: object, name: str, url: str, version: str
) -> tuple[bool, str]:
    launch_kwargs: dict[str, object] = {"headless": True}
    if name == "chromium":
        launch_kwargs["args"] = CHROMIUM_ARGS
    else:
        env = dict(os.environ)
        env.update(
            {
                "LIBGL_ALWAYS_SOFTWARE": "1",
                "EGL_PLATFORM": "surfaceless",
                "GALLIUM_DRIVER": "llvmpipe",
            }
        )
        launch_kwargs["env"] = env
        launch_kwargs["firefox_user_prefs"] = FIREFOX_PREFS

    browser = getattr(playwright, name).launch(**launch_kwargs)
    try:
        page = browser.new_page(viewport={"width": 640, "height": 480})
        console_errors: list[str] = []
        page.on("console", lambda msg: console_errors.append(msg.text) if msg.type == "warning" or msg.type == "error" else None)
        page.goto(url, wait_until="load")
        page.wait_for_function(
            "() => window.__SLUGGER_VERSION__ !== undefined || window.__SLUGGER_WEBGL2_ERROR__ !== undefined",
            timeout=15000,
        )
        reported_version = page.evaluate("() => window.__SLUGGER_VERSION__")
        webgl_error = page.evaluate("() => window.__SLUGGER_WEBGL2_ERROR__")
        error_text = page.locator("#error").inner_text().strip()
        if webgl_error:
            return False, f"WebGL2 init failed: {webgl_error} (UI error: {error_text[:200]!r})"
        if reported_version != version:
            return False, f"version mismatch: reported {reported_version!r}, expected {version!r}"
        canvas = page.locator("#scene")
        screenshot = canvas.screenshot()
        colors = png_distinct_colors(screenshot)
        if colors < 2:
            return False, f"scene canvas appears blank ({colors} distinct color)"
        return True, f"version={reported_version}, browser={browser.version}, canvas colors={colors}, console warnings={len(console_errors)}"
    finally:
        browser.close()


def check_error_ui(playwright: object, url: str) -> tuple[bool, str]:
    browser = playwright.chromium.launch(headless=True, args=CHROMIUM_ARGS)
    try:
        page = browser.new_page()
        page.add_init_script(
            "HTMLCanvasElement.prototype.getContext = function() { return null; };"
        )
        page.goto(url, wait_until="load")
        page.wait_for_function("() => window.__SLUGGER_WEBGL2_ERROR__ !== undefined", timeout=10000)
        error_text = page.locator("#error").inner_text().strip()
        if not error_text or not page.locator("#error").is_visible():
            return False, "error element missing or not visible when WebGL2 is unavailable"
        return True, f"error UI displayed: {error_text[:160]!r}"
    finally:
        browser.close()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--report-only",
        action="store_true",
        help="print results without failing on Chromium/Firefox errors",
    )
    args = parser.parse_args()
    version = VERSION_FILE.read_text(encoding="utf-8").strip()

    server, url = start_server()
    try:
        results: dict[str, tuple[bool, str]] = {}
        with sync_playwright() as playwright:
            for name in ("chromium", "firefox"):
                try:
                    results[name] = check_browser(playwright, name, url, version)
                except Exception as exc:  # noqa: BLE001 - browser harness reports failures
                    results[name] = (False, f"browser launch/check error: {str(exc)[:300]}")
            results["error-ui"] = check_error_ui(playwright, url)
    finally:
        server.shutdown()

    for name, (ok, detail) in results.items():
        print(f"{name}: {'PASS' if ok else 'FAIL'} - {detail}")

    if not args.report_only and not all(ok for ok, _ in results.values()):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
