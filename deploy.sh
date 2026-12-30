#!/bin/bash
set -euo pipefail
usage() { echo "Usage: $0 [--help]"; }
case ${1-} in
    --help|-h) usage; exit 0 ;;
esac
if (( $# )); then
    usage >&2
    exit 2
fi
cd "$(dirname "$0")"
../../system/secrets-broker/install-cli.sh .
