#!/usr/bin/env bash

set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="$(cd "${script_dir}/.." && pwd)"
port="${1:-8000}"

if [[ ! "${port}" =~ ^[0-9]+$ ]] || ((port < 1 || port > 65535)); then
  echo "Port must be an integer from 1 to 65535." >&2
  exit 1
fi

"${script_dir}/build-site.sh"

echo "Serving the examples at http://127.0.0.1:${port}/ (Cell Atlas) and /rules.html (Rule Lab)"
exec python3 -m http.server "${port}" \
  --bind 127.0.0.1 \
  --directory "${project_root}/dist"
