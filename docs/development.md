# Build and test 6529 Updater

Use Git, [Rustup](https://rustup.rs/) and Python 3.11 or later. The repository selects Rust 1.96.0 with Clippy and rustfmt. The crate declares Rust 1.85 as its minimum. The Python tools use the standard library.

## Run the portable checks

Run these commands at the repository root. On Windows, use `python` in place of `python3`. On x86-64 Linux, the all-features run includes AppImage tests. Use an ordinary account and an executable, writable temporary directory on a filesystem that supports atomic exchange.

```sh
cargo fmt --all -- --check
cargo build --locked --all-features
cargo test --locked
cargo test --locked --all-features
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo doc --locked --all-features --no-deps
cargo run --locked --example stage
python3 -IB -m unittest discover -s tests -v
python3 -IB scripts/check_docs.py
```

The [example](../examples/stage.rs) accepts the exact package and rejects one with an extra byte. The [portable tests](../tests/portable.rs) also cover interrupted reads, file offsets, invalid destinations and ambiguous packages. The [export tests](../tests/test_snapshot.py) use disposable application directories.

### Compare an export with a commit

From a clean, committed checkout, run `python3 -IB scripts/check_export.py`. The [export check](../scripts/check_export.py) creates two temporary applications. The workspace keeps its own lockfile. The standalone copy receives the library’s lockfile. Each output line gives the layout, commit, receipt digest and lock marker. The check also verifies rejection of a changed commit, altered source and an unexpected file.

### Check the minimum Rust version

To check the minimum Rust version, install the minimal 1.85.0 toolchain and run `cargo +1.85.0 test --locked --all-features`. Leave [rust-toolchain.toml](../rust-toolchain.toml) on the development version.

## Exercise Linux recovery

Run as an ordinary user on x86-64 Linux. Choose a temporary directory on a writable filesystem that permits execution and supports atomic exchange. With `--all-features` the [AppImage tests](../tests/appimage.rs) exercise locking, interruptions, rollback, repeated replacements and full recovery storage. On other operating systems the portable tests still run.

### Run the actual AppImage fixture

The [runtime test](../tests/runtime.rs) builds two local AppImages with a small test program inside. It launches three times at a path containing spaces, first to install the new image, then to restore the old one, then to confirm the restoration. Both test images use the same upstream runtime.

Install `mksquashfs` from `squashfs-tools` and use a shell with `curl` and `sha256sum`. From the repository root, run these commands in Bash.

```bash
set -euo pipefail
work=$(mktemp -d)
export APPIMAGE_RUNTIME="$work/runtime-x86_64"
curl --fail --location --proto '=https' --proto-redir '=https' \
  --output "$APPIMAGE_RUNTIME" \
  https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
echo "2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d  $APPIMAGE_RUNTIME" | sha256sum --check
APPIMAGE_EXTRACT_AND_RUN=1 cargo test --locked --all-features --test runtime -- --ignored --exact round_trip
```

This runs the [extraction path](https://docs.appimage.org/user-guide/troubleshooting/fuse.html). On a machine with working FUSE, repeat the test with mounting enabled.

```bash
unset APPIMAGE_EXTRACT_AND_RUN
cargo test --locked --all-features --test runtime -- --ignored --exact round_trip
```

Look for `test round_trip ... ok` in each run. The ordinary suite lists two ignored tests. `round_trip` needs the external runtime. It invokes `inside` from within each image. Running `inside` directly loses the runtime context it checks.

The fixture exercises file replacement and launch. Each application still needs to test its own signed releases, installer permissions, startup checks and recovery from a failed start.

## Check dependencies and writing

Use the versions in [CI](../.github/workflows/ci.yml) and the [writing workflow](../.github/workflows/writing.yml).

```sh
cargo install cargo-deny --version =0.20.2 --locked
cargo deny --locked check sources licenses
cargo deny --locked check advisories bans
6529-writer check
```

When a dependency changes, compare the [lockfile](../Cargo.lock) with the [dependency policy](../deny.toml). Update the [third-party inventory](third-party.md) in the same pull request.
