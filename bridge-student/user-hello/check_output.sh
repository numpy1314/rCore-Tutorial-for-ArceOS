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

echo "=== user-hello lab output check ==="

# --- Named assertions ---
check "[bridge] ASSERT user/write-event-count-matches: PASSED"  "ASSERT:write-count"
check "[bridge] ASSERT user/yield-event-count-matches: PASSED"  "ASSERT:yield-count"

# --- Observable output ---
check "[bridge:user] initproc pid="                 "output:initproc"
check "mem_at_create="                              "output:mem_at_create"
check "[bridge:user] write pid="                    "output:write"
check "ts_us="                                      "output:timestamp"
check "[bridge:user] exit pid="                     "output:exit"
check "mem_at_exit="                                "output:mem_at_exit"
check "[bridge:user] summary pid="                  "output:summary"
check "[bridge:user] fd-breakdown"                  "output:fd-breakdown"
check "stdout="                                     "output:stdout"
check "stderr="                                     "output:stderr"
check "[bridge:user] mem-delta"                     "output:mem-delta"
check "delta="                                      "output:delta"
check "[bridge:user] trace-buffer events="          "output:trace-buffer"
check "event-write-count="                          "output:write-crossval"
check "event-yield-count="                          "output:yield-crossval"
check "[bridge:user] event#0"                       "output:event0"
check "dt="                                         "output:dt"
check "[bridge-user] hello from rcore bridge app"   "output:hello"
check "[bridge-user] hello on stderr"               "output:stderr-msg"

echo ""
echo "Result: ${pass} passed, ${fail} failed"
if [[ $fail -eq 0 ]]; then
    echo "user-hello student lab: ALL CHECKS PASSED"
    exit 0
fi
echo "user-hello student lab: SOME CHECKS FAILED" >&2
exit 1
