"""Export a committed revision or compare it to one or more consumers."""
import argparse
import runpy
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
checks = runpy.run_path(str(ROOT / "verify.py"))


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def export():
    if git("status", "--porcelain", "--untracked-files=all"):
        raise SystemExit("Commit the canonical updater changes before export")
    rev = git("rev-parse", "HEAD").decode("ascii").strip()
    files = {name: git("show", f"{rev}:{name}") for name in checks["FILES"]}
    pin = checks["receipt"](files)
    files[checks["PIN"]] = pin
    return files, rev, git("show", f"{rev}:Cargo.lock")


def sync(root, write, files, rev, lock):
    root = root.resolve(strict=True)
    dest = root / "crates" / "updater-6529"
    standalone = (root / "src-tauri" / "Cargo.toml").is_file()
    if root == ROOT or not (standalone or (root / "Cargo.toml").is_file()):
        raise SystemExit("Choose a separate product workspace")
    checks["layout"](dest, standalone)
    data = files.copy()
    digest = checks["digest"]
    receipt = digest(files[checks["PIN"]])
    lock_pin = digest(lock) if standalone else "workspace"
    data[checks["REVISION"]] = f"{rev}\n{receipt}\n{lock_pin}\n".encode("ascii")
    if standalone:
        data["Cargo.lock"] = lock
    changed = [name for name, content in data.items()
               if not (dest / name).is_file() or (dest / name).read_bytes() != content]
    if changed and not write:
        raise SystemExit(f"{root.name} differs in " + ", ".join(changed))
    for name in changed:
        path = dest / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data[name])
    checks["verify"](dest)
    print(root.name, "updated" if changed else "matches")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("consumers", type=Path, nargs="+")
    options = parser.parse_args()
    snapshot = export()
    for consumer in options.consumers:
        sync(consumer, options.write, *snapshot)
