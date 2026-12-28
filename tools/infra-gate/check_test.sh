#!/usr/bin/env bash
# Tests for check.sh. Builds throwaway repositories with a fake term list, so no
# real term is needed and none appears here.
set -uo pipefail
GATE="$(cd "$(dirname "$0")" && pwd)/check.sh"
BASE=$(mktemp -d "${TMPDIR:-/tmp}/infra-gate-test.XXXXXX") || exit 2
trap 'rm -rf "$BASE"' EXIT
FAILS=0
TERMS="$BASE/terms.txt"
printf '# fake terms for the test\nzqtestterm\nzqdotted\\.host\n' > "$TERMS"

expect() { # name, expected exit, actual exit
    if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1 (want $2, got $3)"; FAILS=$((FAILS + 1)); fi
}

REPO="$BASE/repo"
mkdir -p "$REPO" && cd "$REPO" && git init -q -b dev && git config user.email t@example.org && git config user.name t
export INFRA_TERMS_FILE="$TERMS"

printf 'plain text\n' > a.txt && git add a.txt && git commit -q -m "clean first commit"
"$GATE" --tree >/dev/null 2>&1; expect "clean tree passes" 0 $?

printf 'mentions zqtestterm here\n' > b.txt && git add b.txt
"$GATE" --staged >/dev/null 2>&1; expect "staged term is refused" 1 $?
git rm -q --cached b.txt && rm b.txt

printf 'lives in /%s/zqwho/x\n' home > c.txt && git add c.txt
"$GATE" --staged >/dev/null 2>&1; expect "staged home path is refused" 1 $?
git rm -q --cached c.txt && rm c.txt

printf 'mail x.y@example.com here\n' > d.txt && git add d.txt
"$GATE" --staged >/dev/null 2>&1; expect "example address is allowed" 0 $?
printf 'mail %s@%s here\n' someone corp.net > d.txt && git add d.txt
"$GATE" --staged >/dev/null 2>&1; expect "personal address is refused" 1 $?
git rm -q --cached d.txt && rm d.txt

# GitHub's web-flow committer identity is exempt, as the whole line only. Lookalikes are refused.
# The addresses are built from parts so that this file holds no personal-looking address.
printf 'GitHub <%s@%s>\n' noreply github.com > web-ok.txt
"$GATE" --message web-ok.txt >/dev/null 2>&1; expect "web-flow committer identity is allowed" 0 $?
printf 'GitHub <%s@%s>\n' noreply github.org > web-other-domain.txt
"$GATE" --message web-other-domain.txt >/dev/null 2>&1; expect "web-flow lookalike on another domain is refused" 1 $?
printf 'GitHub <%s@%s>\n' someone github.com > web-other-user.txt
"$GATE" --message web-other-user.txt >/dev/null 2>&1; expect "personal address at the web domain is refused" 1 $?
printf 'GitHub <%s@%s> and more\n' noreply github.com > web-extra.txt
"$GATE" --message web-extra.txt >/dev/null 2>&1; expect "web-flow identity with extra text is refused" 1 $?

# The automation identity for public workflows is exempt as that one address only. Other addresses on
# the same domain, and other domains, are still refused.
printf 'as %s@%s\n' intel-bot senbon.dev > bot-ok.txt
"$GATE" --message bot-ok.txt >/dev/null 2>&1; expect "automation identity is allowed" 0 $?
printf 'as %s@%s\n' someone senbon.dev > bot-other-user.txt
"$GATE" --message bot-other-user.txt >/dev/null 2>&1; expect "other address on the automation domain is refused" 1 $?
printf 'as %s@%s\n' someone gmail.com > bot-gmail.txt
"$GATE" --message bot-gmail.txt >/dev/null 2>&1; expect "gmail address is refused" 1 $?

# An allow entry clears each match, not the line. A numbered noreply address passes alone, but a
# personal address beside it on the same line is refused. The same holds for loopback addresses.
printf 'mail 12345+a@%s here\n' users.noreply.github.com > noreply-only.txt
"$GATE" --message noreply-only.txt >/dev/null 2>&1; expect "noreply address alone is allowed" 0 $?
printf 'mail 12345+a@%s and %s@%s\n' users.noreply.github.com someone corp.net > noreply-and-personal.txt
"$GATE" --message noreply-and-personal.txt >/dev/null 2>&1; expect "personal address beside a noreply one is refused" 1 $?
printf 'addr %s.%s.%s.%s and %s.%s.%s.%s\n' 127 0 0 1 10 1 2 3 > ip-mixed.txt
"$GATE" --message ip-mixed.txt >/dev/null 2>&1; expect "public address beside a loopback one is refused" 1 $?
printf 'addr %s.%s.%s.%s only\n' 127 0 0 1 > ip-loopback.txt
"$GATE" --message ip-loopback.txt >/dev/null 2>&1; expect "loopback address alone is allowed" 0 $?

printf 'host zqdotted.host ok\n' > e.txt && git add e.txt
"$GATE" --staged >/dev/null 2>&1; expect "escaped dotted term matches" 1 $?
git rm -q --cached e.txt && rm e.txt

printf 'nothing to see\n' > f.txt && git add f.txt
"$GATE" --staged >/dev/null 2>&1; expect "clean staged passes" 0 $?

printf 'subject\n\nbody naming zqtestterm\n' > msg-bad.txt
"$GATE" --message msg-bad.txt >/dev/null 2>&1; expect "message with term is refused" 1 $?
printf 'subject\n\nfine body\n' > msg-ok.txt
"$GATE" --message msg-ok.txt >/dev/null 2>&1; expect "clean message passes" 0 $?
"$GATE" --message "$BASE/absent.txt" >/dev/null 2>&1; expect "missing message file is an error" 2 $?

