# Zee quickstart (English)

Zee is a programming language whose source code reads as Turkish sentences.
The language, its diagnostics, and its main documentation are in Turkish.
This page is a short English entry point; the Turkish guide
([baslangic.md](baslangic.md)) is the complete and authoritative one.

## Try it without installing

Open the playground at <https://zeedili.com/playground/>. The compiler runs
in the browser as WebAssembly.

## Install a signed release

Download the package for your platform from the
[releases page](https://github.com/merbay-erp/zee/releases), extract it, and
from a checkout of this repository run:

```bash
bash scripts/imza-dogrula.sh ~/Downloads/zee-release   # verify the signature (OpenSSL 3+)
bash scripts/kur.sh --artefakt ~/Downloads/zee-release  # install to ~/.local/bin
dil sürüm
```

On Windows use `powershell -File scripts/kur.ps1 -Artefakt <folder>`.
The installer only installs binaries whose SHA-256 matches `SHA256SUMS`, never
overwrites an existing file, and `scripts/kaldir.sh` removes only what it
installed. System requirements are listed in the
[release runbook](surum-runbook.md#sistem-gereksinimleri).

## Build from source

You need Git, rustup, and your platform's C toolchain. The Rust version is
pinned in `compiler/rust-toolchain.toml`.

```bash
git clone https://github.com/merbay-erp/zee.git
cd zee/compiler
cargo build --locked --release --bin dil --bin dillsp
```

## A first program

Commands are Turkish words. `yeni` creates a project, `çalıştır` runs it,
`dene` runs its tests, and `denetle` checks it without running.

```bash
dil yeni ilk-projem
dil çalıştır ilk-projem
dil dene ilk-projem
```

A small program:

```text
isim "Zeynep" olsun
"Merhaba " ile isim yaz

toplam 3 ile 7 nin toplamı olsun
toplam yaz
```

`olsun` binds a name, `yaz` prints, and `ile` joins values. Diagnostics carry
a code such as `A001`; `dil hata A001` explains it.

## Where to go next

- [Language tour](dil-turu.md) (Turkish, example driven)
- [Specification](../spec/README.md) (Turkish, normative)
- [Release notes](surumler.md)
- [Editor setup](../editors/README.md)
- [Citing Zee](../CITATION.cff)
