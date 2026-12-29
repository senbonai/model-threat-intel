#!/usr/bin/env bash
# Tests for private-store.sh, against a bare repository on disk.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SCRIPT="$HERE/private-store.sh"
BASE=$(mktemp -d "${TMPDIR:-/tmp}/private-store-test.XXXXXX") || exit 2
trap 'rm -rf "$BASE"' EXIT
FAILS=0
expect() { # name, expected, actual
    if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1 (want $2, got $3)"; FAILS=$((FAILS + 1)); fi
}
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.com
export GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.com
export PRIVATE_STORE_TOKEN=not-a-real-token PRIVATE_STORE_REPO="$BASE/store.git"

git init -q --bare -b dev "$BASE/store.git"
git clone -q "$BASE/store.git" "$BASE/seed" 2>/dev/null
echo "store" >"$BASE/seed/README.md"
git -C "$BASE/seed" add README.md
git -C "$BASE/seed" commit -q -m seed
git -C "$BASE/seed" push -q origin HEAD:dev
head_of() { git -C "$BASE/store.git" rev-parse dev; }
half() { # clone, name
    mkdir -p "$BASE/$1/records/2026-12"
    echo 'summary = "kept-private-text"' >"$BASE/$1/records/2026-12/$2.toml"
}

"$SCRIPT" clone "$BASE/a" >"$BASE/out" 2>&1; expect "the store is cloned" 0 $?
before=$(head_of)
"$SCRIPT" push "$BASE/a" >"$BASE/out" 2>&1; expect "nothing new is not an error" 0 $?
expect "and nothing is pushed" "$before" "$(head_of)"
"$SCRIPT" push "$BASE/a" --dry-run >"$BASE/out" 2>&1; expect "a dry run with nothing new passes" 0 $?

half a one
"$SCRIPT" push "$BASE/a" --dry-run >"$BASE/out" 2>&1; expect "a dry run passes" 0 $?
expect "a dry run pushes nothing" "$before" "$(head_of)"
expect "a dry run says how many" 1 "$(grep -c '1 files would be pushed' "$BASE/out")"

"$SCRIPT" clone "$BASE/b" >/dev/null 2>&1
half b two
"$SCRIPT" push "$BASE/b" >"$BASE/out" 2>&1; expect "a push lands" 0 $?
expect "the pushed file is there" 1 "$(git -C "$BASE/store.git" ls-tree -r --name-only dev | grep -c 'two.toml')"
expect "what a file holds is not printed" 0 "$(grep -c 'kept-private-text' "$BASE/out")"

"$SCRIPT" clone "$BASE/c" >/dev/null 2>&1
"$SCRIPT" clone "$BASE/d" >/dev/null 2>&1
half c three
"$SCRIPT" push "$BASE/c" >/dev/null 2>&1
half d four
"$SCRIPT" push "$BASE/d" >"$BASE/out" 2>&1; expect "a push behind newer commits lands" 0 $?
expect "both files are there" 2 "$(git -C "$BASE/store.git" ls-tree -r --name-only dev | grep -cE '(three|four).toml')"

PRIVATE_STORE_TOKEN='' "$SCRIPT" clone "$BASE/e" >"$BASE/out" 2>&1; expect "a missing token is an error" 1 $?
PRIVATE_STORE_REPO="$BASE/none.git" "$SCRIPT" clone "$BASE/f" >/dev/null 2>&1
expect "a store that cannot be cloned is an error" yes "$([ $? -ne 0 ] && echo yes || echo no)"
"$SCRIPT" clone >/dev/null 2>&1; expect "a missing folder is a usage error" 2 $?
"$SCRIPT" wipe "$BASE/a" >/dev/null 2>&1; expect "an unknown action is a usage error" 2 $?


mkdir "$BASE/bin"
printf '#!/usr/bin/env bash\necho "$@" >>"%s/args.log"\nenv | grep "^GIT_CONFIG_VALUE_0=" >>"%s/env.log"\nexit 1\n' "$BASE" "$BASE" >"$BASE/bin/git"
chmod +x "$BASE/bin/git"
env -u PRIVATE_STORE_REPO PATH="$BASE/bin:$PATH" "$SCRIPT" clone "$BASE/g" >"$BASE/out" 2>&1
expect "the default store is asked for over https" 1 "$(grep -c 'https://github.com/senbonai/model-threat-intel-private.git' "$BASE/args.log")"
expect "git is given an authorisation header" 1 "$(grep -c 'Authorization: Basic ' "$BASE/env.log")"
expect "the token is in no argument" 0 "$(grep -c -e not-a-real-token -e Authorization "$BASE/args.log")"
expect "and is not printed" 0 "$(grep -c -e not-a-real-token -e Authorization "$BASE/out")"
expect "the clone keeps no token" 0 "$(grep -c -i -e authorization -e extraheader "$BASE/a/.git/config")"

[ "$FAILS" -eq 0 ] || { echo "$FAILS failed"; exit 1; }
echo "all private store tests passed"
