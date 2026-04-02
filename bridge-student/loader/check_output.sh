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

echo "=== loader lab output check ==="

# --- Named assertions ---
check "[bridge] ASSERT loader/elf-magic: PASSED"            "ASSERT:elf-magic"
check "[bridge] ASSERT loader/entry-in-PT_LOAD: PASSED"     "ASSERT:entry-in-load"
check "[bridge] ASSERT loader/cross-entry: PASSED"          "ASSERT:cross-entry"
check "[bridge] ASSERT loader/cross-stack_base: PASSED"     "ASSERT:cross-stack"

# --- Observable output ---
check "[bridge:loader] ELF magic OK"                        "output:magic"
check "[bridge:loader:elf] app=bridge_hello"                "output:elf-header"
check "[bridge:loader] PT_LOAD"                             "output:ptload"
check "bss="                                                "output:bss"
check "is inside this PT_LOAD"                              "output:entry-in-load"
check "[bridge:loader] manual stack_base:"                  "output:manual-stack"
check "max_vend="                                           "output:max_vend"
check "[bridge:loader] rCore from_elf:"                     "output:rcore-from_elf"
check "cross-validation: entry OK"                          "output:cross-msg"
check "[bridge:loader] area#0:"                             "output:area0"

echo ""
echo "Result: ${pass} passed, ${fail} failed"
if [[ $fail -eq 0 ]]; then
    echo "loader student lab: ALL CHECKS PASSED"
    exit 0
fi
echo "loader student lab: SOME CHECKS FAILED" >&2
exit 1
