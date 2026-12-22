use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=wrapper.h");

    let lib = pkg_config::Config::new()
        .probe("gmime-3.0")
        .expect("gmime-3.0 not found via pkg-config");

    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .clang_args(
            lib.include_paths
                .iter()
                .map(|path| format!("-I{}", path.display())),
        )
        .allowlist_function("g_mime_.*")
        .allowlist_function("internet_address_.*")
        .allowlist_function("g_object_unref")
        .allowlist_function("g_type_check_instance_is_a")
        .allowlist_type("GMime.*")
        .allowlist_type("InternetAddress.*")
        .allowlist_var("GMIME_.*")
        .rustified_enum("_?GMimeAddressType")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("failed to generate GMime bindings");

    bindings
        .write_to_file(PathBuf::from(env::var("OUT_DIR").unwrap()).join("bindings.rs"))
        .expect("failed to write GMime bindings");
}
