#!/bin/sh
# Run the local (L3) desktop scenarios in the current graphical session with
# temporary configs, print a summary and write it to
# target/test-results/linux/<date>.txt. Usage: e2e-local.sh [--no-mapper]
set -u

command -v timeout >/dev/null 2>&1 || {
    echo "GNU timeout (coreutils) is required." >&2
    exit 1
}

repo_dir=$(CDPATH= cd -- "$(dirname -- "$0")/../../.." && pwd)
cd -- "$repo_dir" || exit 1
if [ -z "${WAYLAND_DISPLAY:-}${DISPLAY:-}" ]; then
    echo 'A graphical session is required.' >&2
    exit 1
fi
run_mapper=true
[ "${1:-}" = --no-mapper ] && run_mapper=false

logs=$(mktemp -d "${TMPDIR:-/tmp}/tecloid-e2e-local.XXXXXXXX")
summary="$logs/summary.txt"
passed=0
failed=0

# run <name> <command…>: run one scenario, keep its log, record the outcome.
run() {
    name=$1
    shift
    printf '%-28s ' "$name"
    if timeout --kill-after=5s 180s "$@" > "$logs/$name.log" 2>&1; then
        result=passed
        passed=$((passed + 1))
    else
        status=$?
        result="FAILED (exit $status; log: $logs/$name.log)"
        if [ "$status" -eq 124 ] || [ "$status" -eq 137 ]; then
            result="TIMEOUT (180s; log: $logs/$name.log)"
        fi
        failed=$((failed + 1))
    fi
    echo "$result"
    echo "- $name: $result" >> "$summary"
}

echo 'Building the shell with Spell…'
if ! cargo build --locked -p slint-shell --features spell --examples --bins; then
    echo 'Build failed.' >&2
    exit 1
fi
binary=target/debug/tecloid
version=$("$binary" --version)
commit=$(git rev-parse --short HEAD)
git diff --quiet HEAD || commit="$commit (with uncommitted changes)"
plasma=$(plasmashell --version 2>/dev/null || echo 'not detected')
{
    echo "Date: $(date '+%F %T %z')"
    echo "Commit: $commit"
    echo "Version: $version"
    echo "Session: ${XDG_SESSION_TYPE:-unknown}, ${XDG_CURRENT_DESKTOP:-unknown}; $plasma"
    echo "Kernel: $(uname -sr)"
    echo
} > "$summary"

for example in 'editor --smoke' interactions rules library macros menus popup-grid \
    undo-redo inline-edit drag-scroll notifications accessibility keyboard-navigation \
    contrast-scaling layer-keys small-window; do
    # shellcheck disable=SC2086 # split the example name from its arguments
    set -- $example
    name=$1
    shift
    run "example-$name" cargo run --locked -q -p slint-shell --features spell --example "$name" -- "$@"
done
run example-small-window-pseudo env TECLOID_SMALL_LANGUAGE=qps-ploc TECLOID_SMALL_TEXT_SCALE=1.3 \
    cargo run --locked -q -p slint-shell --features spell --example small-window
run check-recovery python3 apps/slint-shell/scripts/check/check-recovery.py --binary "$binary" --popups spell
run check-preferences env TECLOID_BIN="$binary" python3 apps/slint-shell/scripts/check/check-preferences.py
run check-worker-crash python3 apps/slint-shell/scripts/check/check-worker-crash.py "$binary"
run check-linux-install python3 apps/slint-shell/scripts/release/check-linux-install.py
if $run_mapper; then
    run mapper-driver cargo test --locked -q -p tecloid-core --lib uinput_adapter_ -- --ignored
    run mapper-e2e cargo test --locked -q -p tecloid-core --test mapper_e2e -- --ignored
fi

echo
echo "Passed: $passed, failed: $failed" | tee -a "$summary"
results=${CARGO_TARGET_DIR:-target}/test-results/linux
mkdir -p -- "$results"
result_file="$results/$(date +%F).txt"
n=2
while [ -e "$result_file" ]; do
    result_file="$results/$(date +%F)-$n.txt"
    n=$((n + 1))
done
{
    cat -- "$summary"
    echo
    echo 'Manual acceptance on real hardware (docs/testing.md,'
    echo '"Before a release"): not recorded yet.'
} > "$result_file"
echo "Summary: $result_file"
[ "$failed" -eq 0 ]
