"""Check local Markdown links and compare published package facts with the source."""
from pathlib import Path
import json
import re
import runpy
import subprocess
import tomllib
from urllib.parse import unquote, urlsplit


ROOT = Path(__file__).resolve().parents[1]


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def read(name):
    return (ROOT / name).read_text(encoding="utf-8")


def links(paths):
    total = 0
    for name in sorted(paths):
        if not name.endswith(".md"):
            continue
        source = read(name)
        require(source.count("```") % 2 == 0, f"{name} has an open code block")
        for dest in re.findall(r"\]\(([^)\n]+)\)", source):
            url = urlsplit(dest)
            if url.scheme or url.netloc:
                require(url.scheme == "https" and url.hostname, f"{name} needs an HTTPS link")
                continue
            target = ROOT / name
            if url.path:
                target = (target.parent / unquote(url.path)).resolve()
            require(target.is_relative_to(ROOT), f"{name} links outside the repository")
            key = target.relative_to(ROOT).as_posix()
            require(key in paths and target.is_file(), f"{name} has a broken link to {dest}")
            if url.fragment:
                headings = re.findall(r"^#{1,6} (.+)$", read(key), re.MULTILINE)
                anchors = {re.sub(r"[^\w -]", "", h.lower()).replace(" ", "-") for h in headings}
                require(unquote(url.fragment) in anchors, f"{name} has a missing heading in {dest}")
            total += 1
    return total


def audit():
    tracked = subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT)
    paths = set(tracked.decode("utf-8").strip("\0").split("\0"))
    count = links(paths)
    package = tomllib.loads(read("Cargo.toml"))["package"]
    toolchain = tomllib.loads(read("rust-toolchain.toml"))["toolchain"]
    lock = tomllib.loads(read("Cargo.lock"))["package"]
    readme = read("README.md")
    for value in (package["name"], package["version"], toolchain["channel"]):
        require(value in readme, f"README.md needs {value}")
    guide = read("docs/development.md")
    require(package["rust-version"] in guide, "Document the minimum Rust version")
    require(package["license"] == "Apache-2.0" and "Apache License" in read("LICENSE"),
            "Review the license and attribution")
    inventory = read("docs/third-party.md")
    listed = re.findall(r"^\| ([\w-]+) \| ([0-9][^ ]*) \| [^|]+ \|$", inventory, re.MULTILINE)
    locked = [(p["name"], p["version"]) for p in lock if "source" in p]
    require(sorted(listed) == sorted(locked), "Update the third-party inventory for Cargo.lock")

    exports = runpy.run_path(str(ROOT / "verify.py"))["FILES"]
    for name in exports:
        require(name in paths and f"`{name}`" in read("docs/source.md"),
                f"Document the source export of {name}")
    workflow = read(".github/workflows/ci.yml")
    runtime = re.search(r'const RUNTIME_SHA: &str = "([a-f0-9]{64})";', read("tests/runtime.rs"))
    require(runtime and all(runtime[1] in text for text in (workflow, guide)),
            "Use the runtime test digest in both CI and the development guide")
    writer = json.loads(read(".6529-writer.json"))["writer"]
    for name in (".github/workflows/writing.yml", ".github/6529bot.yml", "CONTRIBUTING.md"):
        require(f"v{writer}" in read(name), f"Check the Writer version in {name}")
    print(f"Checked {count} local links, {len(locked)} dependencies and {len(exports)} exported files")


if __name__ == "__main__":
    audit()
