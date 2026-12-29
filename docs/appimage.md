# Replace or recover an AppImage

The `appimage` feature supports user-owned x86-64 Type 2 AppImages on Linux. The library exchanges files in the installation directory. The application chooses when to exit, when to start again and how to tell whether the new version works.

## Before an update

Run as the ordinary user who owns the installation. The real and effective user IDs must match. Use the original, canonical absolute path to the AppImage. Avoid symbolic links in any component of the path.

- The user must own the parent directory and be able to read, write and traverse it. The filesystem must allow execution and atomic exchanges.
- The image must be a regular file with a single link. Its owner needs read and execute permission. Keep special mode bits and group and other write permissions off both the file and the directory.
- Keep enough space for a complete replacement and any earlier copies.

From inside an AppImage, call `running` with the executable’s path relative to the application directory. It checks the runtime paths against the current executable. `AppImage::inspect` checks the location, file and header without creating an update directory. Compare the returned file with its authenticated release record to establish which build it contains.

`open_partial` creates or reopens a user-owned download with mode `0600`. It preserves existing bytes and returns a write-only handle. The caller sets the resume offset. After the download finishes, close the writer. `download` opens the file for reading and checks the header. The full file still has to match its release record.

## From version A to version B

Keep both release records and the state of the attempt in durable application storage. Record enough information to identify the expected pair after a power loss. Recheck eligibility if installation has to wait.

| Point in the update | File at the installed path | Application action |
| --- | --- | --- |
| Before replacement | A | Call `AppImage::open`. If another updater holds the lock, let it finish. |
| After staging | A | In the `install_if` callback, check the current policy and whether the application can proceed. |
| After exchange | B | Let the old process finish its work before it exits. The saved copy is A. |
| After B starts | B | Check that B can use the application’s data and do its work. |
| After B passes | B | Call `confirm(B, A)` to retire the saved copy of A. |

The letters stand for the corresponding `Artifact` records. The library reads and checks the installed and staged files before the exchange. It syncs both directories and checks both files again after the exchange.

`install_if` calls the application once immediately before it proceeds. If permission has changed, return `false`. A declined attempt leaves A at the installed path. If a retry finds a saved candidate, check it again. `install` always permits the exchange once its file checks pass.

The advisory lock coordinates updaters that use this library. Other programs running as the same user retain their access. The callback checks permission at one instant. The application must keep conflicting work from starting until the exchange finishes.

## Recover after an interruption

Start by identifying the file at the installed path. Reopen the installation with `AppImage::open`. It can finish recording an interrupted exchange by matching the digests of both files with the pending exchange name.

| Observation | Response |
| --- | --- |
| A is still installed. | Recheck the release records and policy. Retry only if B is still eligible. |
| B is installed and its health is unknown. | Resume the application’s health checks. Keep A until those checks finish. |
| B failed and A remains eligible. | Check data compatibility and both file records. Call `restore(B, A)`, then relaunch when the application has finished its work. |
| A is already back and B is saved. | A repeat of `restore(B, A)` recognizes this pair. Check A before confirming it. |
| A is prohibited or either file is unknown. | Preserve the copies. Use the application’s manual recovery procedure with a currently authorized release. |

`occupied` reports whether the `previous` entry exists. `can_restore` checks both files against the supplied records. The application must separately authorize rollback under the current policy. Restoring the binary leaves the application’s data unchanged.

## When a third release arrives

If B needs a replacement before the application has confirmed it, the library can exchange B for C while preserving A. It first verifies C at the installed path. It then tries to move A into a numbered slot and make B the new `previous` copy.

Installation can report success even if that last move is incomplete. Release the lock, reopen with `AppImage::open` and check the actual pair against the expected records before restoring or confirming a version.

The library creates an owner-only directory beside the image. Its name starts with `.6529-update-` and ends with the SHA-256 digest of the filename. It can hold `previous` and three older copies, `retained-1` through `retained-3`.

A pending exchange normally uses one of the three slots. With two older copies and one abandoned exchange, the library can still fill the third slot. The exchange name must contain two distinct lowercase SHA-256 digests. Neither digest can match the installed image or the proposed replacement. The library leaves that file in place. A retry of the same exchange reuses its file after checking the contents.

The library keeps at most five recovery files in total, including `previous`. Temporary downloads are separate. If the application stops after moving `previous` to the last slot, two exchange files can remain beside the three older copies. On reopening, the library completes the move only when exactly one exchange matches the installed and saved files. Otherwise it reports an error and leaves the files in place.

When a further exchange would exceed the limit, keep the working copies and use the manual installation path. `confirm` only retires a matching `previous` file.

The [implementation](../src/appimage.rs) includes the recovery rules. The [interruption tests](../tests/appimage.rs) exercise each state. The [runtime test](../tests/runtime.rs) runs the installed images.
