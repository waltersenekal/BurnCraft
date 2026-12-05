# Releases

BurnCraft uses GitHub Actions to build and publish official binaries for Windows and Linux. The
repository is public, so the standard GitHub-hosted runners are **free and unlimited** for this
project. No self-hosted machine is needed.

> **macOS is temporarily disabled in CI.** The source and `scripts/macos-app.sh` remain available
> for local builds. To re-enable the release matrix, add the macOS entry back to
> `.github/workflows/build.yml`; the macOS build steps and `scripts/package.py --platform macos`
> are kept ready.

## What runs when

### Pull requests to `main`

`.github/workflows/pull-request.yml` builds the pull request on:

- Linux x86_64 (Ubuntu 22.04)
- Windows x86_64

The Linux job also runs `cargo test --workspace --locked`. macOS is not part of the CI matrix
for now. The packages are attached to the
workflow run so you can download and test them before merging. A pull request does not publish a
release.

The pull request summary shows the current version and the version that merging will create.

### Merging to `main`

`.github/workflows/release.yml` runs after a successful merge. It:

1. bumps the **patch** version (for example `0.2.1` → `0.2.2`);
2. updates `Cargo.toml`, `Cargo.lock` and `CHANGELOG.md`;
3. rebuilds the PDF manual with the new version;
4. commits the bump to `main` as `chore(release): v0.2.2 [skip ci]`;
5. creates the tag `v0.2.2`;
6. builds and packages Windows and Linux;
7. publishes a GitHub release with the archives and `SHA256SUMS.txt`.

The bump is deliberately done on `main` after review, not in an open pull request. This means an
open pull request is never published as a release before it has been merged.

### Manual release

Run **Actions → Release → Run workflow** on `main` to start a release by hand and choose whether to
bump the patch, minor or major version. This is useful when you want a minor/major bump.

The workflow checks out `main`, so the branch selected in the Run workflow dialog does not change
the release branch. If the latest commit is itself a `chore(release)` commit, the job resumes that
release instead of bumping again; make a new commit if you want a new version. To retry a failed
release, use **Re-run all jobs** or **Re-run failed jobs** on the original run.

### Skipping a release

If a merge should not create a release (a documentation-only change, for example), put
`[skip release]` in the merge commit message. GitHub's squash-merge title becomes the commit
message, so adding it to the pull request title also works. The pull request build still runs.

## Repository settings

- **Actions:** enabled (the default).
- **Workflow permissions:** Settings → Actions → General → Workflow permissions must allow
  **Read and write permissions**. The release job pushes the version commit and tag and creates
  the release.
- **Branch protection:** if `main` is protected, allow the GitHub Actions bot to push, or create a
  fine-grained personal access token with **Contents: read and write** for this repository and add
  it as the secret `RELEASE_TOKEN`. The workflows use `RELEASE_TOKEN` when present and fall back
  to `GITHUB_TOKEN`.
  - A ruleset that requires a pull request or a status check on every push will reject the bot's
    `chore(release)` commit. Either let the bot bypass that rule, or run the release from an
    unprotected branch and merge the resulting version commit manually.
- **Fork pull requests:** builds still run, but they have read-only tokens and cannot publish a
  release. Releases are only created from the base repository.

## Version bumping locally

The same script is used by CI:

```bash
python3 scripts/bump_version.py patch     # 0.2.1 -> 0.2.2
python3 scripts/bump_version.py minor     # 0.2.1 -> 0.3.0
python3 scripts/bump_version.py major     # 0.2.1 -> 1.0.0
python3 scripts/bump_version.py --dry-run patch
```

It updates the workspace version in `Cargo.toml`, all matching workspace packages in
`Cargo.lock`, and adds a dated entry at the top of `CHANGELOG.md`. Build the manual again with:

```bash
sh scripts/build-manual.sh
```

The manual uses `{{VERSION}}` placeholders filled from `Cargo.toml`, so its cover and page header
always match the release.

## Release assets

Each release contains:

| File | Contents |
|---|---|
| `BurnCraft-<version>-windows-x86_64.zip` | `burncraft.exe`, manual PDF, README, changelog, licence, notices, build info |
| `BurnCraft-<version>-linux-x86_64.tar.gz` | `burncraft`, manual PDF, README, changelog, licence, notices, build info |
| `SHA256SUMS.txt` | checksums for the archives |

Windows binaries are not code-signed, so Windows SmartScreen may ask for confirmation the first
time. This is expected for an unofficial build. A locally built macOS app is ad-hoc signed, not
notarised with an Apple Developer certificate.

## Failure and re-runs

If a release fails after the bump has been pushed, re-run the failed workflow. The prepare job
recognises the `chore(release): v… [skip ci]` commit and resumes with that version instead of
bumping again. If it fails before the bump is pushed, re-running starts the bump from the current
version.

The build logs are in the Actions tab. The manual build needs WeasyPrint, which the release
prepare job installs into a temporary Python virtual environment; it does not affect the packaged
executables.

## Local packaging

The same packaging script is used on every platform:

```bash
python3 scripts/package.py --platform linux   --version 0.2.2 --binary target/release/burncraft
python3 scripts/package.py --platform windows --version 0.2.2 --binary target/release/burncraft.exe
# when macOS CI is re-enabled:
python3 scripts/package.py --platform macos   --version 0.2.2 --app target/release/BurnCraft.app
```

Archives are written to `dist/`.
