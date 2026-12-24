# Contribute to 6529 Updater

An update can stop between any two file operations. A useful change explains which files the next attempt finds and how the application can decide what to do with them.

## Contributing inference

Start with [`tests/appimage.rs`](tests/appimage.rs).

### Check what happens when a local update stops

Use a temporary directory and disposable test files. Trace one installation step, such
as replacing an AppImage. Predict which file you expect to find if the operation stops
before that step and after it. Compare the prediction with a local test.

Record the operating system, initial files, interruption point, files left behind and
result of a second attempt. Include a successful update for comparison. Keep installed
applications, release keys and public update feeds out of the test.

You can give an AI agent this starting prompt.

> Check whether a user can recover after a local update stops. Identify the relevant
> source and one counterexample to try. Give me a plan, the expected result and what
> remains unverified. Use only public material. Do not post, push or take any live
> action.

Check each suggestion yourself. Share one reproducible example with the revision you
checked and what you ruled out. Combine duplicate findings before submitting a report.
Use [SECURITY.md](SECURITY.md) for sensitive reports.

## Report a problem

Give the updater version or commit, operating system, architecture and package format. Explain what happened, what you expected and whether a retry changed the result. Use an example with made-up files. For a security concern, follow the [security reporting process](SECURITY.md).

## Propose a change

1. Start from `main`. Keep a change to the shared library separate from a change to an application’s release policy.
2. Add a test that shows the problem and verifies the proposed behavior. For a file operation, check the contents left on disk after success, failure and a retry. Use disposable directories.
3. Run the [development checks](docs/development.md). For changes to `appimage`, run the Linux cases and identify which runtime modes you tested. List any checks you left for CI.
4. Update the relevant guide and run `6529-writer check`. Use the [6529 Writer guide](https://github.com/6529-Collections/6529-writer/tree/v0.10.2/guide) and the voices in [.6529-writer.json](.6529-writer.json).
5. Sign off your own commits with `git commit --signoff` under the [Developer Certificate of Origin](https://developercertificate.org/).
6. Open a pull request. Explain the effect on existing applications, address feedback and check the results on the latest commit. A member of the 6529 maintainers team merges through the pull request.

## Review compatibility

Changes to any of the [eight exported files](docs/source.md) change the receipt that applications review. Explain changes to the API, Rust version, features, dependencies, filenames and recovery behavior. Include an upgrade test that starts with an interrupted update from the previous version.

When changing a published version of the library, update the version and lockfile together. Each application reviews and adopts the new source separately. Do not include application release records, signing material or internal test logs in this repository.
