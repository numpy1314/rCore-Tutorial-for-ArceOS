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

echo "=== alloc lab output check ==="

# --- Named assertions ---
check "[bridge] ASSERT alloc/chunk_a_align8: PASSED"    "ASSERT:chunk_a_align"
check "[bridge] ASSERT alloc/chunk_c_align16: PASSED"   "ASSERT:chunk_c_align"
check "[bridge] ASSERT alloc/arena_invariant: PASSED"   "ASSERT:arena_invariant"
check "[bridge] ASSERT alloc/boundary_aa: PASSED"       "ASSERT:boundary_aa"
check "[bridge] ASSERT alloc/boundary_bb: PASSED"       "ASSERT:boundary_bb"
check "[bridge] ASSERT alloc/boundary_cc: PASSED"       "ASSERT:boundary_cc"

# --- Observable output ---
check "[bridge:alloc] before: allocator="               "output:before"
check "pages_used="                                     "output:pages_used"
check "[bridge:alloc] arena chunk_a:"                   "output:chunk_a"
check "[bridge:alloc] arena chunk_b:"                   "output:chunk_b"
check "[bridge:alloc] arena chunk_c:"                   "output:chunk_c"
check "[bridge:alloc] arena: used="                     "output:arena-used"
check "used+remaining=4096 OK"                          "output:arena-invariant-msg"
check "[bridge:alloc] boxes_after_alloc used="          "output:boxes-alloc"
check "[bridge:alloc] boxes_after_drop used="           "output:boxes-drop"
check "[bridge:alloc] fragmentation: delta="            "output:frag-delta"
check "[bridge:alloc] contiguous: start="               "output:contiguous"
check "[bridge:alloc] boundary check:"                  "output:boundary"
check "[bridge:alloc] after: allocator="                "output:after"
check "[bridge:alloc] delta: bytes=+"                   "output:delta"

echo ""
echo "Result: ${pass} passed, ${fail} failed"
if [[ $fail -eq 0 ]]; then
    echo "alloc student lab: ALL CHECKS PASSED"
    exit 0
fi
echo "alloc student lab: SOME CHECKS FAILED" >&2
exit 1
