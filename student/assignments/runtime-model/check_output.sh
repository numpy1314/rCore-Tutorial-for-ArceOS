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

echo "=== runtime-model lab output check ==="
check "[bridge:rt] t0=" "output:time"
check "[bridge] ASSERT rt/time-monotonic: PASSED" "ASSERT:time"
check "[bridge] ASSERT rt/satp-root-nonzero: PASSED" "ASSERT:satp"
check "[bridge] ASSERT rt/irq-enabled-window: PASSED" "ASSERT:irq"
check "phase-map alloc=true fs=true multitask=model-only trap=model-only" "output:phase-map"
check "runtime note: this lab models axtask/axruntime phases without replacing the rCore boot entry" "output:runtime-note"

echo ""
echo "Result: ${pass} passed, ${fail} failed"
if [[ $fail -eq 0 ]]; then
    echo "runtime-model student lab: ALL CHECKS PASSED"
    exit 0
fi
echo "runtime-model student lab: SOME CHECKS FAILED" >&2
exit 1
