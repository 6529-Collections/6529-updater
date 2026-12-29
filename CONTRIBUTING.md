# Contribute to 6529 Updater

An update can stop between any two file operations. A useful change explains which files the next attempt finds and how the application can decide what to do with them.

## Report a problem

Give the updater version or commit, operating system, architecture and package format. Explain what happened, what you expected and whether a retry changed the result. Use an example with made-up files. For a security concern, follow the [security reporting process](SECURITY.md).

## Propose a change

1. Start from `main`. Keep a change to the shared library separate from a change to an application’s release policy.
2. Add a test that shows the problem and verifies the proposed behavior. For a file operation, check the contents left on disk after success, failure and a retry. Use disposable directories.
3. Run the [development checks](docs/development.md). For changes to `appimage`, run the Linux cases and identify which runtime modes you tested. List any checks you left for CI.
4. Update each guide that describes the behavior you changed. Run `6529-writer check`. Use the [6529 Writer guide](https://github.com/6529-Collections/6529-writer/tree/v0.10.2/guide) and the voices in [.6529-writer.json](.6529-writer.json).
5. Sign off your own commits with `git commit --signoff` under the [Developer Certificate of Origin](https://developercertificate.org/).
6. Open a pull request. Explain the effect on existing applications, address feedback and check the results on the latest commit.

## Review compatibility

When you [export the library](docs/source.md#read-the-receipts), `snapshot.py` writes a SHA-256 digest for each file listed in [`verify.py`](verify.py) to `SOURCE.sha256`. Compare `SOURCE.sha256` across versions to see which files changed.

Explain how your change affects the API, Rust version, features, dependencies, filenames and recovery behavior. Include an upgrade test that starts with an interrupted update from the previous version.

When changing a published version of the library, update the version and lockfile together. Each application reviews and adopts the new source separately. Do not include application release records, signing material or internal test logs in this repository.

## How we review a pull request

For pull requests from external contributors’ forks, GitHub waits for a maintainer to approve the workflow run.

GitHub requires three checks on the latest revision.

| Check | What it verifies |
| --- | --- |
| `DCO` | Each commit carries its author’s sign-off. |
| [`writing`](.github/workflows/writing.yml) | 6529 Writer checks the Markdown files. |
| [`Updater checks`](.github/workflows/ci.yml) | The library builds and passes its tests on Linux, macOS and Windows. CI also checks the source export, minimum Rust version, AppImage recovery and dependencies. |

If `Updater checks` fails, open the **Updater** workflow and find the first job that failed. The [development guide](docs/development.md) explains how to run the checks locally. If you need help, include the command, test name and platform. Remove personal paths, credentials and signed links from log excerpts.

Members of `6529-Collections` and people with at least write access to this repository can request a [6529bot review](.github/6529bot.yml). The bot skips automatic reviews on drafts. Its comments are advisory. Check each one against your latest commit. If you disagree, cite the code or test that supports your answer.

Resolve open review threads and bring your branch up to date with `main`. A member of `6529-maintainers` can then squash and merge the pull request.
