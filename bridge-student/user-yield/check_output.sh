#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
    echo "usage: $0 <output-log>" >&2
    exit 2
fi

log_file="$1"
pass=0
fail=0

check() {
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

echo "=== user-yield lab output check ==="

# --- Named assertions ---
check "[bridge] ASSERT user/yield-event-count-matches: PASSED"  "ASSERT:yield-count"

# --- Observable output ---
check "[bridge:user] yield pid="                    "output:yield"
check "ts_us="                                      "output:timestamp"
check "yield-budget EXCEEDED"                       "output:budget-exceeded"
check "[bridge:user] summary pid="                  "output:summary"
check "yields="                                     "output:yields"
check "[bridge:user] trace-buffer events="          "output:trace-buffer"
check "event-yield-count="                          "output:yield-crossval"
check "yield-budget:"                               "output:budget-status"
check "status="                                     "output:budget-status-val"
check "yield ts="                                    "output:event-yield"
check "dt="                                         "output:dt"
check "[bridge-user] returned from yield"           "output:returned"
check "[bridge-user] yield step"                    "output:step"

echo ""
echo "Result: ${pass} passed, ${fail} failed"
if [[ $fail -eq 0 ]]; then
    echo "user-yield student lab: ALL CHECKS PASSED"
    exit 0
fi
echo "user-yield student lab: SOME CHECKS FAILED" >&2
exit 1
