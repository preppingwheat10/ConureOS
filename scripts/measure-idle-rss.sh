#!/usr/bin/env bash
set -euo pipefail

# ConureOS Idle RSS Auditor
# Measures actual system memory usage against the < 1024 MiB idle target and
# optionally records the measured result in README.md.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
LIMIT_MIB=1024
UPDATE_README=0
JSON_OUT=""

usage() {
    cat <<'EOF'
Usage: measure-idle-rss.sh [OPTIONS]

Options:
  --limit-mib <N>    Idle RAM ceiling in MiB (default: 1024)
  --json-out <path>  Write JSON report to file
  --update-readme    Update the measured RSS log block in README.md
  -h, --help         Show this help text
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --limit-mib)
            LIMIT_MIB="${2:-1024}"
            shift 2
            ;;
        --json-out)
            JSON_OUT="${2:-}"
            shift 2
            ;;
        --update-readme)
            UPDATE_README=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "ERROR: Unknown option: $1" >&2
            exit 1
            ;;
    esac
done

MEM_TOTAL_KIB="$(awk '/^MemTotal:/ {print $2}' /proc/meminfo)"
MEM_AVAIL_KIB="$(awk '/^MemAvailable:/ {print $2}' /proc/meminfo)"
MEM_USED_KIB=$((MEM_TOTAL_KIB - MEM_AVAIL_KIB))
MEM_USED_MIB=$((MEM_USED_KIB / 1024))
MEM_TOTAL_MIB=$((MEM_TOTAL_KIB / 1024))
MEM_AVAIL_MIB=$((MEM_AVAIL_KIB / 1024))
TIMESTAMP="$(date -u '+%Y-%m-%dT%H:%M:%SZ')"
KERNEL="$(uname -r)"
ARCH="$(uname -m)"

STATUS="PASS"
if (( MEM_USED_MIB >= LIMIT_MIB )); then
    STATUS="OVER_BUDGET"
fi

echo "=== ConureOS Idle RSS Audit (${TIMESTAMP}) ==="
echo "Host/Kernel : ${ARCH} / ${KERNEL}"
echo "MemTotal    : ${MEM_TOTAL_MIB} MiB"
echo "MemAvailable: ${MEM_AVAIL_MIB} MiB"
echo "Active Used : ${MEM_USED_MIB} MiB (budget: < ${LIMIT_MIB} MiB) -> ${STATUS}"
echo ""
echo "Top 15 processes by RSS:"
ps -eo pid,comm,rss --sort=-rss | head -n 16 | awk 'NR==1 {printf "  %-8s %-24s %s\n", $1, $2, "RSS(MiB)"; next} {printf "  %-8s %-24s %.1f\n", $1, $2, $3/1024}'

if [[ -n "${JSON_OUT}" ]]; then
    jq -n \
        --arg ts "${TIMESTAMP}" \
        --arg arch "${ARCH}" \
        --arg kernel "${KERNEL}" \
        --arg status "${STATUS}" \
        --argjson total_mib "${MEM_TOTAL_MIB}" \
        --argjson avail_mib "${MEM_AVAIL_MIB}" \
        --argjson used_mib "${MEM_USED_MIB}" \
        --argjson limit_mib "${LIMIT_MIB}" \
        '{timestamp:$ts, arch:$arch, kernel:$kernel, status:$status, mem_total_mib:$total_mib, mem_available_mib:$avail_mib, active_used_mib:$used_mib, limit_mib:$limit_mib}' \
        > "${JSON_OUT}"
    echo ""
    echo "Wrote JSON report: ${JSON_OUT}"
fi

if [[ "${UPDATE_README}" -eq 1 && -f "${REPO_ROOT}/README.md" ]]; then
    LINE="- **Measured Boot RSS (${TIMESTAMP}):** \`${MEM_USED_MIB} MiB / ${MEM_TOTAL_MIB} MiB\` active used on \`${ARCH} ${KERNEL}\` (budget \`< ${LIMIT_MIB} MiB\`: **${STATUS}**)"
    python3 - "${REPO_ROOT}/README.md" "${LINE}" <<'PY'
import pathlib, re, sys
readme = pathlib.Path(sys.argv[1])
line = sys.argv[2]
text = readme.read_text(encoding="utf-8")
replacement = f"<!-- RSS_LOG_START -->\n{line}\n<!-- RSS_LOG_END -->"
new_text, count = re.subn(r"<!-- RSS_LOG_START -->.*?<!-- RSS_LOG_END -->", replacement, text, flags=re.S)
if count != 1:
    print("ERROR: README RSS_LOG markers not found", file=sys.stderr)
    sys.exit(1)
readme.write_text(new_text, encoding="utf-8")
PY
    echo "Updated README.md RSS log."
fi

[[ "${STATUS}" == "PASS" ]]
