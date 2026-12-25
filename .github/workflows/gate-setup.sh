#!/usr/bin/env bash
# Provision CI prerequisites; the gate itself stays offline.
set -euo pipefail
cd "$(dirname "$0")/../.."
sudo apt-get update
sudo apt-get install -y build-essential gfortran fpm clang-tidy cppcheck gnucobol3 gcc-aarch64-linux-gnu libc6-dev-arm64-cross libffi-platypus-perl libperl-critic-perl libtest2-suite-perl cpanminus python3-dev qemu-user r-base r-cran-testthat
sudo cpanm --notest Perl::Tidy@20260826
rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown
sudo npm install --global typescript@5.9.3
npm install --prefix "${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}" --no-audit --no-fund \
  @types/node@22.20.7 eslint@9.39.5 prettier@3.10.1 typescript-eslint@8.74.0 typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 maturin==1.16.0 pytest==9.2.0
sudo apt-get install -y gnat gprbuild libaunit-dev
alr install gnatformat gnatprove gnatcheck
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
