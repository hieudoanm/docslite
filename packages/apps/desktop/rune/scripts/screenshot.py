#!/usr/bin/env python3
"""Capture a docslite Compass window to a PNG screenshot.

Finds the on-screen window owned by the app (by process-name substring),
launches the app with optional db/collection/filter arguments if it isn't
running, waits for the window, captures just the window via
desktop/active apps' window list and the CoreGraphics window-list API.

Requires macOS Screen Recording permission for the host terminal. Run with:

    uv run --with pyobjc-framework-Quartz python3 scripts/screenshot.py OUT.png \
        [--db PATH] [--collection NAME] [--filter JSON] [--binary PATH] [--wait SECS]

Examples:

    # welcome screen (no database)
    uv run --with pyobjc-framework-Quartz python3 scripts/screenshot.py screenshots/00-welcome.png

    # a database open on a collection, first document selected
    uv run --with pyobjc-framework-Quartz python3 scripts/screenshot.py screenshots/01-users.png \
        --db /tmp/demo.docslite --collection users

    # with a filter applied
    uv run --with pyobjc-framework-Quartz python3 scripts/screenshot.py screenshots/02-filter.png \
        --db /tmp/demo.docslite --collection users --filter '{"age":{"$gt":30}}'
"""

import argparse
import subprocess
import sys
import time
from pathlib import Path

import Quartz
from CoreFoundation import CFURLCreateWithFileSystemPath, kCFURLPOSIXPathStyle

APP_DIR = Path(__file__).resolve().parent.parent
DEFAULT_BINARY = APP_DIR / "target" / "release" / "docslite-compass"
BUNDLED_BINARY = Path("/Applications/docslite Compass.app/Contents/MacOS/docslite-compass")
# Process-name substring used to find the window (matches both the cargo
# binary `docslite-compass` and the bundled app's executable).
OWNER_MATCH = "docslite"


def find_window(owner_match: str, min_width: int = 400):
    """Return (window_id, bounds_dict) for the largest matching on-screen window."""
    wins = Quartz.CGWindowListCopyWindowInfo(
        Quartz.kCGWindowListOptionOnScreenOnly, Quartz.kCGNullWindowID
    )
    best = None
    for w in wins:
        owner = w.get("kCGWindowOwnerName") or ""
        if owner_match.lower() not in owner.lower():
            continue
        if (w.get("kCGWindowLayer") or 0) != 0:
            continue
        bounds = w.get("kCGWindowBounds") or {}
        if bounds.get("Width", 0) < min_width:
            continue
        if best is None or bounds.get("Width", 0) > best[1].get("Width", 0):
            best = (w["kCGWindowNumber"], bounds)
    return best


def capture(window_id: int, out: Path) -> None:
    """Render just `window_id` (no shadow, native resolution) to `out`."""
    image = Quartz.CGWindowListCreateImage(
        Quartz.CGRectNull,
        Quartz.kCGWindowListOptionIncludingWindow,
        window_id,
        Quartz.kCGWindowImageBoundsIgnoreFraming | Quartz.kCGWindowImageShouldBeOpaque,
    )
    if image is None:
        sys.exit("error: CGWindowListCreateImage returned nil (Screen Recording permission?)")
    out.parent.mkdir(parents=True, exist_ok=True)
    url = CFURLCreateWithFileSystemPath(None, str(out), kCFURLPOSIXPathStyle, False)
    dest = Quartz.CGImageDestinationCreateWithURL(url, "public.png", 1, None)
    Quartz.CGImageDestinationAddImage(dest, image, None)
    if not Quartz.CGImageDestinationFinalize(dest):
        sys.exit(f"error: failed to write {out}")


def launch(binary: Path, argv: list[str]) -> subprocess.Popen:
    cmd = [str(binary), *argv]
    # The app takes db/collection/filter as positional args (see main.rs).
    return subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("output", type=Path, help="PNG path to write")
    ap.add_argument("--db", help="docslite database path to open")
    ap.add_argument("--collection", help="collection to select")
    ap.add_argument("--filter", help="filter JSON for the query bar")
    ap.add_argument("--binary", type=Path, default=None, help="app binary (default: release build, else bundled .app)")
    ap.add_argument("--wait", type=float, default=15.0, help="seconds to wait for the window")
    ap.add_argument("--keep", action="store_true", help="leave the app running after capture")
    args = ap.parse_args()

    binary = args.binary or (DEFAULT_BINARY if DEFAULT_BINARY.exists() else BUNDLED_BINARY)
    if not binary.exists():
        sys.exit(f"error: no app binary at {binary}; run cargo build --release or scripts/install-local.sh")

    argv = []
    if args.db:
        argv.append(args.db)
    if args.collection:
        argv.append(args.collection)
    if args.filter:
        argv.append(args.filter)

    proc = launch(binary, argv)
    try:
        deadline = time.monotonic() + args.wait
        window = None
        while time.monotonic() < deadline:
            window = find_window(OWNER_MATCH)
            if window:
                break
            if proc.poll() is not None:
                sys.exit(f"error: app exited early (code {proc.returncode})")
            time.sleep(0.25)
        if not window:
            sys.exit(f"error: no '{OWNER_MATCH}' window appeared within {args.wait}s")
        # Give the first frame/layout a moment to settle.
        time.sleep(0.75)
        window = find_window(OWNER_MATCH) or window
        capture(window[0], args.output)
        print(f"wrote {args.output} ({window[1].get('Width')}x{window[1].get('Height')} pt window)")
    finally:
        if not args.keep and proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=3)
            except subprocess.TimeoutExpired:
                proc.kill()


if __name__ == "__main__":
    main()
