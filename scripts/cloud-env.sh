# Source this file from a POSIX shell in the managed Linux environment.
export CARGO_HOME=/workspace/toolchains/cargo
export RUSTUP_HOME=/workspace/toolchains/rustup
export PATH="/workspace/toolchains/cargo/bin:/workspace/toolchains/mingw/usr/bin:$PATH"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=/workspace/toolchains/mingw/usr/bin/x86_64-w64-mingw32-gcc-posix
export RC=/workspace/toolchains/mingw/usr/bin/x86_64-w64-mingw32-windres
export NSISDIR=/workspace/toolchains/mingw/usr/share/nsis
