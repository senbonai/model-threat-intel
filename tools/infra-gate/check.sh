#!/usr/bin/env bash
# Infrastructure identifier gate.
#
# Refuses staged changes, commit messages and history that name the operator's
# machines or services, a home or private path, a personal address, a tailnet or
# workers.dev name, a bucket host or a credential shape.
#
# The term list is machine-local and never committed. Locally the gate reads it
# from INFRA_TERMS_FILE, or from the default path shown below. CI cannot read that
# file, so the repository carries tools/infra-gate/terms.sha256: a random salt and
# one SHA-256 per term, made by --make-hashes. Someone who can guess a term can test
# it against the hashes, so the hashes keep the list out of plain sight but do not
# keep it secret.
#
# Matching is on whole tokens: letters, digits, dots, hyphens and underscores, and
# each dot, hyphen or underscore part of a token. A term matches a token exactly,
# so a short word cannot fire inside a longer one.
#
# Usage:
#   check.sh --staged               added lines and names of staged files
#   check.sh --message FILE         a commit message
#   check.sh --history              every commit reachable from any ref, with its
#                                   authors, messages and diffs, plus annotated tags
#   check.sh --history-since REV    the same, but only the commits after REV, so a
#                                   push checks what is new since the last full run
#   check.sh --tree                 every tracked file
#   add --hashed to match against tools/infra-gate/terms.sha256 instead of the local list
#   check.sh --make-hashes FILE     print a salted hash list for the terms in FILE
#
# Exit codes: 0 clean, 1 hits, 2 usage or set up error. A missing term list is an
# error, never a pass. Hit reports give file and line numbers only, so CI logs never
# repeat a term.
set -uo pipefail
export LC_ALL=C

usage() {
    echo "usage: check.sh --staged | --message FILE | --history | --history-since REV | --tree | --make-hashes FILE   (add --hashed to match hashes)" >&2
    exit 2
}

die() {
    echo "infra gate: $*" >&2
    exit 2
}

ROOT=$(git rev-parse --show-toplevel 2>/dev/null) || die "run this inside the repository"
HERE="$ROOT/tools/infra-gate"
TERMS_FILE="${INFRA_TERMS_FILE:-$HOME/.config/infra-gate/terms.txt}"
HASH_FILE="$HERE/terms.sha256"
WORK=$(mktemp -d "${TMPDIR:-/tmp}/infra-gate.XXXXXX") || die "cannot make a work folder"
trap 'rm -rf "$WORK"' EXIT

# Generic shapes, one per line: name, ERE, an optional ERE that allows a match, and an optional
# ERE that exempts a whole line. A line is cleared only when every match on it is allowed.
# Fields are separated by the unit separator, because the patterns contain pipes.
SEP=$'\x1f'
GENERIC=(
    "home path${SEP}/home/[A-Za-z0-9._-]+${SEP}"
    "macOS home path${SEP}/Users/[A-Za-z0-9._-]+${SEP}"
    "Windows home path${SEP}[A-Za-z]:[\\]Users[\\]${SEP}"
    "personal address${SEP}[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+[.][A-Za-z]{2,}${SEP}noreply[.]github[.]com|@example[.]|^intel-bot@senbon[.]dev\$${SEP}^GitHub <noreply[@]github[.]com>\$"
    "IPv4 address${SEP}(^|[^0-9.])([0-9]{1,3}[.]){3}[0-9]{1,3}([^0-9.]|\$)${SEP}127[.]0[.]0[.]1|0[.]0[.]0[.]0|255[.]255[.]255[.]"
    "workers.dev name${SEP}[A-Za-z0-9-]+[.]workers[.]dev${SEP}"
    "tailnet name${SEP}[A-Za-z0-9-]+[.]ts[.]net${SEP}"
    "R2 bucket host${SEP}[A-Za-z0-9-]+[.]r2[.]dev|r2[.]cloudflarestorage[.]com${SEP}"
    "GitHub token${SEP}gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}${SEP}"
    "API key${SEP}sk-[A-Za-z0-9]{20,}|hf_[A-Za-z0-9]{20,}|AKIA[0-9A-Z]{16}|xox[bp]-[A-Za-z0-9-]{10,}${SEP}"
    "private key${SEP}BEGIN [A-Z ]*PRIVATE KEY${SEP}"
    "operator folder name${SEP}the[-]factory${SEP}"
)

