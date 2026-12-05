#!/usr/bin/env bash
# The mixin ratchet: only the library injects into the game, and its mixin count only moves on purpose.
# A new mixin raises mixins-baseline.txt in the same change (with a support-matrix row saying why no hook
# does it); a removed one lowers it, so the baseline is always the exact count.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
baseline_file="$root/mixins-baseline.txt"
baseline="$(tr -d '[:space:]' < "$baseline_file")"
if ! [[ "$baseline" =~ ^[0-9]+$ ]]; then
    echo "error: $baseline_file must hold one non-negative integer, not '$baseline'" >&2
    exit 1
fi

count="$(grep -c '^\[\[native\.mixin\]\]' "$root/mod/horizon-mod.toml" || true)"
echo "mixins: $count/$baseline"
if (( count > baseline )); then
    echo "error: mod/horizon-mod.toml has $count [[native.mixin]] rows, more than the baseline $baseline." >&2
    echo "Prefer a hook in zoof-cmd/horizon; if a mixin is needed, raise mixins-baseline.txt and add a support row." >&2
    exit 1
fi
if (( count < baseline )); then
    echo "error: mod/horizon-mod.toml has $count [[native.mixin]] rows, fewer than the baseline $baseline: lower mixins-baseline.txt to $count." >&2
    exit 1
fi

status=0
while IFS= read -r -d '' manifest; do
    if grep -q '^\[\[native\.mixin\]\]' "$manifest"; then
        echo "error: ${manifest#"$root"/} declares [[native.mixin]]: only the library may inject into the game." >&2
        status=1
    fi
done < <(find "$root/examples" -name horizon-mod.toml -print0)
exit "$status"
