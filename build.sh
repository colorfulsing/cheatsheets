#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "$(readlink -f -- "${BASH_SOURCE[0]}")")" && pwd)"
BASE_DIR="${SCRIPT_DIR}/base"
FEATURES_DIR="${SCRIPT_DIR}/features"

usage() {
    local avail
    avail="$(find "${FEATURES_DIR}" -mindepth 1 -maxdepth 1 -type d -printf '%f\n' 2>/dev/null | LC_ALL=C sort | tr '\n' ' ' | sed 's/ $//')"
    cat >&2 <<EOF
Usage: $(basename -- "$0") /PATH/TO/MEMORIES[/] [FEATURE_NAME...]

Builds a memories directory from base/ plus any selected feature packs.
Accepts full prefixed names (e.g. 350_local_tickets) or short names (e.g. local_tickets).
Preserves existing local-only (0[5-9]X_*) and project-specific (9XX_*) files.

Available features: ${avail:-none}
Example:
  $(basename -- "$0") ./docs/memories audit hardening security local_tickets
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

resolve_feature_dir() {
    local name="$1"
    if [[ -d "${FEATURES_DIR}/${name}" ]]; then
        printf '%s\n' "${FEATURES_DIR}/${name}"
        return 0
    fi
    local matches=()
    shopt -s nullglob
    matches=("${FEATURES_DIR}"/[0-9][0-9][0-9]_"${name}")
    shopt -u nullglob
    if [[ ${#matches[@]} -eq 1 && -d "${matches[0]}" ]]; then
        printf '%s\n' "${matches[0]}"
        return 0
    fi
    return 1
}

RESOLVED_DIRS=()
RESOLVED_NAMES=()

# Validate all requested features before modifying TARGET_DIR
for feat in "${FEATURES[@]}"; do
    if [[ "${feat}" == */* || "${feat}" == ".." || "${feat}" == "." ]]; then
        echo "error: invalid feature name '${feat}'" >&2
        exit 1
    fi
    if ! dir="$(resolve_feature_dir "${feat}")"; then
        echo "error: unknown or ambiguous feature '${feat}' (not found in ${FEATURES_DIR})" >&2
        usage
    fi
    RESOLVED_DIRS+=("${dir}")
    RESOLVED_NAMES+=("$(basename -- "${dir}")")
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

for i in "${!RESOLVED_DIRS[@]}"; do
    echo "Installing feature '${RESOLVED_NAMES[$i]}' -> ${TARGET_DIR}"
    copy_pack "${RESOLVED_DIRS[$i]}" "${TARGET_DIR}"
done

echo "Done. Built memories at ${TARGET_DIR} (base${RESOLVED_NAMES:+ + ${RESOLVED_NAMES[*]}})."
