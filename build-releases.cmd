SET TARGET_CC=
SET TARGET_AR=
cargo build -r --target i686-pc-windows-msvc
cargo build -r --target x86_64-pc-windows-msvc

:: SET TARGET_CC=%BENCH_APPS%\bench\sysgcc32\bin\i686-w64-mingw32-gcc.exe
:: SET TARGET_AR=%BENCH_APPS%\bench\sysgcc32\bin\i686-w64-mingw32-gcc-ar.exe
:: cargo build -r --target i686-pc-windows-gnu

:: SET TARGET_CC=%BENCH_APPS%\bench\sysgcc64\bin\x86_64-w64-mingw32-gcc.exe
:: SET TARGET_AR=%BENCH_APPS%\bench\sysgcc64\bin\x86_64-w64-mingw32-gcc-ar.exe
:: cargo build -r --target x86_64-pc-windows-gnu

:: Not working
:: SET TARGET_CC=%BENCH_APPS%\bench\sysgcc_ubuntu\bin\x86_64-linux-gnu-gcc.exe
:: SET TARGET_AR=%BENCH_APPS%\bench\sysgcc_ubuntu\bin\x86_64-linux-gnu-gcc-ar.exe
:: cargo build -r --target x86_64-unknown-linux-gnu

SET TARGET_CC=%BENCH_APPS%\bench\sysgcc_rpi\bin\arm-linux-gnueabihf-gcc.exe
SET TARGET_AR=%BENCH_APPS%\bench\sysgcc_rpi\bin\arm-linux-gnueabihf-gcc-ar.exe
cargo build -r --target armv7-unknown-linux-gnueabihf
