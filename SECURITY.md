# Report a security issue

Open the repository’s **Security** tab and choose **Report a vulnerability**. If the form is unavailable, wait until you can reach the maintainers in confidence. Keep details out of public issues and pull requests.

Include the updater version or commit, operating system, CPU architecture and package format. Describe which check you expected, what happened instead and the state of the files after the operation. Use fictional package names and test data.

Keep signing keys, credentials, signed download links, application data and raw logs off GitHub. Check any screenshot or excerpt for identifying details before sharing it.

## What the library assumes

The application decides which release list it trusts and authenticates the expected package size and digest. It controls the download location, the versions it permits and the timing of a restart. It checks these decisions again before a rollback.

An AppImage update runs with the permissions of the user who owns the installation. Its lock coordinates cooperating updaters. A process with the same user’s permissions can still change files. See the [AppImage guide](docs/appimage.md) for the installation requirements.

If the installed or saved file differs from the release record, preserve the files and stop the update. Use the application’s recovery instructions to obtain a currently authorized package.
