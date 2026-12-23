# Pin the source in an application

An application can keep a reviewed copy of `updater-6529` in its own repository. The export records which commit supplied the code, which bytes it contains and which lockfile the consumer uses. Each application decides when to adopt a new revision.

## Review an export

Start from a clean checkout of the updater commit you intend to review. Use a separate, disposable checkout of the application for the first export. Run the following commands at the root of the updater repository. Replace `../application` with the application checkout.

```sh
git rev-parse HEAD
python3 -IB snapshot.py --write ../application
python3 -IB snapshot.py ../application
git -C ../application diff -- crates/updater-6529
git -C ../application status --short -- crates/updater-6529
```

Without `--write`, [snapshot.py](../snapshot.py) compares the application with the selected commit and stops on a difference. With `--write`, it writes changed files under `crates/updater-6529`. It can replace local edits there. It reads the source files from Git and refuses to export a checkout with pending changes or untracked files outside ignored paths.

Review new files as well as the diff. Update the application’s path dependency and lockfile separately if needed. Run its build and update tests with the reviewed lockfile before accepting a change.

## Read the receipts

[verify.py](../verify.py) defines the export in `FILES`. The eight files are `Cargo.toml`, `rustfmt.toml`, `src/lib.rs`, `src/appimage.rs`, `tests/appimage.rs`, `tests/runtime.rs`, `LICENSE` and `verify.py`.

| File | Contents |
| --- | --- |
| `SOURCE.sha256` | One SHA-256 digest per file, in export order. Each line contains the lowercase digest, two spaces, the path and a newline. |
| `UPSTREAM`, line 1 | The 40-character Git commit ID. |
| `UPSTREAM`, line 2 | The SHA-256 digest of the complete `SOURCE.sha256` file. |
| `UPSTREAM`, line 3 | The word `workspace` or the SHA-256 digest of the exported `Cargo.lock`. |

A consumer with `src-tauri/Cargo.toml` receives the standalone library lockfile. Other consumers must have a root `Cargo.toml` and use their own workspace lock. The `workspace` marker records that choice. Review and pin the application’s own lockfile separately. See [Add the library](integration.md#add-the-library) for a path dependency example.

## Check a copy later

From the application checkout, run the copy’s verifier after reviewing the script.

```sh
python3 -IB crates/updater-6529/verify.py
```

The verifier checks the file layout, file digests, receipt fields and format of the commit ID. To establish which commit supplied the files, compare the copy against an independently reviewed checkout using `snapshot.py` without `--write`. A consistent set of local receipts alone cannot establish that history.

A documentation-only change can produce a new commit ID with the same eight file digests. Compare against the commit the application selected. Keep that pin until the application deliberately adopts another revision.

## Include the attribution

The export includes the [license](../LICENSE). When you distribute an application that includes this library, carry the attribution from [NOTICE](../NOTICE) in the application’s own notices. Keep those notices outside `crates/updater-6529`. The verifier rejects extra files in that directory.

[Export tests](../tests/test_snapshot.py) · [Integration guide](integration.md)
