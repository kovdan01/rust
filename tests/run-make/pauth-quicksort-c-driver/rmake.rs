// Test compilation flow using custom pauth-enabled toolchain and signing extern "C" function
// pointers used from within rust. Note that in order for the test to work the location of the
// toolchain's sysroot has to be provided via env variable (`PAUTHTEST_SYSROOT`). The test assumes
// that pauthtest-enabled `clang` is available on the path.
// In this test rust is the driver - providing the data and the comparison function; while c -
// provides the implementation of quicksort algorithm and is the user of  the data and comparator.

//@ only-aarch64-unknown-linux-pauthtest

use run_make_support::{cc, env_var, rfs, run, run_fail, rustc};

fn main() {
    // TODO: do we need to somehow set values for "-Wl,--dynamic-linker" and "-Wl,--rpath"?
    // When executing under qemu-aarch64, just setting QEMU_LD_PREFIX env variable is enough.
    // What would happen when executing natively on, say, aarch64-unknown-linux-gnu host?

    // Use CC and CC_DEFAULT_FLAGS env variables to set up linker for rustc. This results in the same command as cc().
    // See Cc::new() in src/tools/run-make-support/src/external_deps/c_cxx_compiler/cc.rs
    // The CC env variable corresponds to cc field in the config - see run_rmake_test in src/tools/compiletest/src/runtest/run_make.rs.
    // This field is required to point to a clang family compiler on aarch64-unknown-linux-pauthtest target.
    let rust_lib_name = "rust_quicksort";
    rustc()
        .target("aarch64-unknown-linux-pauthtest")
        .crate_type("cdylib")
        .input("quicksort.rs")
        .linker(&env_var("CC"))
        .link_args(&env_var("CC_DEFAULT_FLAGS"))
        .crate_name(rust_lib_name)
        .run();

    let exe_name = "main";
    cc().out_exe(exe_name)
        .input("main.c")
        .args(&[
            "-march=armv8.3-a+pauth",
            "-target",
            "aarch64-unknown-linux-pauthtest",
            &format!("-l{}", rust_lib_name),
        ])
        .library_search_path(".")
        .run();

    run(exe_name);

    rfs::remove_file(format!("{}{rust_lib_name}.{}", "lib", "so"));
    run_fail(exe_name);
}
