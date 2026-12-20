#!/bin/bash
# Copyright 2026 Mikhail Hogrefe
# SPDX-License-Identifier: Apache-2.0

# Prepares a fresh x86-64 Debian or Ubuntu machine for Turquoise: installs what Rattle's bootstrap
# needs and clones Rattle at the pinned commit. It does not start the bootstrap, which takes four
# to six hours; it prints the command for that at the end. Safe to run again.

set -euo pipefail

RATTLE_COMMIT=3237c1496bb7566637d2bacf51c67d8c984d4e56
RATTLE_HOME=${RATTLE_HOME:-$HOME/rattle}

[ "$(uname -sm)" = "Linux x86_64" ] || { echo "Rattle needs x86-64 Linux; this is $(uname -sm)." >&2; exit 1; }
grep -qw avx2 /proc/cpuinfo || { echo "Rattle needs AVX2, which this processor lacks." >&2; exit 1; }

memory_gib=$(awk '/MemTotal/ { printf "%d", $2 / 1048576 }' /proc/meminfo)
[ "$memory_gib" -ge 30 ] || echo "Warning: ${memory_gib} GiB of memory; the bootstrap asks for 32." >&2

sudo apt-get update
sudo apt-get install -y build-essential git curl tmux ca-certificates

if ! command -v bazel > /dev/null; then
  sudo curl -fsSL -o /usr/local/bin/bazel \
    https://github.com/bazelbuild/bazelisk/releases/latest/download/bazelisk-linux-amd64
  sudo chmod +x /usr/local/bin/bazel
fi

if ! command -v rustup > /dev/null && [ ! -x "$HOME/.cargo/bin/rustup" ]; then
  curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs | sh -s -- -y --default-toolchain none
fi
source "$HOME/.cargo/env"

if [ ! -d "$RATTLE_HOME/.git" ]; then
  git clone https://github.com/anthropics/rattle.git "$RATTLE_HOME"
fi
git -C "$RATTLE_HOME" checkout --quiet "$RATTLE_COMMIT"

# The toolchain file in antt/ names the compiler, so this also installs it.
(cd "$RATTLE_HOME/antt" && rustup target add x86_64-unknown-linux-musl)

cat << END

Ready. To build the compiler (four to six hours, and it can be silent for an hour), run:

  tmux new -s bootstrap        # skip this if you are already inside tmux
  source ~/.cargo/env          # puts cargo on this shell's PATH
  cd $RATTLE_HOME/rattle && ./bootstrap.sh 2>&1 | tee ~/bootstrap.log

Detach with Ctrl-b d, and come back with: tmux attach
It has worked when the log ends with a sha256 of build/rattle.
END
