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

echo "=== guard lab output check ==="

# --- Named assertions (bridge_assert! macro output) ---
# These are the ground-truth correctness checks. A keyword match is
# insufficient — the assertion must have explicitly printed PASSED.
check "[bridge] ASSERT guard/sie-before-is-1: PASSED"      "ASSERT:sie-before"
check "[bridge] ASSERT guard/sie-inside-is-0: PASSED"      "ASSERT:sie-inside"
check "[bridge] ASSERT guard/sie-after-is-1: PASSED"       "ASSERT:sie-after"
check "[bridge] ASSERT guard/nested-sie-n1-is-0: PASSED"   "ASSERT:nested-n1"
check "[bridge] ASSERT guard/nested-sie-n2-is-0: PASSED"   "ASSERT:nested-n2"
check "[bridge] ASSERT guard/nested-sie-after-g2-still-0: PASSED" "ASSERT:nested-g2-still-0"
check "[bridge] ASSERT guard/nested-sie-after-g1-restored: PASSED" "ASSERT:nested-g1-restored"

# --- Observable output (values printed by the lab) ---
check "[bridge:guard] SIE before guard:"       "output:SIE-before"
check "[bridge:guard] SIE inside guard:"       "output:SIE-inside"
check "[bridge:guard] SIE after guard:"        "output:SIE-after"
check "SIE invariant OK: 1 -> 0 -> 1"         "output:SIE-invariant-msg"
check "nested IrqSave RAII semantics verified" "output:nested-verified"
check "[bridge:guard] IrqSave overhead:"       "output:overhead"
check "rdcycle before="                        "output:rdcycle"
check "[bridge:guard] work under guard:"       "output:work"
check "axhal::cpu"                             "output:ArceOS-reference"

echo ""
echo "Result: ${pass} passed, ${fail} failed"
if [[ $fail -eq 0 ]]; then
    echo "guard student lab: ALL CHECKS PASSED"
    exit 0
fi
echo "guard student lab: SOME CHECKS FAILED" >&2
exit 1
