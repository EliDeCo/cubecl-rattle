#!/bin/sh
set -eu
out=$1
toolchain="$HOME/.maraca/toolchains/rattle-0.1.0-x86_64-linux"
cd "$(dirname "$0")/maraca_lib"
maraca shake >&2     # stops here if anything is unproved
objs="$toolchain/native-cache/library/*/*.rts target/maraca/deps/*/*.rts target/maraca/crate/maraca_lib.rts"
rattle="$toolchain/build/rattle"
"$rattle" imports --crate-name maraca_lib --output "$out/imports.o" $objs
cc -shared -Wl,-z,nodelete -o "$out/image.so" "$out/imports.o" -lpthread -lc
"$rattle" link --unproved --crate-name maraca_lib --image "$out/image.so" --output "$out/libmaraca_lib.so" $objs