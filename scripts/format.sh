#!/bin/bash

# format.sh - Run cargo fmt for all subprojects

set -e
cd "$(dirname "$0")/.."

echo "Formatting butt-head workspace..."

# Root project
echo "  [1/7] Root project"
cargo fmt

# Examples
echo "  [2/7] examples/native"
(cd examples/native && cargo fmt)

echo "  [3/7] examples/stm32f0"
(cd examples/stm32f0 && cargo fmt)

echo "  [4/7] examples/stm32f0-embassy"
(cd examples/stm32f0-embassy && cargo fmt)

# Tools
echo "  [5/7] tools/benchmark/rp2040"
(cd tools/benchmark/rp2040 && cargo fmt)

echo "  [6/7] tools/benchmark/rp2350"
(cd tools/benchmark/rp2350 && cargo fmt)

echo "  [7/7] tools/binary-analyzer/test-binary"
(cd tools/binary-analyzer/test-binary && cargo fmt)

echo ""
echo "Format complete!"
