#!/usr/bin/env bash
# strip-bitcode.sh <in.a> <out.a>
#
# Rust staticlibs embed __LLVM,__bitcode/__LLVM,__asm sections (for
# linker-plugin LTO) which Go's cgo linker rejects ("disallowed LTO
# section"). This removes them from every object and re-archives.
# Uses the llvm tools shipped with the Rust toolchain when present.
set -euo pipefail

in=${1:?usage: strip-bitcode.sh <in.a> <out.a>}
out=${2:?usage: strip-bitcode.sh <in.a> <out.a>}
in=$(cd "$(dirname "$in")" && pwd)/$(basename "$in")
mkdir -p "$(dirname "$out")"
out=$(cd "$(dirname "$out")" && pwd)/$(basename "$out")

host_bin="$(dirname "$(rustc --print sysroot)")/lib/rustlib/$(rustc -vV | awk '/^host:/{print $2}')/bin"
[ -x "$host_bin/llvm-objcopy" ] && export PATH="$host_bin:$PATH"
[ -x "$host_bin/llvm-ar" ] && export PATH="$host_bin:$PATH"

command -v llvm-objcopy >/dev/null || {
  echo "strip-bitcode: llvm-objcopy not found (try: rustup component add llvm-tools)" >&2
  exit 1
}
AR=$(command -v llvm-ar || command -v ar)

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"

"$AR" x "$in"
shopt -s nullglob
for f in *.o; do
  llvm-objcopy --strip-debug \
    --remove-section=__LLVM,__bitcode \
    --remove-section=__LLVM,__asm \
    --remove-section=__LLVM,__cmdline \
    --remove-section=.llvmbc \
    --remove-section=.llvmcmdline \
    --remove-section=.llvm_addrsig \
    "$f"
done
"$AR" rcs "$out" ./*.o

echo "strip-bitcode: $in -> $out"
