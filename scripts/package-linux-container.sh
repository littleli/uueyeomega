#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
engine=${CONTAINER_ENGINE:-podman}
"$engine" build -f packaging/linux/Containerfile -t uueyeomega-linux-builder .
"$engine" run --rm -v "$PWD:/work" -v uueyeomega-cargo:/cargo -v uueyeomega-linux-target:/work/target "$@" uueyeomega-linux-builder
