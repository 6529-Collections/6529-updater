# Third-party software

The [Apache License 2.0](../LICENSE) covers the updater source. Cargo
resolves the dependencies listed below from crates.io. The repository
contains their versions and archive checksums in [Cargo.lock](../Cargo.lock).
Each package carries its own license.

## Rust dependencies

The library uses `sha2` to measure files and `rustix` for Linux file
operations when the `appimage` feature is enabled. The table includes
indirect dependencies and packages for other target platforms. License
expressions come from the manifests of the locked archives.

| Crate | Version | Declared license |
| --- | --- | --- |
| bitflags | 2.13.2 | MIT OR Apache-2.0 |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 |
| digest | 0.10.7 | MIT OR Apache-2.0 |
| errno | 0.3.14 | MIT OR Apache-2.0 |
| generic-array | 0.14.7 | MIT |
| libc | 0.2.191 | MIT OR Apache-2.0 |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| rustix | 1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| sha2 | 0.10.9 | MIT OR Apache-2.0 |
| typenum | 1.20.1 | MIT OR Apache-2.0 |
| version_check | 0.9.5 | MIT/Apache-2.0 |
| windows-link | 0.2.1 | MIT OR Apache-2.0 |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 |

When packaging an application, check the exact dependencies and target
features in its build. Include the licenses and notices required by the
components the application distributes.

## Test tools

The [AppImage runtime test](../tests/runtime.rs) uses
[Type 2 runtime release 20251108](https://github.com/AppImage/type2-runtime/releases/tag/20251108)
to launch two temporary images. It checks the runtime digest first, then
builds each image with `mksquashfs` from
[Squashfs tools](https://github.com/plougher/squashfs-tools).
Developers obtain those tools separately. Neither tool is in the
[application export](source.md).

The [writing workflow](../.github/workflows/writing.yml) uses
[6529 Writer](https://github.com/6529-Collections/6529-writer).
[Cargo Deny](https://embarkstudios.github.io/cargo-deny/) checks dependency
sources, licenses and advisories.
