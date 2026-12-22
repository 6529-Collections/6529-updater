"""Exercise both source layouts against a clean Git commit and disposable applications."""
import hashlib
from pathlib import Path
import runpy
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
SNAPSHOT = ROOT / "snapshot.py"


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def run(*args, refusal=None):
    result = subprocess.run([sys.executable, "-IB", *args], cwd=ROOT,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if refusal is None:
        if result.returncode != 0:
            raise SystemExit(result.stdout)
    elif result.returncode == 0 or refusal not in result.stdout:
        raise SystemExit(f"Expected rejection for {refusal}, got {result.stdout}")


def compare(root, rev, standalone):
    dest = root / "crates/updater-6529"
    names = runpy.run_path(str(ROOT / "verify.py"))["FILES"]
    for name in names:
        if (dest / name).read_bytes() != git("show", f"{rev}:{name}"):
            raise SystemExit(f"Unexpected export of {name}")
    receipt = hashlib.sha256((dest / "SOURCE.sha256").read_bytes()).hexdigest()
    lock = git("show", f"{rev}:Cargo.lock")
    marker = hashlib.sha256(lock).hexdigest() if standalone else "workspace"
    if (dest / "UPSTREAM").read_text(encoding="ascii").splitlines() != [rev, receipt, marker]:
        raise SystemExit("Unexpected commit or digest in UPSTREAM")
    if standalone:
        if (dest / "Cargo.lock").read_bytes() != lock:
            raise SystemExit("Standalone lock differs from the selected commit")
    elif (dest / "Cargo.lock").exists():
        raise SystemExit("Unexpected standalone lock in a workspace")
    print(root.name, rev, receipt, marker)


def exercise():
    revision = git("rev-parse", "HEAD").strip().decode("ascii")
    with TemporaryDirectory() as temp:
        base = Path(temp).resolve()
        workspace = base / "sample workspace"
        standalone = base / "sample standalone"
        workspace.mkdir()
        (workspace / "Cargo.toml").touch()
        (standalone / "src-tauri").mkdir(parents=True)
        (standalone / "src-tauri/Cargo.toml").touch()
        run(SNAPSHOT, "--write", workspace, standalone)
        run(SNAPSHOT, workspace, standalone)
        for root in (workspace, standalone):
            dest = root / "crates/updater-6529"
            compare(root, revision, root == standalone)
            run(dest / "verify.py")
            receipt = dest / "UPSTREAM"
            other = "1" * 40 if revision == "0" * 40 else "0" * 40
            receipt.write_bytes(receipt.read_bytes().replace(revision.encode(), other.encode()))
            run(SNAPSHOT, root, refusal="differs in UPSTREAM")
            run(SNAPSHOT, "--write", root)
            run(SNAPSHOT, root)
            (dest / "src/lib.rs").write_bytes(b"unexpected contents")
            run(dest / "verify.py", refusal="differ from SOURCE.sha256")
            run(SNAPSHOT, root, refusal="src/lib.rs")
            (dest / "extra.rs").touch()
            run(SNAPSHOT, "--write", root, refusal="Unexpected updater input extra.rs")


if __name__ == "__main__":
    exercise()
