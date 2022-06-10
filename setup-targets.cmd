:: install the following toolchains from https://gnutoolchains.com/download/ (or via Bench)
:: - mingw32/64 (usually unnecessary)
:: - ubuntu (currently not working for this project)
:: - raspberry

rustup target add i686-pc-windows-msvc
rustup target add x86_64-pc-windows-msvc
:: rustup target add i686-pc-windows-gnu
:: rustup target add x86_64-pc-windows-gnu
:: rustup target add x86_64-unknown-linux-gnu
rustup target add armv7-unknown-linux-gnueabihf
