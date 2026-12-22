# 6529 Updater

6529 Updater is a Rust library for verifying software updates. An application
selects a package from a signed release list it trusts. The library writes
the package to a new file, reads it back and checks its size and SHA-256
digest against the selected entry.

While the package downloads, the publisher can withdraw the release or the
application can start work that a restart would interrupt. For a Linux
AppImage, `install_if` lets the application check the release policy and its
workload again immediately before the file exchange.

For a user-owned x86-64 AppImage, the replacement takes the original path
while the running process continues to use the old image. The next launch
uses the replacement. The application can restore the previous image if
the new version fails its health checks and the earlier version remains
eligible.

## What the library checks

| Operation | What the library does | What the application decides |
| --- | --- | --- |
| Select a package | Returns a match only when exactly one entry qualifies. | Which release list to trust and which entries fit the machine. |
| Prepare the file | Checks the length, syncs the file and verifies its contents on readback. | Where to download it and how much storage to allow. |
| Check a Debian package | Reads the package name, architecture and version from control fields. | Which values to accept and how to run the installer. |
| Replace an AppImage | Checks both files, exchanges their names and verifies the result. | Whether the release is still eligible and when to restart. |
| Recover an AppImage | Checks the installed and saved copies before restoring the earlier one. | Whether the earlier version is still allowed and can read the current data. |

Applications verify signatures, enforce release policy and decide when an
update has succeeded. This repository contains the shared library, its tests
and tools for copying a reviewed revision into an application.

## Try it

With [Rustup](https://rustup.rs/) installed, run these commands from the
repository root. The repository selects Rust 1.96.0.

```sh
cargo test --locked
cargo run --locked --example stage
```

The [example](examples/stage.rs) stages a small local file twice. The
second copy has one extra byte. The program prints both results and
removes its temporary files.

```text
Exact package accepted: true
Package with an extra byte accepted: false
```

## Use the library

The crate builds from source. Its [manifest](Cargo.toml) sets
`publish = false`. Use a local Cargo path dependency or copy the source
into an application.

- [Check and stage a package](docs/integration.md) covers the Rust API and
  what to do when a check fails.
- [Replace or recover an AppImage](docs/appimage.md) follows one installation
  through an interruption, a restart and a rollback.
- [Pin the source in an application](docs/source.md) explains how to review
  an export and compare it with a specific commit.
- [Build and test](docs/development.md) covers portable checks, Linux tests
  and the two ways to run the AppImage fixture.

## Contribute

See [Contributing](CONTRIBUTING.md) for pull requests and
[Security](SECURITY.md) to report a concern to the maintainers in confidence.

## License and version

This repository contains `updater-6529` version `0.1.0` under the
[Apache License 2.0](LICENSE). The [change log](CHANGELOG.md) describes
this version. See [NOTICE](NOTICE) and the
[third-party inventory](docs/third-party.md) for attribution.
