#!/bin/sh
# Run from the Pi's desktop, in the directory containing zeus2 and the test carts.
set -eu
rounds=${ROUNDS:-3}
seconds=${SECONDS_PER_RUN:-63}
if [ "$#" -eq 0 ]; then set -- coast grid duel; fi
reports=$(mktemp -d ./supercar-reports-XXXXXX)
echo "Writing Zeus reports to $reports"
n=1
while [ "$n" -le "$rounds" ]; do
    for cart do
        name=$(basename "$cart" .zcart)
        file=${cart%.zcart}.zcart
        profile=$(mktemp -d "$reports"/profile-XXXXXX)
        echo "Round $n of $rounds   $name"
        ./zeus2 "$file" --fullscreen --seconds "$seconds" --data "$profile" --report "$reports/$name-$n.json"
    done
    n=$((n+1))
done
python3 - "$reports" <<'PY'
import json, pathlib, sys
errors = []
for path in sorted(pathlib.Path(sys.argv[1]).glob("*.json")):
    r = json.loads(path.read_text())
    print(f"{path.stem:20s}  {r['fps']:.2f} fps   p95 {r['interval_p95_us']/1000:.2f} ms   "
          f"{r['repeats']} repeats   {r['audio_underruns']} audio underruns")
    if (r['picture'] != [1280, 720] or not r['fullscreen'] or r['errors'] or
        r['exit_status'] or r['undeclared_pipelines'] or r['end_reason'] != 'seconds'):
        errors.append(path.name)
if errors:
    sys.exit("Review failed runs in " + ", ".join(errors))
PY
