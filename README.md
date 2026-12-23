# 6529 Updater

We built 6529 Updater so 6529 Validator, 6529 AI and 6529 Desktop can share the same update infrastructure. It lets us implement and test best practices for package verification and recovery in one Rust library. We plan to roll it out to all three applications over the next couple of releases.

Any Rust application can use the library directly. Applications written in other languages can use it through an adapter you build around the Rust API. You can keep your own signing keys, release format and download servers.

## What the library provides

The core library runs on Linux, macOS and Windows. Your application verifies the publisher’s signature on a release list and decides which versions to accept. The library checks that the file on disk matches the package your application selected.

| Operation | What the library does |
| --- | --- |
| Select a package | Returns a package only when exactly one entry matches your criteria. |
| Stage a download | Writes the download to a new file and rejects missing or extra bytes. |
| Verify the file on disk | Syncs the file, reads it back and checks its size and SHA-256 digest against the release entry. You can also check an existing file. |
| Read Debian package metadata | Extracts the package name, architecture and version from the control fields for your application to check. |

## Installation and recovery

On Linux, the optional `appimage` feature can replace a user-owned x86-64 Type 2 AppImage while the application keeps running. The next launch uses the new version.

The library keeps the previous image. After an interruption, your application can check which version is in place. If the new version fails its health checks, your application can restore the previous image after confirming that your release policy still allows it.

Your application decides when to install or restart. For example, a validator can finish signing a vote before it restarts. The `install_if` callback lets it check for a new signing duty or a withdrawn release immediately before the library exchanges the files.

For Windows, macOS and Debian packages, your application supplies the installer and handles recovery.

## Try it

With [Rustup](https://rustup.rs/) installed, run these commands from the repository root. The repository selects Rust 1.96.0.

```sh
cargo test --locked
cargo run --locked --example stage
```

The [example](examples/stage.rs) stages a small local file twice. The second copy has one extra byte. The program prints both results and removes its temporary files.

```text
Exact package accepted: true
Package with an extra byte accepted: false
```

## Use the library

The crate builds from source. Its [manifest](Cargo.toml) sets `publish = false`. Use a local Cargo path dependency or copy the source into an application.

- [Check and stage a package](docs/integration.md) covers the Rust API and what to do when a check fails.
- [Replace or recover an AppImage](docs/appimage.md) follows one installation through an interruption, a restart and a rollback.
- [Pin the source in an application](docs/source.md) explains how to review an export and compare it with a specific commit.
- [Build and test](docs/development.md) covers portable checks, Linux tests and the two ways to run the AppImage fixture.

## Contribute

See [Contributing](CONTRIBUTING.md) for pull requests and [Security](SECURITY.md) to report a concern to the maintainers in confidence.

## License and version

The [Apache License 2.0](LICENSE) covers `updater-6529` [version 0.1.0](CHANGELOG.md). See [NOTICE](NOTICE) and the [third-party inventory](docs/third-party.md) for attribution.
