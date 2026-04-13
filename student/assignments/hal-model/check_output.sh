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

echo "=== hal-model lab output check ==="

check "[bridge:hal] cpu_id=0" "output:cpu-id"
check "[bridge] ASSERT hal/cpu-id-is-0: PASSED" "ASSERT:cpu-id"
check "[bridge:hal] irq-transition" "output:irq-transition"
check "[bridge] ASSERT hal/irq-enabled: PASSED" "ASSERT:irq-enabled"
check "[bridge] ASSERT hal/time-monotonic: PASSED" "ASSERT:time-monotonic"
check "[bridge] ASSERT hal/time-nanos-monotonic: PASSED" "ASSERT:time-nanos-monotonic"
check "[bridge:hal] monotonic-us" "output:time"
check "[bridge] ASSERT hal/virt-to-phys-nonzero: PASSED" "ASSERT:virt-to-phys"
check "[bridge] ASSERT hal/phys-to-virt-identity: PASSED" "ASSERT:phys-to-virt"
check "[bridge:hal] addr sentinel_va=" "output:addr"
check "[bridge:hal] mem-regions count=" "output:mem-regions"
check "[bridge] ASSERT hal/mem-regions-nonempty: PASSED" "ASSERT:mem-regions"
check "[bridge] ASSERT hal/free-region-present: PASSED" "ASSERT:free-region"
check "[bridge] ASSERT hal/mmio-region-present: PASSED" "ASSERT:mmio-region"
check "[bridge:hal] region name=.text" "output:region-text"
check "[bridge:hal] region name=free" "output:region-free"
check "[bridge:hal] region name=mmio" "output:region-mmio"
check "[bridge:hal] semantic bridge only:" "output:semantic-note"

echo ""
echo "Result: ${pass} passed, ${fail} failed"
if [[ $fail -eq 0 ]]; then
    echo "hal-model student lab: ALL CHECKS PASSED"
    exit 0
fi
echo "hal-model student lab: SOME CHECKS FAILED" >&2
exit 1
