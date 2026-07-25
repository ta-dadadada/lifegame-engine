#!/usr/bin/env bash

set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="$(cd "${script_dir}/.." && pwd)"
dist_dir="${project_root}/dist"

if [[ "${dist_dir}" != "${project_root}/dist" ]]; then
  echo "Refusing to rebuild an unexpected output directory." >&2
  exit 1
fi

rm -rf "${dist_dir}"
mkdir -p "${dist_dir}"
cp -R "${project_root}/web/." "${dist_dir}/"
"${script_dir}/build-web.sh"
