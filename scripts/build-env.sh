# Sourced by the build scripts. MuPDF's bindings need libclang plus the MSVC headers. An
# LLVM-MinGW on PATH would supply its own headers instead and break the build, so it is hidden.
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
libclang="$root/.tools/libclang/clang/native"
if [[ "${OS:-}" == "Windows_NT" ]]; then
  if [[ ! -f "$libclang/libclang.dll" ]]; then
    python -m pip install --quiet --target "$root/.tools/libclang" libclang==18.1.1
  fi
  LIBCLANG_PATH="$(cygpath -w "$libclang")"
  export LIBCLANG_PATH
  export BINDGEN_EXTRA_CLANG_ARGS="-include \"$(cygpath -m "$root/scripts/msvc_max_align.h")\""
  # The exe links the C runtime statically so it runs on PCs without extra DLLs;
  # MuPDF defaults to the DLL runtime and must match.
  export _CL_="-MT -GL-"
  PATH="$(echo "$PATH" | tr ':' '\n' | grep -vi 'llvm-mingw' | paste -sd:)"
  export PATH
fi
