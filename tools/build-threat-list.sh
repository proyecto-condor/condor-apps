#!/usr/bin/env bash
# Rebuilds data/threat-list.txt, the list the apps ship, from condor-datos.
set -euo pipefail

usage() {
  cat <<'USAGE'
Usage: tools/build-threat-list.sh <condor-datos folder> <version>

Takes the `confirmed` threats of exports/threats.json, adds the four reserved test domains and
writes data/threat-list.txt. <version> must be higher than the one in the file, or installed
apps keep their old list. Fails if a threat falls on a brand's official domain.

Needs: node, cargo.
USAGE
}

case "${1:-}" in
  -h | --help) usage; exit 0 ;;
esac
[[ $# -eq 2 ]] || { usage >&2; exit 2; }
datos="$(cd "$1" && pwd)"
version=$2

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

domains="$(cd "$datos" && node -e '
const fs = require("fs");
const official = fs.readdirSync("brands", { recursive: true })
  .filter((file) => file.endsWith(".yaml"))
  .flatMap((file) => {
    const block = fs.readFileSync(`brands/${file}`, "utf8").match(/^official_domains:\s*\n((?:[ \t]*(?:-|#).*\n)+)/m);
    return [...(block?.[1] ?? "").matchAll(/^[ \t]*-[ \t]*["\x27]?([^\s"\x27#]+)/gm)].map((m) => m[1]);
  });
if (official.length === 0) throw new Error("no official domains found");
const threats = JSON.parse(fs.readFileSync("exports/threats.json", "utf8"))
  .filter((threat) => threat.status === "confirmed")
  .map((threat) => threat.domain);
// A listed domain also blocks its subdomains.
const clash = threats.filter((t) => official.some((o) => o === t || o.endsWith(`.${t}`) || t.endsWith(`.${o}`)));
if (clash.length) throw new Error(`official domains among the threats: ${clash}`);
const reserved = ["pagos-banco", "verifica-cuenta", "banco-falso", "pagos-acueducto"].map((n) => `${n}.test`);
console.log([...new Set([...threats, ...reserved])].join("\n"));
')"

cargo run --quiet --locked -p condor-adapters --example threat_list -- \
  data/threat-list.txt "$version" "$(date +%s)" <<<"$domains"
echo "data/threat-list.txt: $(grep -c '^block' data/threat-list.txt) domains, version $version"
