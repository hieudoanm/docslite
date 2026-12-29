#!/usr/bin/env python3
"""End-to-end capture for Docslite Desktop.

Runs the debug binary headlessly — Rune's ``--snap`` renders the view tree
offscreen to PNG at a virtual timestamp, so no window, no Screen Recording
permission, and no real display are needed. A throwaway demo database is
created with the docslite CLI when missing (mock documents only).

    python3 e2e/capture.py            # uses target/debug/docslite-compass

Scenarios mirror the app's deep-link args (see src/main.rs):

    01-welcome     no database
    02-database    demo db open, collections sidebar
    03-collection  users collection, first document in the JSON editor
    04-filter      {"age":{"$gt":30}} filter applied

Output: e2e/screenshots/{light,dark}/NN-name.png
"""

import argparse
import json
import os
import subprocess
import sys
from pathlib import Path

APP_DIR = Path(__file__).resolve().parent.parent
REPO_ROOT = APP_DIR.parents[3]
E2E_DIR = Path(__file__).resolve().parent
SHOTS = E2E_DIR / "screenshots"
DEFAULT_BINARY = APP_DIR / "target" / "debug" / "docslite-compass"
DOCSLITE_CLI = REPO_ROOT / "target" / "release" / "docslite"
DEMO_DB = Path("/tmp/docslite-e2e.docslite")

SCENARIOS = [
    ("01-welcome", []),
    ("02-database", [str(DEMO_DB)]),
    ("03-collection", [str(DEMO_DB), "users"]),
    ("04-filter", [str(DEMO_DB), "users", '{"age":{"$gt":30}}']),
]

SIZE = "1280x800"  # AppSpec window size (main.rs)
SCALE = "2"
AT = "2"


def ensure_demo_db() -> None:
    if DEMO_DB.exists():
        return
    cli = DOCSLITE_CLI if DOCSLITE_CLI.exists() else Path.home() / ".local" / "bin" / "docslite"
    if not cli.exists():
        sys.exit(f"error: no docslite CLI at {cli}; build it or install docslite")
    DEMO_DB.unlink(missing_ok=True)
    docs = [
        {"name": "Ada Lovelace", "age": 36, "city": "London"},
        {"name": "Grace Hopper", "age": 85, "city": "Arlington"},
        {"name": "Alan Turing", "age": 41, "city": "Manchester"},
        {"name": "Katherine Johnson", "age": 101, "city": "White Plains"},
    ]
    for doc in docs:
        subprocess.run(
            [str(cli), "--db", str(DEMO_DB), "insert", "users", json.dumps(doc)],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )


def run_scenario(binary: Path, theme: str, name: str, app_args: list[str]) -> bool:
    env = dict(os.environ)
    env["RUNE_THEME"] = theme
    out = SHOTS / theme / f"{name}.png"
    out.parent.mkdir(parents=True, exist_ok=True)
    cmd = [
        str(binary),
        "--snap", str(out),
        "--at", AT,
        "--size", SIZE,
        "--scale", SCALE,
        *app_args,
    ]
    proc = subprocess.run(cmd, env=env, capture_output=True, text=True, timeout=120)
    if proc.returncode != 0 or not out.exists():
        print(f"FAIL {theme}/{name}: rc={proc.returncode}\n{proc.stderr[-800:]}")
        return False
    print(f"shot {out}")
    return True


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--theme", choices=["light", "dark", "both"], default="both")
    ap.add_argument("--scenario", help="run scenarios whose name starts with this")
    args = ap.parse_args()

    binary = DEFAULT_BINARY
    if not binary.exists():
        sys.exit(f"error: no binary at {binary}; run `cargo build` first")

    ensure_demo_db()
    themes = ["light", "dark"] if args.theme == "both" else [args.theme]
    results = []
    for theme in themes:
        for name, app_args in SCENARIOS:
            if args.scenario and not name.startswith(args.scenario):
                continue
            results.append(run_scenario(binary, theme, name, app_args))

    ok = all(results)
    print(f"\n{'PASS' if ok else 'FAIL'}: {sum(results)}/{len(results)} scenarios")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
