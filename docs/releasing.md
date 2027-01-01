# Releasing

A release is a `vX.Y.Z` tag on `main`. Pushing the tag starts [`release.yml`](../.github/workflows/release.yml), which builds the Linux packages (x86_64) and publishes the GitHub release. The release page lists the commits since the previous tag, so there is no changelog to maintain.

With Claude Code, `/release-it` guides you through the steps below, one at a time.

## Requirements

- Permission to push tags, and the [GitHub CLI](https://cli.github.com/)
- [`cargo-edit`](https://github.com/killercup/cargo-edit), to change the version: `cargo install --locked cargo-edit`. `cargo-release` does not work here: it cannot open a repository that uses the SHA-256 object format of git

## Steps

The first release ships the version already in `Cargo.toml`: skip to step 3.

1. Bump the version from an up-to-date `main`. Use `patch`, `minor` or `major`, or replace `--bump minor` with an exact version:

   ```bash
   git switch main && git pull --ff-only
   cargo set-version --workspace --bump minor
   ```

   It changes `Cargo.toml` and `Cargo.lock`, and nothing else.

2. Open a pull request, and merge it when CI passes:

   ```bash
   git switch -c chore/release-vX.Y.Z
   git commit -am "chore: release vX.Y.Z"
   git push -u origin chore/release-vX.Y.Z
   gh pr create --fill
   ```

3. When CI has passed on `main`, tag the commit to release:

   ```bash
   git switch main && git pull --ff-only
   git tag -a vX.Y.Z -m "Release version X.Y.Z"
   git push origin vX.Y.Z
   ```

4. Follow the workflow with `gh run watch`, then check the [release page](https://github.com/CarloMicieli/commander/releases).

## Dry run

Start the workflow by hand to build the packages without publishing anything. They are attached to the run as the `linux-packages` artifact:

```bash
gh workflow run release.yml --ref main
```

## When something fails

- **The tag and the version differ**: the workflow stops before building. Nothing is published.
- **A temporary problem** (network, runner): `gh run rerun <run-id> --failed`.
- **A problem in the code or the workflow**: fix it on `main` and release a new patch version. Do not move or reuse a tag.

The release is created only after every package is built and checked, so a failed build publishes nothing.

## Packages

| Package  | Built by | Configured in |
| -------- | -------- | ------------- |
| DEB      | `cargo-deb` | `[package.metadata.deb]` in `crates/bin/app/Cargo.toml` |
| RPM      | `cargo-generate-rpm` | `[package.metadata.generate-rpm]` in `crates/bin/app/Cargo.toml` |
| AppImage | `scripts/build-appimage.sh` | the script itself |

All of them use `packaging/linux/commander.desktop` and the icons in `assets/icons/`. The icons come from `docs/images/commander.jpg`: `scripts/build-icons.sh` creates them again when the image changes.

- They are built on Ubuntu 26.04, so they need glibc 2.43 or newer.
- They are not signed. `SHA256SUMS` on the release page has their checksums.
- Library dependencies are detected from the binary. The graphics libraries (OpenGL, X11, Wayland, xkbcommon) are loaded while running, so they are not detected: they are listed by hand in `depends` (DEB) and `requires` (RPM). The AppImage does not contain them, and uses those of the system.
- The workflow runs the packaged application on a virtual display with `scripts/check-window.sh`, which passes when the window is still open after a few seconds.
- The licences of the Barlow and Jost fonts and of the rolling stock drawings are part of each package, as they require.
