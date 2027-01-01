#!/usr/bin/env python3
"""Compile the TSX interface (App.tsx) with nshs into DIRECTORY/interface.nshc.

The binaries embed the file when OMASEND_BUNDLE names the directory at compile
time. No NSH CLI is needed: the compiler is a program of ext/omasend, so it and
the binaries have the same NSH and nshs. What it writes runs on every target. It
has native code too, which a binary takes only when its nshs was built alike: pass
the --release and --target the binary is built with (this machine must be able to
run that target). Any other binary runs the same interface without that code.
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "ext/omasend/Cargo.toml"


def crates():
    """The locked crates by name and version: where Cargo has their sources."""
    metadata = json.loads(subprocess.run(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--all-features", "--manifest-path", str(MANIFEST)],
        check=True, capture_output=True, text=True, encoding="utf-8").stdout)
    return {(package["name"], package["version"]): Path(package["manifest_path"]).parent
            for package in metadata["packages"]}


def install_modules(home, sources):
    """Put the nshms that export TSX where nsh.lock says an NSH home has them."""
    lock = json.loads((ROOT / "nsh.lock").read_text(encoding="utf-8"))
    for package in lock["packages"]:
        if "path" in package or not package.get("exports"):
            continue
        source = sources.get((package["name"], package["version"]))
        if source is None:
            raise SystemExit(f"nsh.lock has {package['name']} {package['version']}, Cargo.lock another version")
        shutil.copytree(source, home / "nshms" / package["dir"])


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("-o", "--output", required=True, type=Path, metavar="DIRECTORY")
    parser.add_argument("--target", help="Rust target to build the compiler for (default: this machine's)")
    parser.add_argument("--release", action="store_true", help="for binaries built with --release")
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    app = json.loads((ROOT / "nsh.json").read_text(encoding="utf-8"))
    sources = crates()
    version = next(version for name, version in sources if name == "omasend")
    info = {"id": app["id"], "name": app["name"], "version": version, "build": None, "development": False}
    with tempfile.TemporaryDirectory(prefix="omasend-interface-") as home:
        install_modules(Path(home), sources)
        environment = dict(os.environ, NSH_HOME=home)
        # Nothing to embed yet: the compiler makes it.
        environment.pop("OMASEND_BUNDLE", None)
        subprocess.run(
            ["cargo", "run", "--locked", "--manifest-path", str(MANIFEST), "--no-default-features",
             "--features", "compile-interface", "--bin", "omasend-compile-interface",
             *(["--release"] if args.release else []),
             *(["--target", args.target] if args.target else []), "--",
             str(ROOT / "App.tsx"), str(output / "interface.nshc"), json.dumps(info)],
            cwd=ROOT, env=environment, check=True)
    print(output / "interface.nshc")


if __name__ == "__main__":
    main()