printf 'x zqtestterm y\n' > g.txt && git add g.txt && git commit -q -m "clean-looking subject"
"$GATE" --history >/dev/null 2>&1; expect "term in history is found" 1 $?
git rm -q --cached g.txt && rm g.txt && git commit -q -m "remove it"

printf 'a token zqtestterm\n' > h.txt
"$GATE" --tree >/dev/null 2>&1; expect "term in a tracked file is found" 0 $?
git add h.txt && git commit -q -m "add h"
"$GATE" --tree >/dev/null 2>&1; expect "tree scan finds term" 1 $?

"$GATE" --make-hashes "$TERMS" > "$BASE/hashes.txt"; expect "make-hashes works" 0 $?
grep -q '^salt ' "$BASE/hashes.txt"; expect "hash list has a salt" 0 $?
! grep -q 'zqtestterm' "$BASE/hashes.txt"; expect "hash list holds no plain term" 0 $?
cp "$BASE/hashes.txt" tools/infra-gate/terms.sha256 2>/dev/null || { mkdir -p tools/infra-gate && cp "$BASE/hashes.txt" tools/infra-gate/terms.sha256; }
"$GATE" --hashed --tree >/dev/null 2>&1; expect "hashed tree scan finds the term" 1 $?
"$GATE" --hashed --history >/dev/null 2>&1; expect "hashed history scan finds the term" 1 $?
git rm -q --cached h.txt && rm h.txt && git commit -q -m "drop h"
git rm -q -r --cached tools >/dev/null 2>&1; rm -rf tools
mkdir -p tools/infra-gate && cp "$BASE/hashes.txt" tools/infra-gate/terms.sha256 && cp "$GATE" tools/infra-gate/check.sh
printf 'nothing here\n' > k.txt && git add k.txt tools && git commit -q -m "hashes only"
"$GATE" --hashed --tree >/dev/null 2>&1; expect "hashed clean tree passes" 0 $?
"$GATE" --hashed --message msg-bad.txt >/dev/null 2>&1; expect "hashed message hit is refused" 1 $?
rm -f tools/infra-gate/terms.sha256
"$GATE" --hashed --tree >/dev/null 2>&1; expect "missing hash list is an error" 2 $?
printf 'salt only\n' > tools/infra-gate/terms.sha256
"$GATE" --hashed --tree >/dev/null 2>&1; expect "hash list without hashes is an error" 2 $?
printf 'salt ab\n' > tools/infra-gate/terms.sha256
"$GATE" --hashed --tree >/dev/null 2>&1; expect "hash list with a salt but no hashes is an error" 2 $?

unset INFRA_TERMS_FILE
printf "staged\n" > "$BASE/staged.txt" && cp "$BASE/staged.txt" z.txt && git add z.txt
HOME="$BASE" "$GATE" --staged >/dev/null 2>&1; expect "missing local term list is an error, never a pass" 2 $?
git rm -q --cached z.txt && rm z.txt
export INFRA_TERMS_FILE="$TERMS"
printf "# only comments\n\n" > "$BASE/empty.txt"
printf "staged\n" > z.txt && git add z.txt
INFRA_TERMS_FILE="$BASE/empty.txt" "$GATE" --staged >/dev/null 2>&1; expect "term list with no terms is an error" 2 $?
git rm -q --cached z.txt && rm z.txt
"$GATE" --make-hashes "$BASE/empty.txt" >/dev/null 2>&1; expect "make-hashes refuses an empty list" 2 $?
"$GATE" --make-hashes "$BASE/none.txt" >/dev/null 2>&1; expect "make-hashes refuses a missing list" 2 $?

"$GATE" >/dev/null 2>&1; expect "no mode is a usage error" 2 $?
"$GATE" --bogus >/dev/null 2>&1; expect "unknown option is a usage error" 2 $?
"$GATE" --message >/dev/null 2>&1; expect "--message without a file is a usage error" 2 $?

cd "$BASE" && mkdir -p empty && cd empty && git init -q && "$GATE" --staged >/dev/null 2>&1; expect "no staged content has nothing to check" 0 $?
cd "$BASE" && "$GATE" --tree >/dev/null 2>&1; expect "outside a repository is an error" 2 $?

# --history-since scans only the commits after the given one, so a push does not rescan old history.
SINCE_REPO="$BASE/since"
mkdir -p "$SINCE_REPO" && cd "$SINCE_REPO" && git init -q -b dev && git config user.email t@example.org && git config user.name t
printf 'one\n' > s1.txt && git add s1.txt && git commit -q -m "one"
printf 'two zqtestterm\n' > s2.txt && git add s2.txt && git commit -q -m "two"
VERIFIED=$(git rev-parse HEAD)
printf 'three\n' > s3.txt && git add s3.txt && git commit -q -m "three"
"$GATE" --history >/dev/null 2>&1; expect "full history finds the old leak" 1 $?
"$GATE" --history-since "$VERIFIED" >/dev/null 2>&1; expect "history since a verified head skips an older leak" 0 $?
printf 'four zqtestterm\n' > s4.txt && git add s4.txt && git commit -q -m "four"
"$GATE" --history-since "$VERIFIED" >/dev/null 2>&1; expect "history since a verified head finds a new leak" 1 $?
"$GATE" --history-since nosuchrevision >/dev/null 2>&1; expect "an unknown history start is an error" 2 $?
"$GATE" --history-since >/dev/null 2>&1; expect "--history-since without a commit is a usage error" 2 $?
cd "$BASE"

echo
if [ "$FAILS" -eq 0 ]; then echo "all gate tests passed"; else echo "$FAILS gate test(s) failed"; fi
exit $(( FAILS > 0 ))
