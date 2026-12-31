---
name: release-it
description: Release a new version of Commander, one confirmed step at a time (version bump, checks, pull request, tag, GitHub release). Bumps the minor version unless told otherwise.
argument-hint: '[patch|minor|major|X.Y.Z]'
disable-model-invocation: true
---

# Release Commander

`docs/releasing.md` and `.github/workflows/release.yml` are the source of truth. Read both
before step 1. If they disagree with this skill, stop and tell the user.

Requested version: `$ARGUMENTS`

## How to run it

- Do **one step**, report what you did and what you found, say what the next step will do,
  then **end your turn and wait** for the user to tell you to go ahead.
- Skip the waiting only for the steps the user explicitly told you to run without asking.
  An earlier "go ahead" covers one step, not the ones after it.
- A step that waits for GitHub Actions is finished only when the run has finished. Watch it
  with `gh run watch <run-id> --exit-status` in the background.
- If anything fails or looks wrong, stop. Show the output and do not start the next step.
- Never merge the pull request, move, delete or reuse a tag, force-push, or delete a release
  unless the user asks for that exact thing.
- To resume an interrupted release, first find what is already done (version in `Cargo.toml`,
  pull request, tag on `origin`, workflow run), then continue from there.

## Step 1: Preflight and version

Nothing is changed in this step.

```bash
git switch main
git pull --ff-only
git fetch origin --tags
git status --porcelain
git tag --list 'v*' --sort=-v:refname | head -5
cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | "\(.name) \(.version)"'
cargo set-version --version
gh release list --limit 5
gh run list --workflow release.yml --limit 5
```

Stop if the tree is not clean or `main` cannot be checked out. If `cargo set-version` is
missing, ask the user before running `cargo install --locked cargo-edit`.

**First release** (no `v*` tag): release the version already in `Cargo.toml` and skip steps 2
and 4, unless the user asked for another version.

Otherwise choose the version from the latest tag:

| `$ARGUMENTS` | From `0.6.0` |
| ------------ | ------------ |
| empty or `minor` | `0.7.0` (default) |
| `patch` | `0.6.1` |
| `major` | `1.0.0` |
| `X.Y.Z` | that version |

Keep the minor default even if the commits suggest another bump; mention it if they include a
breaking change (`!` or `BREAKING CHANGE`).

Stop and ask if the version in `Cargo.toml` does not match the latest tag (a release may be
half done), or if the new tag already exists.

Report: the current and the new version, the commits since the latest tag
(`git log --oneline vPREVIOUS..HEAD`), and any failed or stuck release runs.

## Step 2: Bump the version

```bash
git switch -c chore/release-vX.Y.Z
cargo set-version --workspace X.Y.Z
git diff
```

Expected: only `Cargo.toml` and `Cargo.lock` change, and in `Cargo.lock` only the versions of
the crates of this workspace.

## Step 3: Run the local checks

Run the format, Clippy, test and documentation commands listed in `AGENTS.md`.

Do not go on if one fails. Never skip or disable a test to get past it. A fix is a separate
change that reaches `main` first; then start again from step 1.

## Step 4: Open the pull request

```bash
git add Cargo.toml Cargo.lock
git commit -m "chore: release vX.Y.Z"
git push -u origin chore/release-vX.Y.Z
gh pr create --base main --title "chore: release vX.Y.Z" --body "Bump the version to X.Y.Z."
gh pr checks --watch
```

Report the pull request URL and the CI result. The user merges it.

## Step 5: Tag the release

Only when the pull request is merged and CI has passed on the commit in `main`.

```bash
git switch main
git pull --ff-only
gh pr view <number> --json state,mergeCommit
gh run list --workflow ci.yml --commit <release-sha>
git show <release-sha>:Cargo.toml | grep '^version'
```

The release commit is the merge commit of the pull request, or `HEAD` of `main` for a first
release. The version in its `Cargo.toml` must be `X.Y.Z`.

Pushing the tag publishes the release once the packages are built, so tell the user this and
wait for their confirmation before running:

```bash
git tag -a vX.Y.Z -m "Release version X.Y.Z" <release-sha>
git push origin vX.Y.Z
```

## Step 6: Watch the release workflow

```bash
gh run list --workflow release.yml --branch vX.Y.Z
gh run watch <run-id> --exit-status
```

If a job fails, show `gh run view <run-id> --log-failed`. For a passing problem (network,
runner), offer `gh run rerun <run-id> --failed`. For a problem in the code or the workflow,
the fix goes to `main` and ships as a new patch version with a new tag.

## Step 7: Verify the release

```bash
gh release view vX.Y.Z --json name,isDraft,isPrerelease,url,body,assets \
  --jq '{name, isDraft, isPrerelease, url, body, assets: [.assets[].name]}'
```

Check that:

- its name is `Commander vX.Y.Z`
- it is neither a draft nor a prerelease
- it has the AppImage, the DEB, the RPM and `SHA256SUMS`
- the notes list the commits since the previous tag

Report the result and the release page URL.
