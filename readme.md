References:
- <https://blog.pnkfx.org/blog/2022/05/12/linking-rust-crates/>

Expected result:

```
lucas@zgw:~/poc/poc-rust-shared$ objdump -x /home/lucas/poc/poc-rust-shared/target/debug/app2 | grep NEEDED
  NEEDED               libcore.so
  NEEDED               libstd-099ea48a26be4ce8.so
  NEEDED               libgcc_s.so.1
  NEEDED               libc.so.6
```

```
lucas@zgw:~/poc/poc-rust-shared$ cat /proc/47578/maps 
561c63a23000-561c63a24000 r--p 00000000 103:02 34084927                  /home/lucas/poc/poc-rust-shared/target/debug/app1
561c63a24000-561c63a25000 r-xp 00001000 103:02 34084927                  /home/lucas/poc/poc-rust-shared/target/debug/app1
561c63a25000-561c63a26000 r--p 00002000 103:02 34084927                  /home/lucas/poc/poc-rust-shared/target/debug/app1
561c63a26000-561c63a27000 r--p 00002000 103:02 34084927                  /home/lucas/poc/poc-rust-shared/target/debug/app1
561c63a27000-561c63a28000 rw-p 00003000 103:02 34084927                  /home/lucas/poc/poc-rust-shared/target/debug/app1
561ca2f7b000-561ca2f9c000 rw-p 00000000 00:00 0                          [heap]
7f4c7e4eb000-7f4c7e511000 r--p 00000000 103:02 20779100                  /usr/lib/x86_64-linux-gnu/libc.so.6
7f4c7e511000-7f4c7e667000 r-xp 00026000 103:02 20779100                  /usr/lib/x86_64-linux-gnu/libc.so.6
7f4c7e667000-7f4c7e6ba000 r--p 0017c000 103:02 20779100                  /usr/lib/x86_64-linux-gnu/libc.so.6
7f4c7e6ba000-7f4c7e6be000 r--p 001cf000 103:02 20779100                  /usr/lib/x86_64-linux-gnu/libc.so.6
7f4c7e6be000-7f4c7e6c0000 rw-p 001d3000 103:02 20779100                  /usr/lib/x86_64-linux-gnu/libc.so.6
7f4c7e6c0000-7f4c7e6cd000 rw-p 00000000 00:00 0 
7f4c7e6cd000-7f4c7e74f000 r--p 00000000 103:02 28180549                  /home/lucas/.rustup/toolchains/1.89-x86_64-unknown-linux-gnu/lib/rustlib/x86_64-unknown-linux-gnu/lib/libstd-099ea48a26be4ce8.so
7f4c7e74f000-7f4c7e7f5000 r-xp 00081000 103:02 28180549                  /home/lucas/.rustup/toolchains/1.89-x86_64-unknown-linux-gnu/lib/rustlib/x86_64-unknown-linux-gnu/lib/libstd-099ea48a26be4ce8.so
7f4c7e7f5000-7f4c7e7ff000 r--p 00126000 103:02 28180549                  /home/lucas/.rustup/toolchains/1.89-x86_64-unknown-linux-gnu/lib/rustlib/x86_64-unknown-linux-gnu/lib/libstd-099ea48a26be4ce8.so
7f4c7e7ff000-7f4c7e800000 rw-p 0012f000 103:02 28180549                  /home/lucas/.rustup/toolchains/1.89-x86_64-unknown-linux-gnu/lib/rustlib/x86_64-unknown-linux-gnu/lib/libstd-099ea48a26be4ce8.so
7f4c7e800000-7f4c7e81e000 r--p 00000000 103:02 34084933                  /home/lucas/poc/poc-rust-shared/target/debug/deps/libcore.so
7f4c7e81e000-7f4c81839000 r-xp 0001e000 103:02 34084933                  /home/lucas/poc/poc-rust-shared/target/debug/deps/libcore.so
7f4c81839000-7f4c82b98000 r--p 03039000 103:02 34084933                  /home/lucas/poc/poc-rust-shared/target/debug/deps/libcore.so
7f4c82b98000-7f4c82bac000 r--p 04398000 103:02 34084933                  /home/lucas/poc/poc-rust-shared/target/debug/deps/libcore.so
7f4c82bac000-7f4c82bad000 rw-p 043ac000 103:02 34084933                  /home/lucas/poc/poc-rust-shared/target/debug/deps/libcore.so
7f4c82c31000-7f4c82c33000 rw-p 00000000 00:00 0 
7f4c82c33000-7f4c82c34000 r--p 00000000 103:02 20779102                  /usr/lib/x86_64-linux-gnu/libdl.so.2
7f4c82c34000-7f4c82c35000 r-xp 00001000 103:02 20779102                  /usr/lib/x86_64-linux-gnu/libdl.so.2
7f4c82c35000-7f4c82c36000 r--p 00002000 103:02 20779102                  /usr/lib/x86_64-linux-gnu/libdl.so.2
7f4c82c36000-7f4c82c37000 r--p 00002000 103:02 20779102                  /usr/lib/x86_64-linux-gnu/libdl.so.2
7f4c82c37000-7f4c82c38000 rw-p 00003000 103:02 20779102                  /usr/lib/x86_64-linux-gnu/libdl.so.2
7f4c82c38000-7f4c82c39000 r--p 00000000 103:02 20779112                  /usr/lib/x86_64-linux-gnu/libpthread.so.0
7f4c82c39000-7f4c82c3a000 r-xp 00001000 103:02 20779112                  /usr/lib/x86_64-linux-gnu/libpthread.so.0
7f4c82c3a000-7f4c82c3b000 r--p 00002000 103:02 20779112                  /usr/lib/x86_64-linux-gnu/libpthread.so.0
7f4c82c3b000-7f4c82c3c000 r--p 00002000 103:02 20779112                  /usr/lib/x86_64-linux-gnu/libpthread.so.0
7f4c82c3c000-7f4c82c3d000 rw-p 00003000 103:02 20779112                  /usr/lib/x86_64-linux-gnu/libpthread.so.0
7f4c82c3d000-7f4c82c3e000 r--p 00000000 103:02 20779114                  /usr/lib/x86_64-linux-gnu/librt.so.1
7f4c82c3e000-7f4c82c3f000 r-xp 00001000 103:02 20779114                  /usr/lib/x86_64-linux-gnu/librt.so.1
7f4c82c3f000-7f4c82c40000 r--p 00002000 103:02 20779114                  /usr/lib/x86_64-linux-gnu/librt.so.1
7f4c82c40000-7f4c82c41000 r--p 00002000 103:02 20779114                  /usr/lib/x86_64-linux-gnu/librt.so.1
7f4c82c41000-7f4c82c42000 rw-p 00003000 103:02 20779114                  /usr/lib/x86_64-linux-gnu/librt.so.1
7f4c82c42000-7f4c82c44000 rw-p 00000000 00:00 0 
7f4c82c44000-7f4c82c47000 r--p 00000000 103:02 20713233                  /usr/lib/x86_64-linux-gnu/libgcc_s.so.1
7f4c82c47000-7f4c82c5e000 r-xp 00003000 103:02 20713233                  /usr/lib/x86_64-linux-gnu/libgcc_s.so.1
7f4c82c5e000-7f4c82c62000 r--p 0001a000 103:02 20713233                  /usr/lib/x86_64-linux-gnu/libgcc_s.so.1
7f4c82c62000-7f4c82c63000 r--p 0001d000 103:02 20713233                  /usr/lib/x86_64-linux-gnu/libgcc_s.so.1
7f4c82c63000-7f4c82c64000 rw-p 0001e000 103:02 20713233                  /usr/lib/x86_64-linux-gnu/libgcc_s.so.1
7f4c82c7f000-7f4c82c80000 ---p 00000000 00:00 0 
7f4c82c80000-7f4c82c84000 rw-p 00000000 00:00 0 
7f4c82c84000-7f4c82c85000 r--p 00000000 103:02 20779097                  /usr/lib/x86_64-linux-gnu/ld-linux-x86-64.so.2
7f4c82c85000-7f4c82cab000 r-xp 00001000 103:02 20779097                  /usr/lib/x86_64-linux-gnu/ld-linux-x86-64.so.2
7f4c82cab000-7f4c82cb5000 r--p 00027000 103:02 20779097                  /usr/lib/x86_64-linux-gnu/ld-linux-x86-64.so.2
7f4c82cb5000-7f4c82cb7000 r--p 00031000 103:02 20779097                  /usr/lib/x86_64-linux-gnu/ld-linux-x86-64.so.2
7f4c82cb7000-7f4c82cb9000 rw-p 00033000 103:02 20779097                  /usr/lib/x86_64-linux-gnu/ld-linux-x86-64.so.2
7ffd61d3b000-7ffd61d5d000 rw-p 00000000 00:00 0                          [stack]
7ffd61da1000-7ffd61da5000 r--p 00000000 00:00 0                          [vvar]
7ffd61da5000-7ffd61da7000 r-xp 00000000 00:00 0                          [vdso]
```
