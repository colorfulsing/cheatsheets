#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "$(readlink -f -- "${BASH_SOURCE[0]}")")" && pwd)"
BASE_DIR="${SCRIPT_DIR}/base"
FEATURES_DIR="${SCRIPT_DIR}/features"

usage() {
    local avail
    avail="$(find "${FEATURES_DIR}" -mindepth 1 -maxdepth 1 -type d -printf '%f ' 2>/dev/null | sed 's/ $//')"
    cat >&2 <<EOF
Usage: $(basename -- "$0") /PATH/TO/MEMORIES[/] [FEATURE_NAME...]

Builds a memories directory from base/ plus any selected feature packs.
Preserves existing local-only (0[5-9]X_*) and project-specific (9XX_*) files.

Available features: ${avail:-none}
Example:
  $(basename -- "$0") ./docs/memories audit hardening security
EOF
    exit 1
}

if [[ $# -lt 1 || "$1" == "-h" || "$1" == "--help" ]]; then
    usage
fi

TARGET_DIR="${1%/}"
shift
FEATURES=("$@")

if [[ -z "${TARGET_DIR}" ]]; then
    echo "error: target directory cannot be empty" >&2
    exit 1
fi

if [[ ! -d "${BASE_DIR}" ]]; then
    echo "error: base directory not found at ${BASE_DIR}" >&2
    exit 1
fi

# Validate all requested features before modifying TARGET_DIR
for feat in "${FEATURES[@]}"; do
    if [[ "${feat}" == */* || "${feat}" == ".." || "${feat}" == "." ]]; then
        echo "error: invalid feature name '${feat}'" >&2
        exit 1
    fi
    if [[ ! -d "${FEATURES_DIR}/${feat}" ]]; then
        echo "error: unknown feature '${feat}' (not found in ${FEATURES_DIR})" >&2
        usage
    fi
done

copy_pack() {
    local src="$1"
    local dst="$2"
    mkdir -p "${dst}"
    cp -a "${src}/." "${dst}/"
}

mkdir -p "${TARGET_DIR}/inner" "${TARGET_DIR}/details"

echo "Installing base -> ${TARGET_DIR}"
copy_pack "${BASE_DIR}" "${TARGET_DIR}"

for feat in "${FEATURES[@]}"; do
    echo "Installing feature '${feat}' -> ${TARGET_DIR}"
    copy_pack "${FEATURES_DIR}/${feat}" "${TARGET_DIR}"
done

echo "Done. Built memories at ${TARGET_DIR} (base${FEATURES:+ + ${FEATURES[*]}})."
