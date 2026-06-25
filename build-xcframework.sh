#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

OUT="bindings/swift"
XCF="$OUT/MySQLTransfer.xcframework"
mkdir -p "$OUT"

rustup target add aarch64-apple-darwin x86_64-apple-darwin

# 1. Release static libs for both arches.
cargo build -p transfer-ffi --release --target aarch64-apple-darwin
cargo build -p transfer-ffi --release --target x86_64-apple-darwin

# 2. Universal static lib via lipo.
mkdir -p target/universal-macos/release
rm -f target/universal-macos/release/libtransfer_ffi.a
lipo -create \
  target/aarch64-apple-darwin/release/libtransfer_ffi.a \
  target/x86_64-apple-darwin/release/libtransfer_ffi.a \
  -output target/universal-macos/release/libtransfer_ffi.a

# 3. Generate Swift bindings + headers from a release dylib.
cargo build -p transfer-ffi --release
cargo run -p transfer-ffi --bin uniffi-bindgen -- \
  generate --library target/release/libtransfer_ffi.dylib \
  --language swift --out-dir "$OUT"

# 4. Assemble a headers dir (header + modulemap) for the xcframework.
HEADERS="$OUT/headers"
rm -rf "$HEADERS"; mkdir -p "$HEADERS"
cp "$OUT/transfer_ffiFFI.h" "$HEADERS/"
# UniFFI emits a modulemap named transfer_ffiFFI.modulemap; xcframework expects module.modulemap
cp "$OUT/transfer_ffiFFI.modulemap" "$HEADERS/module.modulemap"

# 5. Build the xcframework.
rm -rf "$XCF"
xcodebuild -create-xcframework \
  -library target/universal-macos/release/libtransfer_ffi.a \
  -headers "$HEADERS" \
  -output "$XCF"

echo "Built $XCF"
echo "Swift bindings: $OUT/transfer_ffi.swift"
