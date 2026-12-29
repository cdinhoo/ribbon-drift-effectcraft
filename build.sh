#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p build
rustc --test ribbon.rs -o build/test
build/test
rustc --target wasm32-unknown-unknown --crate-type cdylib -C panic=abort -C strip=symbols -O ribbon.rs -o RibbonDrift.wasm
