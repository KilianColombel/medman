#!/bin/sh

set -e # stops at the first error

if ! command -v cargo >/dev/null; then
    printf '%s\n' 'Rust et Cargo sont requis' >&2
    exit 1
fi

install_root=${CARGO_INSTALL_ROOT:-${CARGO_HOME:-"$HOME/.cargo"}}

cargo install \
        --git https://github.com/KilianColombel/medman.git  \
        --branch main                                       \
        --bin medman                                        \
        --root "$install_root"                              \
        --force

printf '\nMedman was successfully installed !\n'

mkdir -p "$HOME/.local/bin"
ln -sf "$install_root/bin/medman" "$HOME/.local/bin/medman"

printf '%s\n' 'Try medman --help'
