#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
for python in python3 python py; do
  args=()
  if [[ "$python" == py ]]; then args=(-3); fi
  if "$python" "${args[@]}" -c 'import sys; raise SystemExit(sys.version_info < (3, 10))' 2>/dev/null; then
    exec "$python" "${args[@]}" "$script_dir/generate-evidence-pack.py" "$@"
  fi
done
echo "Install Python 3.10 or newer to generate the evidence pack." >&2
exit 1