# Lower-cased, de-escaped, sorted, unique terms from a term file.
normalise_terms() {
    grep -v -E '^[[:space:]]*(#|$)' "$1" | tr -d '\\' | tr 'A-Z' 'a-z' \
        | sed -e 's/^[[:space:]]*//' -e 's/[[:space:]]*$//' | grep -v '^$' | sort -u
}

# Unique lower-cased tokens of a file, each followed by its dot, hyphen and underscore parts.
tokens_of() {
    grep -a -o -E '[A-Za-z0-9][A-Za-z0-9._-]*' "$1" | tr 'A-Z' 'a-z' \
        | awk '{ print; n = split($0, p, /[._-]/); if (n > 1) for (i = 1; i <= n; i++) if (p[i] != "") print p[i] }'
}

make_hashes() {
    local src="$1" salt t count
    [ -f "$src" ] || die "no term file at $src"
    normalise_terms "$src" > "$WORK/terms"
    count=$(wc -l < "$WORK/terms" | tr -d ' ')
    [ "$count" -gt 0 ] || die "the term file has no terms"
    salt=$(head -c 16 /dev/urandom | od -An -tx1 | tr -d ' \n')
    echo "salt $salt"
    while IFS= read -r t; do
        echo "sha256 $(printf '%s' "$salt$t" | sha256sum | cut -c1-64)"
    done < "$WORK/terms"
    echo "# $count terms: salted SHA-256 of each term in lower case. Made by tools/infra-gate/check.sh --make-hashes."
}

# Tokens that match a plain term list. Prints the matched tokens.
match_plain() {
    [ -f "$TERMS_FILE" ] || die "no term list at $TERMS_FILE. Create it with one term per line; it is machine-local and must never be committed (or set INFRA_TERMS_FILE)"
    normalise_terms "$TERMS_FILE" > "$WORK/terms"
    [ -s "$WORK/terms" ] || die "the term list at $TERMS_FILE has no terms"
    comm -12 "$WORK/terms" "$1"
}

# Tokens whose salted hash is in terms.sha256. Prints the matched tokens, never the terms.
match_hashed() {
    [ -f "$HASH_FILE" ] || die "no hashed term list at $HASH_FILE"
    local salt tok
    salt=$(awk '$1 == "salt" { print $2; exit }' "$HASH_FILE")
    [ -n "$salt" ] || die "$HASH_FILE has no salt line"
    awk '$1 == "sha256" { print $2 }' "$HASH_FILE" | sort -u > "$WORK/hashes"
    [ -s "$WORK/hashes" ] || die "$HASH_FILE has no hashes"
    : > "$WORK/pairs"
    while IFS= read -r tok; do
        printf '%s %s\n' "$(printf '%s' "$salt$tok" | sha256sum | cut -c1-64)" "$tok" >> "$WORK/pairs"
    done < "$1"
    awk 'NR == FNR { want[$0] = 1; next } ($1 in want) { print $2 }' "$WORK/hashes" "$WORK/pairs" | sort -u
}

# Prints the line numbers of a file that contain any matched token.
locate() {
    awk 'NR == FNR { want[$0] = 1; next }
         { n = split(tolower($0), words, /[^a-z0-9._-]+/)
           for (i = 1; i <= n; i++) {
               w = words[i]; if (w == "") continue
               hit = (w in want)
               m = split(w, parts, /[._-]/)
               for (j = 1; j <= m && !hit; j++) if (parts[j] != "" && (parts[j] in want)) hit = 1
               if (hit) { print FNR; break }
           } }' "$1" "$2"
}

# Units: one text file per thing scanned, with a label for the report.
UNITS="$WORK/units.tsv"
: > "$UNITS"
unit_count=0
add_unit() { # label, path
    unit_count=$((unit_count + 1))
    printf '%s\t%s\n' "$1" "$2" >> "$UNITS"
}
new_unit_file() { printf '%s/unit-%s' "$WORK" "$((unit_count + 1))"; }

