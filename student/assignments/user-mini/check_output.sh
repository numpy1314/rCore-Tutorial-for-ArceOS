#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
    echo "usage: $0 <output-log>" >&2
    exit 2
fi

log_file="$1"
pass=0
fail=0

check_fixed() {
    local pattern="$1"
    local desc="$2"
    if grep -Fq "$pattern" "$log_file"; then
        echo "  PASS [$desc]"
        ((pass++)) || true
    else
        echo "  FAIL [$desc]: missing -> $pattern" >&2
        ((fail++)) || true
    fi
}

check_regex() {
    local pattern="$1"
    local desc="$2"
    if grep -Eq "$pattern" "$log_file"; then
        echo "  PASS [$desc]"
        ((pass++)) || true
    else
        echo "  FAIL [$desc]: missing regex -> $pattern" >&2
        ((fail++)) || true
    fi
}

echo "=== user-mini lab output check ==="

check_fixed "[bridge:user] initproc pid=" "output:initproc"
check_fixed "[bridge:user] write pid=" "output:write"
check_fixed "[bridge:user] summary pid=" "output:summary"
check_fixed "[bridge:user] event-write-count=" "output:write-cross-check"
check_fixed "[bridge:user] event-yield-count=" "output:yield-cross-check"
check_fixed "[bridge:user] mem-delta" "output:mem-delta"
check_fixed "mem_at_create=" "output:mem-at-create"
check_fixed "[bridge:user] fd-breakdown" "output:fd-breakdown"
check_fixed "[bridge] ASSERT user/write-event-count-matches: PASSED" "ASSERT:write-count"
check_fixed "[bridge] ASSERT user/yield-event-count-matches: PASSED" "ASSERT:yield-count"
check_regex "\\[bridge:user\\] event#[0-9]+ write fd=" "output:event-write"
check_regex "\\[bridge:user\\] event#[0-9]+ exit code=" "output:event-exit"

echo ""
echo "Result: ${pass} passed, ${fail} failed"
if [[ $fail -eq 0 ]]; then
    echo "user-mini student lab: ALL CHECKS PASSED"
    exit 0
fi
echo "user-mini student lab: SOME CHECKS FAILED" >&2
exit 1
