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
import base64,glob
w=open('target/wasm32-unknown-unknown/release/blind_wasm.wasm','rb').read()
b=base64.b64encode(w).decode(); print('wasm bytes',len(w))
# Every web/<name>.src.html becomes web/<name>.html (index.html is the game).
for src in sorted(glob.glob('web/*.src.html')):
    s=open(src).read().replace('@@WASM@@',b); out=src.replace('.src.html','.html')
    open(out,'w').write(s); print(out,'page bytes',len(s))
P
