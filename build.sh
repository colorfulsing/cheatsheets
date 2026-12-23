#!/usr/bin/env bash
set -euo pipefail

# Resolve the script directory portably (macOS readlink has no -f).
SCRIPT_REF="${BASH_SOURCE[0]}"
while [[ -L "${SCRIPT_REF}" ]]; do
    SCRIPT_REF_DIR="$(cd -P -- "$(dirname -- "${SCRIPT_REF}")" && pwd -P)"
    SCRIPT_REF="$(readlink "${SCRIPT_REF}")"
    [[ "${SCRIPT_REF}" != /* ]] && SCRIPT_REF="${SCRIPT_REF_DIR}/${SCRIPT_REF}"
done
SCRIPT_DIR="$(cd -P -- "$(dirname -- "${SCRIPT_REF}")" && pwd -P)"
BASE_DIR="${SCRIPT_DIR}/base"
FEATURES_DIR="${SCRIPT_DIR}/features"

canonicalize() {
    local p="$1" parent base cparent
    if [[ -d "${p}" ]]; then
        (cd -P -- "${p}" && pwd -P)
        return 0
    fi
    parent="$(dirname -- "${p}")"
    base="$(basename -- "${p}")"
    if [[ "${parent}" == "${p}" ]]; then
        printf '%s\n' "${p}"
        return 0
    fi
    cparent="$(canonicalize "${parent}")"
    case "${base}" in
        .) printf '%s\n' "${cparent}" ;;
        ..) dirname -- "${cparent}" ;;
        *) printf '%s\n' "${cparent%/}/${base}" ;;
    esac
}

same_or_inside() {
    local path="${1%/}" root="${2%/}"
    [[ "${path}" == "${root}" || "${path}" == "${root}/"* ]]
}

usage() {
    local status="${1:-1}"
    local avail="" d
    local names=()
    if [[ -d "${FEATURES_DIR}" ]]; then
        for d in "${FEATURES_DIR}"/*; do
            [[ -d "${d}" ]] || continue
            names+=("$(basename -- "${d}")")
        done
    fi
    if [[ ${#names[@]} -gt 0 ]]; then
        avail="$(printf '%s\n' "${names[@]}" | LC_ALL=C sort | tr '\n' ' ')"
        avail="${avail% }"
    fi
    cat >&2 <<EOF
Usage: $(basename -- "$0") /PATH/TO/MEMORIES[/] [FEATURE_NAME...]

Builds a memories directory from base/ plus any selected feature packs.
Accepts full prefixed names (e.g. 350_local_tickets) or short names (e.g. local_tickets).
Preserves existing local-only (0[5-9]X_*) and project-specific (9XX_*) files; merges missing patterns into an existing
.gitignore (base and feature packs) and creates inner/900_project.md (header only) when absent.
Never removes files: previously installed feature packs left unselected are reported with a warning so you can delete
them yourself.
Pick one ticket feature: 350_local_tickets or 400_external_tickets (not both).

Available features: ${avail:-none}
Example:
  $(basename -- "$0") ../my_project/docs/memories audit hardening security local_tickets
EOF
    exit "${status}"
}

if [[ $# -lt 1 ]]; then
    usage 1
fi
if [[ "$1" == "-h" || "$1" == "--help" ]]; then
    usage 0
fi

TARGET_DIR="$1"
shift
FEATURES=()
if [[ $# -gt 0 ]]; then
    FEATURES=("$@")
fi

while [[ "${TARGET_DIR}" == */ && "${TARGET_DIR}" != "/" ]]; do
    TARGET_DIR="${TARGET_DIR%/}"
done
if [[ -z "${TARGET_DIR}" ]]; then
    echo "error: target directory cannot be empty" >&2
    exit 1
fi

if [[ ! -d "${BASE_DIR}" ]]; then
    echo "error: base directory not found at ${BASE_DIR}" >&2
    exit 1
fi

TARGET_REAL="$(canonicalize "${TARGET_DIR}")"
SCRIPT_REAL="$(canonicalize "${SCRIPT_DIR}")"
BASE_REAL="$(canonicalize "${BASE_DIR}")"
FEATURES_REAL="$(canonicalize "${FEATURES_DIR}")"

if [[ -z "${TARGET_REAL}" || "${TARGET_REAL}" == "/" ]]; then
    echo "error: refusing to build into the filesystem root" >&2
    exit 1
fi
if [[ -e "${TARGET_REAL}" && ! -d "${TARGET_REAL}" ]]; then
    echo "error: target exists and is not a directory: ${TARGET_DIR}" >&2
    exit 1
fi
if same_or_inside "${TARGET_REAL}" "${BASE_REAL}" || same_or_inside "${TARGET_REAL}" "${FEATURES_REAL}" || \
   same_or_inside "${TARGET_REAL}" "${SCRIPT_REAL}"; then
    echo "error: target '${TARGET_DIR}' is inside or equals the build source tree (${SCRIPT_DIR}); choose another directory" >&2
    exit 1
fi
if same_or_inside "${SCRIPT_REAL}" "${TARGET_REAL}"; then
    echo "error: target '${TARGET_DIR}' contains the build source tree (${SCRIPT_DIR}); choose another directory" >&2
    exit 1
fi
TARGET_DIR="${TARGET_REAL}"

