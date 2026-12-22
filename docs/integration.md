# Check and stage a package

An application first verifies the signed release list and decides which
versions it accepts. It passes the library the length and SHA-256 digest
from a single entry in that list. A digest calculated from the download
itself cannot establish who authorized the release.

## Add the library

After [copying the source](source.md), a package at the root of an
application can use this entry in `Cargo.toml`.

```toml
[dependencies]
updater-6529 = { version = "=0.1.0", path = "crates/updater-6529" }
```

Set the path relative to the manifest that declares the dependency.
Add `features = ["appimage"]` to that entry for Linux AppImage support.
Rust code imports the crate as `updater_6529`.

## Select one entry

Filter by all the fields the application uses to distinguish packages.
These can include the product, channel, version, operating system, processor
and installer format. `unique` returns `Some(entry)` for exactly one match.
It returns `None` if the filter matches nothing or finds a second match.

Stop on either outcome that yields `None`. Choosing the first entry would
make the result depend on list order.

## Prepare a fresh file

Use a directory the application controls. Create a new file for each
attempt, open it for reading and writing and leave the cursor at zero.
Keep the installed program separate. The [runnable example](../examples/stage.rs)
shows the complete file lifecycle.

```rust
use std::fs::File;
use std::io::{self, Read};
use updater_6529::Artifact;

fn stage_download(
    download: impl Read,
    destination: &File,
    bytes: u64,
    sha256: &str,
) -> io::Result<bool> {
    let expected = Artifact { size: bytes, sha256 };
    expected.stage(download, destination)
}
```

The input must end at the package boundary. Set a download timeout in the
application. Checking for an extra byte can block if the reader stays open.

| Result | Meaning | Next step |
| --- | --- | --- |
| `Ok(true)` | The file has the expected nonzero length and digest after the library synced and reread it. | Check the release policy again before installation. |
| `Ok(false)` | A size, digest or destination check failed. | Reject this attempt. Discard only the scratch file this attempt created. |
| `Err(error)` | An I/O operation failed. The destination can contain part or all of the download. | Keep the installed version in place. Diagnose the error before retrying with a fresh file. |

`stage` copies at most the declared length, probes the input for another byte,
flushes and syncs the destination, rewinds it and calls `matches`. A successful
read leaves the cursor at the end. Seek back to zero before rereading the file.
The caller owns the file on every return path.

## Check an existing file

- `measure` reads from the current position to the end of the stream and
  returns the length and lowercase hexadecimal SHA-256 digest. It retries an
  interrupted read.
- `Artifact::matches` reads from the current position. It limits the read to
  the declared size plus one byte, capped at `u64::MAX`. Empty input fails
  even when the expected size is zero.

Bound the size before allocating space. Protect the path and open file from
other writers between verification and use. If the application must reopen
the path, check the actual file it passes to the installer.

## Check a Debian package

After checking the file, pass the control fields from `dpkg-deb` to
`Debian::parse`. A valid input looks like this.

```text
Package: example
Architecture: amd64
Version: 1:2.0.0-1
```

Each field must occur exactly once and have a nonempty value. Field names
are case insensitive. The parser trims the values and preserves the version
string, including its epoch. It ignores other fields. Compare all three
values with the expected package before handing it to the package manager.

## Decide when to install

Recheck the current release, the proposed replacement and the application’s
workload after any wait. A valid download can belong to a version the
application now refuses. If the application cannot make that decision,
leave the installed program in place.

The portable API ends at file and metadata checks. Each application supplies
its Windows, macOS or Debian installer and its own recovery policy. For a
personal Linux AppImage, see [AppImage recovery](appimage.md).

[Portable API source](../src/lib.rs) · [Portable tests](../tests/portable.rs)
