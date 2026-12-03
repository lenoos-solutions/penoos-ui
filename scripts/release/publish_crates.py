#!/usr/bin/env python3
"""Release helper for the publishable workspace crates.

Subcommands:
  check     validate metadata and the workspace dependency graph (no build, no network)
  order     print the publishable crates in publish order (dependencies first)
  package   run `cargo package --no-verify` for every publishable crate
  publish   publish in order; skip versions already on crates.io; wait for the index

`publish` reads the token from CARGO_REGISTRY_TOKEN, which cargo also reads.
Stdlib only. Needs Python 3.9 or newer and cargo.
See docs/architecture/drafts/31-cicd-and-release.md.
"""

import argparse
import json
import subprocess
import sys
import time
import urllib.error
import urllib.request

INDEX = "https://index.crates.io"
USER_AGENT = "penoos-ui-release (github.com/lenoos-solutions/penoos-ui)"
INDEX_WAIT_SECONDS = 900
INDEX_POLL_SECONDS = 15


def workspace_metadata():
    out = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    return json.loads(out)


def is_publishable(package):
    publish = package.get("publish")
    return publish is None or len(publish) > 0


def publishable_packages(meta):
    return {p["name"]: p for p in meta["packages"] if is_publishable(p)}


def runtime_deps(package):
    """Normal and build dependencies. Dev-dependencies are stripped from published manifests."""
    return [d for d in package["dependencies"] if d.get("kind") in (None, "build")]


def check(meta):
    problems = []
    crates = publishable_packages(meta)
    all_names = {p["name"] for p in meta["packages"]}
    for name, package in sorted(crates.items()):
        for field in ("description", "repository"):
            if not package.get(field):
                problems.append(f"{name}: missing `{field}`")
        if not (package.get("license") or package.get("license_file")):
            problems.append(f"{name}: missing `license`")
        for dep in runtime_deps(package):
            if dep["name"] not in all_names:
                continue
            if dep.get("path") and dep.get("req") in (None, "*"):
                problems.append(f"{name}: path dependency `{dep['name']}` has no version")
            if dep["name"] not in crates:
                problems.append(f"{name}: depends on `{dep['name']}`, which is not publishable")
    try:
        publish_order(meta)
    except ValueError as error:
        problems.append(str(error))
    if problems:
        for problem in problems:
            print(f"error: {problem}", file=sys.stderr)
        return 1
    print(f"ok: {len(crates)} publishable crates, metadata complete, dependency graph acyclic")
    return 0


def publish_order(meta):
    """Kahn's algorithm over workspace dependencies. Ties break by name for a stable order."""
    crates = publishable_packages(meta)
    deps = {
        name: {d["name"] for d in runtime_deps(p) if d["name"] in crates and d["name"] != name}
        for name, p in crates.items()
    }
    remaining = {name: set(ds) for name, ds in deps.items()}
    order = []
    while remaining:
        ready = sorted(name for name, ds in remaining.items() if not ds)
        if not ready:
            cycle = sorted(remaining)
            raise ValueError(f"dependency cycle among publishable crates: {', '.join(cycle)}")
        for name in ready:
            order.append(name)
            del remaining[name]
        for ds in remaining.values():
            ds.difference_update(ready)
    return order


def index_path(name):
    n = name.lower()
    if len(n) == 1:
        return f"1/{n}"
    if len(n) == 2:
        return f"2/{n}"
    if len(n) == 3:
        return f"3/{n[0]}/{n}"
    return f"{n[:2]}/{n[2:4]}/{n}"


def is_on_registry(name, version):
    """The sparse index is what cargo reads, so it is the source of truth for dependencies."""
    request = urllib.request.Request(f"{INDEX}/{index_path(name)}", headers={"User-Agent": USER_AGENT})
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            body = response.read().decode("utf-8")
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return False
        raise
    for line in body.splitlines():
        if line and json.loads(line).get("vers") == version:
            return True
    return False


def wait_for_index(name, version):
    deadline = time.monotonic() + INDEX_WAIT_SECONDS
    while time.monotonic() < deadline:
        if is_on_registry(name, version):
            return
        time.sleep(INDEX_POLL_SECONDS)
    raise RuntimeError(f"{name} {version} did not appear in the crates.io index in time")


def version_of(meta, name):
    return next(p["version"] for p in meta["packages"] if p["name"] == name)


def package(meta, allow_dirty):
    names = publish_order(meta)
    args = ["cargo", "package", "--no-verify", "--locked"]
    if allow_dirty:
        args.append("--allow-dirty")
    for name in names:
        args += ["-p", name]
    print(f"packaging {len(names)} crates", flush=True)
    return subprocess.run(args).returncode


def publish(meta):
    for name in publish_order(meta):
        version = version_of(meta, name)
        if is_on_registry(name, version):
            print(f"skip {name} {version}: already on crates.io", flush=True)
            continue
        print(f"publish {name} {version}", flush=True)
        result = subprocess.run(["cargo", "publish", "--locked", "-p", name])
        if result.returncode != 0:
            print(f"error: cargo publish failed for {name} {version}; rerun to resume", file=sys.stderr)
            return result.returncode
        wait_for_index(name, version)
        print(f"published {name} {version}", flush=True)
    return 0


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("check", help="validate metadata and the dependency graph")
    sub.add_parser("order", help="print publish order")
    package_parser = sub.add_parser("package", help="package every publishable crate")
    package_parser.add_argument("--allow-dirty", action="store_true", help="local use only")
    sub.add_parser("publish", help="publish in order, resumable")
    args = parser.parse_args(argv)

    meta = workspace_metadata()
    if args.command == "check":
        return check(meta)
    if args.command == "order":
        for name in publish_order(meta):
            print(name)
        return 0
    if args.command == "package":
        return package(meta, args.allow_dirty)
    return publish(meta)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
