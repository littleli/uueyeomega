#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
engine=${CONTAINER_ENGINE:-podman}
"$engine" build -f packaging/linux/Containerfile -t uueyeomega-linux-builder .
"$engine" build --build-arg BUILDER_IMAGE=uueyeomega-linux-builder:latest -f packaging/windows/Containerfile -t uueyeomega-windows-builder .
"$engine" run --rm -v "$PWD:/work" -v uueyeomega-cargo:/cargo -v uueyeomega-windows-target:/work/target "$@" uueyeomega-windows-builder
