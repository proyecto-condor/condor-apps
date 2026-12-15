#!/usr/bin/env bash
# Rebuilds data/popular-domains.bin from the Majestic Million (CC BY 3.0, see data/README.md).
set -euo pipefail

usage() {
  cat <<'USAGE'
Usage: tools/build-popular-domains.sh [majestic_million.csv]

Without an argument, downloads https://downloads.majestic.com/majestic_million.csv (about
80 MB) to a temporary folder. Takes every domain of the list (column 3), reduces each to its
registrable domain and writes data/popular-domains.bin. Update the date and counts in
data/README.md after running it.
USAGE
}

case "${1:-}" in
  -h | --help) usage; exit 0 ;;
esac

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

csv="${1:-}"
if [[ -z $csv ]]; then
  work="$(mktemp -d)"
  trap 'rm -rf "$work"' EXIT
  csv="$work/majestic_million.csv"
  curl --fail --silent --show-error --output "$csv" https://downloads.majestic.com/majestic_million.csv
fi

mkdir -p data
tail -n +2 "$csv" | cut -d, -f3 |
  cargo run --quiet --locked --release -p condor-domain --example popular_domains \
    > data/popular-domains.bin
ls -l data/popular-domains.bin
