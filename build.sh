#!/bin/sh
# Builds the simulation to WASM and embeds it in one HTML file.
# With rustup: `rustup target add wasm32-unknown-unknown`, then run this.
# Without that target, set BUILD_STD=1 (needs the Rust library source).
set -e
cd "$(dirname "$0")"
# Native build of the whole workspace first, so x86_64 breakage in any crate shows up here.
cargo build --release --workspace
if [ -n "$BUILD_STD" ]; then export RUSTC_BOOTSTRAP=1; X="-Zbuild-std=core"; fi
cargo build --release -p blind-wasm --target wasm32-unknown-unknown $X
python3 - <<'P'
import base64
w=open('target/wasm32-unknown-unknown/release/blind_wasm.wasm','rb').read()
s=open('web/index.src.html').read().replace('@@WASM@@',base64.b64encode(w).decode())
open('web/index.html','w').write(s); print('wasm bytes',len(w),'page bytes',len(s))
P