MODE=""
ARG=""
SINCE=""
HASHED=0
while [ $# -gt 0 ]; do
    case "$1" in
        --staged|--history|--tree) MODE="$1"; shift ;;
        --history-since) MODE="--history"; SINCE="${2:-}"; [ -n "$SINCE" ] || usage; shift 2 ;;
        --message) MODE="$1"; ARG="${2:-}"; [ -n "$ARG" ] || usage; shift 2 ;;
        --make-hashes) MODE="$1"; ARG="${2:-}"; [ -n "$ARG" ] || usage; shift 2 ;;
        --hashed) HASHED=1; shift ;;
        *) usage ;;
    esac
done

if [ "$MODE" = "--make-hashes" ]; then
    make_hashes "$ARG"
    exit 0
fi
[ -n "$MODE" ] || usage

case "$MODE" in
    --staged)
        f=$(new_unit_file)
        { git diff --cached --name-only -z | tr '\0' '\n'
          git diff --cached -U0 --no-color | grep -a '^+' | grep -a -v '^+++ '
        } > "$f"
        add_unit "staged content" "$f"
        ;;
    --message)
        [ -f "$ARG" ] || die "no commit message file at $ARG"
        add_unit "commit message" "$ARG"
        ;;
    --history)
        revs=(--all)
        if [ -n "$SINCE" ]; then
            git rev-parse --verify --quiet "$SINCE^{commit}" >/dev/null || die "--history-since: $SINCE is not a commit in this repository"
            revs+=("^$SINCE")
        fi
        while IFS= read -r c; do
            f=$(new_unit_file)
            git show -p --no-color --format='%H%n%an <%ae>%n%cn <%ce>%n%B' "$c" > "$f" || die "cannot read commit $c"
            add_unit "commit $c" "$f"
        done < <(git rev-list "${revs[@]}")
        f=$(new_unit_file)
        git for-each-ref --format='%(refname)%0a%(contents)' refs/ > "$f"
        add_unit "refs and tag messages" "$f"
        ;;
    --tree)
        while IFS= read -r -d '' path; do
            add_unit "file $path" "$ROOT/$path"
        done < <(git ls-files -z)
        ;;
esac

[ "$unit_count" -gt 0 ] || { echo "infra gate: nothing to check"; exit 0; }

# Every token in every unit, matched once.
: > "$WORK/alltokens"
while IFS=$'\t' read -r label path; do
    tokens_of "$path" >> "$WORK/alltokens"
done < "$UNITS"
sort -u "$WORK/alltokens" > "$WORK/tokens"

if [ "$HASHED" -eq 1 ]; then
    match_hashed "$WORK/tokens" > "$WORK/matched"
    matched_kind="a hashed term"
else
    match_plain "$WORK/tokens" > "$WORK/matched"
    matched_kind="the local term list"
fi

hits=0
report() { echo "infra gate: $1, line $2: $3" >&2; hits=$((hits + 1)); }

while IFS=$'\t' read -r label path; do
    for entry in "${GENERIC[@]}"; do
        IFS=$SEP read -r name re allow exact <<< "$entry"
        for n in $(grep -a -n -E "$re" "$path" | cut -d: -f1); do
            if [ -n "$allow" ]; then
                line=$(sed -n "${n}p" "$path")
                if [ -n "$exact" ] && printf '%s\n' "$line" | grep -a -q -x -E "$exact"; then
                    continue
                fi
                # An allow entry clears a line only when every match on it is allowed.
                left=$(printf '%s\n' "$line" | grep -a -o -E "$re" | grep -a -v -E "$allow" | head -n 1)
                [ -z "$left" ] && continue
            fi
            report "$label" "$n" "matches the $name shape"
        done
    done
    if [ -s "$WORK/matched" ]; then
        for n in $(locate "$WORK/matched" "$path"); do
            report "$label" "$n" "names a term from $matched_kind"
        done
    fi
done < "$UNITS"

if [ "$hits" -gt 0 ]; then
    echo "infra gate: $hits hit(s). Remove the identifier, describe the property instead, or fix the history before pushing. Do not bypass the gate." >&2
    exit 1
fi
echo "infra gate: clean ($unit_count unit(s) checked, $matched_kind)"
exit 0
