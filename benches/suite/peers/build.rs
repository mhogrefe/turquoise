// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

fn main() {
    // The system's MPFR and GMP, called as black boxes through their documented functions.
    println!("cargo:rustc-link-arg=/usr/lib/x86_64-linux-gnu/libmpfr.so.6");
    println!("cargo:rustc-link-arg=/usr/lib/x86_64-linux-gnu/libgmp.so.10");
}
