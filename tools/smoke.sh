#!/bin/sh
# Smoke-tests a built versify binary: known answers, JSON, help and exit codes.
# Usage: cargo build --release && sh tools/smoke.sh target/release/versify
set -eu
bin=${1:-target/release/versify}

expect() {
  want=$1
  shift
  got=$("$bin" "$@")
  if [ "$got" != "$want" ]; then
    printf 'FAIL: versify %s\n  want: %s\n  got:  %s\n' "$*" "$want" "$got" >&2
    exit 1
  fi
}

expect_status() {
  want=$1
  shift
  set +e
  "$bin" "$@" >/dev/null 2>&1
  got=$?
  set -e
  if [ "$got" != "$want" ]; then
    printf 'FAIL: versify %s exited %s, want %s\n' "$*" "$got" "$want" >&2
    exit 1
  fi
}

expect "eng Ps 51:1 -> hebrew Ps 51:3" --from eng --to hebrew "Ps 51:1"
expect "hebrew Joel 3:1-5 -> eng Joel 2:28-32" --from hebrew --to eng "Joel 3:1-5"
expect "eng Mal 4 -> hebrew Mal 3:19-24" --from eng --to hebrew "Mal 4"
expect "eng Ps 23 -> lxx Ps 22" --from eng --to lxx "Ps 23"
"$bin" --to hebrew --json "Mal 4:1" | grep -q '"target":"Mal 3:19"'
"$bin" --list-differences Ps | head -n 1 | grep -q '^Psalms: '
"$bin" --list-differences Joel --json | grep -q '"target":"Joel 3:1-5"'
"$bin" --help | grep -q 'Usage: versify'
expect "0.1.0" --version
expect "lxx Ps 151:1 -> eng (no equivalent)
  151:1 -> -  none: Psalm 151 is in the Septuagint only" --from lxx --to eng "Ps 151:1"
expect_status 0 --list-systems
expect_status 0 --from lxx --to eng "Ps 151:1"
expect_status 1 --to hebrew "Hezekiah 1:1"
expect_status 1 --to hebrew "Ps 51:99"
expect_status 1 --to klingon "Ps 51:1"
expect_status 2 "Ps 51:1"
expect_status 2 --no-such-flag
echo "smoke test passed"
