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

echo "=== fs-axfs lab output check ==="
check "[bridge:fsx] configured_backend=axfs active_backend=fatfs" "output:backend"
check "[bridge] ASSERT fs/apps-nonempty: PASSED" "ASSERT:apps"
check "[bridge:fsx] block backend=easy-fs size=512" "output:block"
check "[bridge] ASSERT fs/block-size-512: PASSED" "ASSERT:block-size"
check "[bridge:fsx] readback=bridge fs axfs prototype: fatfs backend active" "output:readback"
check "[bridge] ASSERT fs/readback: PASSED" "ASSERT:readback"
check "[bridge:fsx] trunc-readback=fatfs truncation ok" "output:trunc-readback"
check "[bridge] ASSERT fs/trunc-readback: PASSED" "ASSERT:trunc-readback"
check "migration note: FS_BACKEND=axfs now uses a FAT image and fatfs data path" "output:migration-note"

echo ""
echo "Result: ${pass} passed, ${fail} failed"
if [[ $fail -eq 0 ]]; then
    echo "fs-axfs student lab: ALL CHECKS PASSED"
    exit 0
fi
echo "fs-axfs student lab: SOME CHECKS FAILED" >&2
exit 1
