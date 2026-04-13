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

echo "=== crate-axlog lab output check ==="

check "[bridge:crate-axlog] ArceOS axlog crate bridging demo" "output:banner"
check "[bridge] ASSERT crate-axlog/basic-output: PASSED" "ASSERT:basic-output"
check "[bridge:crate-axlog] Check os/src/arceos_crates.rs for LogIf impl" "output:adapter-path"
check "[bridge:crate-axlog] LogIf provides:" "output:feature-list"
check "[bridge:crate-axlog] Bridge complete - axlog crate successfully integrated" "output:completion"

echo ""
echo "Result: ${pass} passed, ${fail} failed"
if [[ $fail -eq 0 ]]; then
    echo "crate-axlog student lab: ALL CHECKS PASSED"
    exit 0
fi
echo "crate-axlog student lab: SOME CHECKS FAILED" >&2
exit 1