resolve_feature_dir() {
    local name="$1" d base
    if [[ -d "${FEATURES_DIR}/${name}" ]]; then
        printf '%s\n' "${FEATURES_DIR}/${name}"
        return 0
    fi
    local matches=()
    for d in "${FEATURES_DIR}"/*; do
        [[ -d "${d}" ]] || continue
        base="$(basename -- "${d}")"
        case "${base}" in
            [0-9][0-9][0-9]_"${name}") matches+=("${d}") ;;
        esac
    done
    if [[ ${#matches[@]} -eq 1 && -d "${matches[0]}" ]]; then
        printf '%s\n' "${matches[0]}"
        return 0
    fi
    return 1
}

name_in_resolved() {
    local needle="$1" n
    for n in ${RESOLVED_NAMES[@]+"${RESOLVED_NAMES[@]}"}; do
        [[ "${n}" == "${needle}" ]] && return 0
    done
    return 1
}

RESOLVED_DIRS=()
RESOLVED_NAMES=()

# Validate and deduplicate all requested features before modifying TARGET_DIR
for feat in ${FEATURES[@]+"${FEATURES[@]}"}; do
    if [[ -z "${feat}" || "${feat}" == */* || "${feat}" == *\\* || "${feat}" == ".." || "${feat}" == "." ]]; then
        echo "error: invalid feature name '${feat}'" >&2
        exit 1
    fi
    if ! dir="$(resolve_feature_dir "${feat}")"; then
        echo "error: unknown or ambiguous feature '${feat}' (not found in ${FEATURES_DIR})" >&2
        usage 1
    fi
    feat_name="$(basename -- "${dir}")"
    if ! name_in_resolved "${feat_name}"; then
        RESOLVED_DIRS+=("${dir}")
        RESOLVED_NAMES+=("${feat_name}")
    fi
done

has_local_tickets=0
has_external_tickets=0
for name in ${RESOLVED_NAMES[@]+"${RESOLVED_NAMES[@]}"}; do
    case "${name}" in
        350_local_tickets) has_local_tickets=1 ;;
        400_external_tickets) has_external_tickets=1 ;;
    esac
done
if [[ ${has_local_tickets} -eq 1 && ${has_external_tickets} -eq 1 ]]; then
    echo "error: pick one of 350_local_tickets or 400_external_tickets (mutually exclusive)" >&2
    exit 1
fi

copy_pack() {
    local src="$1" dst="$2"
    mkdir -p -- "${dst}"
    shopt -s dotglob nullglob
    local item base
    for item in "${src}"/*; do
        base="$(basename -- "${item}")"
        if [[ "${base}" == ".gitignore" ]]; then
            continue  # merged separately to keep target-local entries
        fi
        cp -a -- "${item}" "${dst}/"
    done
    shopt -u dotglob nullglob
}

merge_gitignore() {
    local src="$1" dst="$2" line last
    [[ -f "${src}" ]] || return 0
    if [[ ! -f "${dst}" ]]; then
        cp -a -- "${src}" "${dst}"
        return 0
    fi
    if [[ -s "${dst}" ]]; then
        last="$(tail -c 1 -- "${dst}")"
        if [[ -n "${last}" ]]; then
            printf '\n' >> "${dst}"
        fi
    fi
    while IFS= read -r line || [[ -n "${line}" ]]; do
        if ! grep -qxF -- "${line}" "${dst}"; then
            printf '%s\n' "${line}" >> "${dst}"
        fi
    done < "${src}"
}

warn_stale_features() {
    local pack_dir pack_name f d base stale_count=0
    local stale=()
    shopt -s nullglob
    for pack_dir in "${FEATURES_DIR}"/*; do
        [[ -d "${pack_dir}" ]] || continue
        pack_name="$(basename -- "${pack_dir}")"
        if name_in_resolved "${pack_name}"; then
            continue
        fi
        for f in "${pack_dir}"/inner/*.md; do
            [[ -f "${f}" ]] || continue
            base="$(basename -- "${f}")"
            if [[ -e "${TARGET_DIR}/inner/${base}" ]]; then
                stale+=("inner/${base}")
                stale_count=$((stale_count + 1))
            fi
        done
        for d in "${pack_dir}"/details/CSF_*; do
            [[ -d "${d}" ]] || continue
            base="$(basename -- "${d}")"
            if [[ -e "${TARGET_DIR}/details/${base}" ]]; then
                stale+=("details/${base}")
                stale_count=$((stale_count + 1))
            fi
        done
    done
    shopt -u nullglob
    if [[ ${stale_count} -gt 0 ]]; then
        echo "warning: feature files from unselected packs are still present in ${TARGET_DIR}:" >&2
        printf '  %s\n' "${stale[@]}" >&2
        echo "warning: build.sh never removes files; delete them yourself if they are no longer wanted (local-only 0[5-9]X_* and project 9XX_* files are preserved)." >&2
    fi
}

mkdir -p -- "${TARGET_DIR}/inner" "${TARGET_DIR}/details"

echo "Installing base -> ${TARGET_DIR}"
copy_pack "${BASE_DIR}" "${TARGET_DIR}"
merge_gitignore "${BASE_DIR}/.gitignore" "${TARGET_DIR}/.gitignore"

if [[ ! -e "${TARGET_DIR}/inner/900_project.md" ]]; then
    printf '%s\n' '# Project Memories (project-specific, band 900–999)' > "${TARGET_DIR}/inner/900_project.md"
fi

if [[ ${#RESOLVED_DIRS[@]} -gt 0 ]]; then
    for i in "${!RESOLVED_DIRS[@]}"; do
        echo "Installing feature '${RESOLVED_NAMES[$i]}' -> ${TARGET_DIR}"
        copy_pack "${RESOLVED_DIRS[$i]}" "${TARGET_DIR}"
        merge_gitignore "${RESOLVED_DIRS[$i]}/.gitignore" "${TARGET_DIR}/.gitignore"
    done
fi

warn_stale_features

if [[ ${#RESOLVED_NAMES[@]} -gt 0 ]]; then
    echo "Done. Built memories at ${TARGET_DIR} (base + ${RESOLVED_NAMES[*]})."
else
    echo "Done. Built memories at ${TARGET_DIR} (base)."
fi
