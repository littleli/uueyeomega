#!/bin/sh
# Fast cross-compilation on ARM hosts; dependency resolution runs in amd64 Debian.
set -eu
cd "$(dirname "$0")/.."
engine=${CONTAINER_ENGINE:-podman}
"$engine" build -f packaging/linux/Containerfile -t uueyeomega-linux-builder .
"$engine" build --build-arg BUILDER_IMAGE=uueyeomega-linux-builder:latest -f packaging/linux/Containerfile.x64-cross -t uueyeomega-linux-x64-cross .
"$engine" build --platform linux/amd64 -f packaging/linux/Containerfile.x64-package -t uueyeomega-linux-x64-packager .
"$engine" run --rm -v "$PWD:/work" -v uueyeomega-cargo:/cargo -v uueyeomega-linux-target:/work/target uueyeomega-linux-x64-cross
"$engine" run --rm --platform linux/amd64 -v "$PWD:/work" uueyeomega-linux-x64-packager
