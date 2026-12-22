## About

OpenSMTPd filter which rejects eMails sent via BCC (mostly spam).

## Build

Compile like any other Rust program: `cargo build -r`

Find the resulting binary directly under `target/release/`.

On Nix, build the package defined in `package.nix` instead: `nix-build -E 'with import <nixpkgs> { }; callPackage ./package.nix { }'`

## Usage

Integrate this filter into smtpd.conf(5).
