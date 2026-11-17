#!/bin/sh
# Isolated user-space setup; never edits system repositories or disables verification.
set -eu
export CARGO_HOME=/workspace/toolchains/cargo
export RUSTUP_HOME=/workspace/toolchains/rustup
export PATH="$CARGO_HOME/bin:$PATH"
mkdir -p /workspace/toolchains
if ! command -v rustup >/dev/null 2>&1; then
    curl --fail --proto '=https' --tlsv1.2 https://sh.rustup.rs -o /workspace/toolchains/rustup-init.sh
    sh /workspace/toolchains/rustup-init.sh -y --no-modify-path --profile minimal --default-toolchain 1.91.1
fi
rustup toolchain install 1.91.1 --profile minimal --component rustfmt --component clippy
rustup target add --toolchain 1.91.1 x86_64-pc-windows-gnu
if [ ! -x /workspace/toolchains/mingw/usr/bin/x86_64-w64-mingw32-gcc-posix ] || [ ! -x /workspace/toolchains/mingw/usr/bin/makensis ]; then
    mkdir -p /workspace/toolchains/apt/lists/partial /workspace/toolchains/apt/cache/archives/partial /workspace/toolchains/mingw
    printf '%s\n' 'deb https://deb.debian.org/debian trixie main' > /workspace/toolchains/apt/sources.list
    apt-get -o Dir::Etc::sourcelist=/workspace/toolchains/apt/sources.list -o Dir::Etc::sourceparts=- -o Dir::State::lists=/workspace/toolchains/apt/lists -o Dir::Cache=/workspace/toolchains/apt/cache update
    apt-get -o Dir::Etc::sourcelist=/workspace/toolchains/apt/sources.list -o Dir::Etc::sourceparts=- -o Dir::State::lists=/workspace/toolchains/apt/lists -o Dir::Cache=/workspace/toolchains/apt/cache -o Debug::NoLocking=1 --download-only -y install gcc-mingw-w64-x86-64-posix nsis xvfb xdotool
    for package in /workspace/toolchains/apt/cache/archives/*.deb; do
        dpkg-deb -x "$package" /workspace/toolchains/mingw
    done
fi
