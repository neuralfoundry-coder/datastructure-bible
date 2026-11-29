#!/bin/zsh
# 장 crate 테스트: scripts/ctest.sh ch18-aes   (모든 crate 는 독립 패키지, 공용 target 은 BuildSpace)
set -e
[[ -d /Volumes/BuildSpace ]] || { echo "BuildSpace 미마운트: 중단"; exit 1; }
export CARGO_TARGET_DIR=/Volumes/BuildSpace/out/ds-book-target
cd "${0:A:h}/../code/crates/$1"
cargo fmt
cargo test -q
