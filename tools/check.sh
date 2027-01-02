#!/bin/bash
# Run every test, the test programs side by side. Says only what went wrong.
# Most of them build the whole tower, two or three gigabytes each, so no more than
# four run at once: with four cores that is no slower, and it fits in sixteen.
# The ones that draw take four and a half, and so does the game. They go first,
# and only two others run beside them.
cd "$(dirname "$0")/.." || exit 1
cargo test --workspace --no-run --message-format=json 2>/dev/null | python3 -c '
import json, sys
for l in sys.stdin:
    try: m = json.loads(l)
    except ValueError: continue
    if m.get("profile", {}).get("test") and m.get("executable"):
        print(m["executable"], m["manifest_path"].rsplit("/", 1)[0])' > target/tests.txt
[ -s target/tests.txt ] || { cargo test --workspace --no-run; exit 1; }
# What is let go of while a world is being built is handed back at once.
export MALLOC_MMAP_THRESHOLD_=131072 MALLOC_TRIM_THRESHOLD_=131072
logs=$(mktemp -d)
one() { # name program folder arguments...
    (cd "$3" && CARGO_MANIFEST_DIR=$3 "$2" "${@:4}" > "$logs/$1" 2>&1; echo $? > "$logs/$1.code") &
}
read -r exe dir < <(grep '/crates/spire$' target/tests.txt)
one drawing "$exe" "$dir" shot:: "$@"
# The longest first, so that nothing long is left till last.
order() { grep -E '/(places|spire|whole)-' target/tests.txt; grep -vE '/(places|spire|whole)-' target/tests.txt; }
while read -r e d; do
    while [ "$(jobs -rp | wc -l)" -ge "$([ -e "$logs/drawing.code" ] && echo 4 || echo 3)" ]; do wait -n; done
    if [ "$e" = "$exe" ]; then one "$(basename "$e")" "$e" "$d" --skip shot:: "$@"; else one "$(basename "$e")" "$e" "$d" "$@"; fi
done < <(order)
wait
bad=0; ran=0
for c in "$logs"/*.code; do
    f=${c%.code}
    ran=$((ran + $(grep -c '^test .* ok$' "$f")))
    if [ "$(cat "$c")" != 0 ]; then bad=1; echo "== $(basename "$f")"; grep -vE '^test .* ok$|^$' "$f"; fi
done
[ $bad = 0 ] && echo "all $ran tests passed"
rm -r "$logs"
exit $bad
