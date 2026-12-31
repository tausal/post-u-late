#!/bin/sh
# Builds the simulation to WASM, embeds it in one HTML file, then builds the native workspace (the LAN server
# builds that page into itself).
# With rustup: `rustup target add wasm32-unknown-unknown`, then run this.
# Without that target, set BUILD_STD=1 (needs the Rust library source).
set -e
cd "$(dirname "$0")"
if [ -n "$BUILD_STD" ]; then export RUSTC_BOOTSTRAP=1; X="-Zbuild-std=core"; fi
cargo build --release -p blind-wasm --target wasm32-unknown-unknown $X
python3 - <<'P'
import base64,glob,hashlib
w=open('target/wasm32-unknown-unknown/release/blind_wasm.wasm','rb').read()
b=base64.b64encode(w).decode(); print('wasm bytes',len(w))
# A build stamp from the simulation and the page sources: the LAN server and every tab compare it, so a tab left
# open across an update is told to reload instead of playing by different rules.
h=hashlib.sha256(w)
for src in sorted(glob.glob('web/*.src.html')): h.update(open(src,'rb').read())
stamp=h.hexdigest()[:12]; print('build',stamp)
# Every web/<name>.src.html becomes web/<name>.html (index.html is the game).
for src in sorted(glob.glob('web/*.src.html')):
    s=open(src).read().replace('@@WASM@@',b).replace('@@BUILD@@',stamp); out=src.replace('.src.html','.html')
    open(out,'w').write(s); print(out,'page bytes',len(s))
P
# Native build of the whole workspace last: it also catches x86_64 breakage in any crate, and the LAN server
# builds in the page it serves (web/index.html), so it has to come after the page is written.
cargo build --release --workspace
