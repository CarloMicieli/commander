#!/usr/bin/env bash

# Writes the notes of a release, in Markdown, from the commits since the previous version tag.
# Every commit is listed exactly once, except for the merge commits.
#
# Usage: scripts/release-notes.sh vX.Y.Z

set -Eeuo pipefail

readonly TAG="${1:?Usage: scripts/release-notes.sh vX.Y.Z}"
readonly REPOSITORY_URL="https://github.com/${GITHUB_REPOSITORY:-CarloMicieli/commander}"
readonly CONVENTIONAL='^([a-z]+)(\([^)]*\))?(!)?: *(.+)$'

breaking='' added='' fixed='' performance='' other=''

previous=$(git describe --tags --abbrev=0 --match 'v[0-9]*.[0-9]*.[0-9]*' "$TAG^" 2>/dev/null || true)
commits=$(git log --no-merges --format='%H' "${previous:+$previous..}$TAG")

for commit in $commits; do
    hash=$(git log -1 --format='%h' "$commit")
    subject=$(git log -1 --format='%s' "$commit")
    body=$(git log -1 --format='%b' "$commit")

    type='' mark='' text="$subject"
    if [[ $subject =~ $CONVENTIONAL ]]; then
        type="${BASH_REMATCH[1]}" mark="${BASH_REMATCH[3]}" text="${BASH_REMATCH[4]}"
    fi
    if grep -qE '^BREAKING[ -]CHANGE: ' <<< "$body"; then
        mark='!'
    fi

    entry="- ${text^} ($hash)"$'\n'
    if [[ -n "$mark" ]]; then
        breaking+="$entry"
    else
        case "$type" in
            feat) added+="$entry" ;;
            fix) fixed+="$entry" ;;
            perf) performance+="$entry" ;;
            # The type tells these commits apart, so the subject is kept whole
            *) other+="- $subject ($hash)"$'\n' ;;
        esac
    fi
done

# Prints a section, or nothing when it has no entries
section() {
    local title="$1" entries="$2"

    if [[ -n "$entries" ]]; then
        printf '## %s\n\n%s\n' "$title" "$entries"
    fi
}

section 'Breaking changes' "$breaking"
section 'Added' "$added"
section 'Fixed' "$fixed"
section 'Performance' "$performance"
section 'Other changes' "$other"

if [[ -n "$previous" ]]; then
    printf '**All changes**: %s/compare/%s...%s\n' "$REPOSITORY_URL" "$previous" "$TAG"
fi
