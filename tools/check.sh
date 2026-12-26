#!/bin/bash
# Run every test, all the test programs side by side. Says only what went wrong,
# and how long each took.
cd "$(dirname "$0")/.." || exit 1
cargo test --workspace --no-run --message-format=json 2>/dev/null | python3 -c '
import json, sys
for l in sys.stdin:
    try: m = json.loads(l)
    except ValueError: continue
    if m.get("profile", {}).get("test") and m.get("executable"):
        print(m["executable"], m["manifest_path"].rsplit("/", 1)[0])' > target/tests.txt
[ -s target/tests.txt ] || { cargo test --workspace --no-run; exit 1; }
logs=$(mktemp -d); pids=()
while read -r exe dir; do
    name=$(basename "$exe")
    (cd "$dir" && CARGO_MANIFEST_DIR=$dir "$exe" "$@" > "$logs/$name" 2>&1; echo $? > "$logs/$name.code") &
    pids+=($!)
done < target/tests.txt
wait "${pids[@]}"
bad=0; ran=0
for c in "$logs"/*.code; do
    f=${c%.code}
    ran=$((ran + $(grep -c '^test .* ok$' "$f")))
    if [ "$(cat "$c")" != 0 ]; then bad=1; echo "== $(basename "$f")"; grep -vE '^test .* ok$|^$' "$f"; fi
done
[ $bad = 0 ] && echo "all $ran tests passed"
rm -r "$logs"
exit $bad
