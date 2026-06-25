#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

# 1. Build the host cdylib so uniffi-bindgen can read the metadata.
cargo build -p transfer-ffi

DYLIB="target/debug/libtransfer_ffi.dylib"

# 2. Generate Swift bindings (transfer_ffi.swift, transfer_ffiFFI.h, modulemap).
# NOTE: UniFFI 0.28 CLI: --library is a boolean flag; the dylib path is positional.
mkdir -p bindings/swift
cargo run -p transfer-ffi --bin uniffi-bindgen -- \
  generate --library --language swift --out-dir bindings/swift "$DYLIB"

# 3. Build the host static lib for linking the smoke binary.
#    (Already built in step 1 since transfer-ffi has crate-type = ["lib", "staticlib", "cdylib"])
LIB="target/debug/libtransfer_ffi.a"

# 4. Compile the Swift smoke binary against the generated module + static lib.
#    Extra macOS linker flags are required because the staticlib pulls in
#    mysql_async/russh → TLS, networking, ring/openssl, etc.
swiftc \
  -I bindings/swift \
  -Xcc -fmodule-map-file=bindings/swift/transfer_ffiFFI.modulemap \
  bindings/swift/transfer_ffi.swift smoke/main.swift \
  -L target/debug -ltransfer_ffi \
  -lc++ -liconv \
  -framework Security \
  -framework CoreFoundation \
  -framework SystemConfiguration \
  -framework CoreServices \
  -o target/smoke_test

# 5. Run it.
./target/smoke_test
