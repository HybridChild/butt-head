#!/bin/bash

# format.sh - Run cargo fmt for all subprojects

set -e
cd "$(dirname "$0")/.."

echo "Formatting butt-head workspace..."

# Root project
echo "  [1/5] Root project"
cargo fmt

# Examples
echo "  [2/5] examples/native"
(cd examples/native && cargo fmt)

echo "  [3/5] examples/stm32f0"
(cd examples/stm32f0 && cargo fmt)

echo "  [4/5] examples/stm32f0-embassy"
(cd examples/stm32f0-embassy && cargo fmt)

# Tools
echo "  [5/5] tools/binary-analyzer/test-binary"
(cd tools/binary-analyzer/test-binary && cargo fmt)

echo ""
echo "Format complete!"
