use std::path::{Path, PathBuf};

const HEADER_NAME: &str = "cyt_tool_compressor.h";
const WRITE_HEADER_ENV: &str = "CYT_TC_WRITE_HEADER";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=Cargo.toml");
    if std::env::var("CARGO_FEATURE_NODE").is_ok() {
        napi_build::setup();
    }
    if std::env::var("CARGO_FEATURE_FFI").is_ok() {
        let crate_dir = std::env::var("CARGO_MANIFEST_DIR")?;
        let generated = PathBuf::from(std::env::var("OUT_DIR")?).join(HEADER_NAME);
        let config = cbindgen::Config::from_file("cbindgen.toml")?;
        cbindgen::Builder::new()
            .with_crate(&crate_dir)
            .with_src("src/bindings/cbindgen_stubs.rs")
            .with_config(config)
            .generate()?
            .write_to_file(&generated);
        sync_tracked_header(&generated, &PathBuf::from(&crate_dir).join(HEADER_NAME))?;
        println!("cargo:rerun-if-changed=src/ffi/");
        println!("cargo:rerun-if-changed=cbindgen.toml");
    }
    Ok(())
}

fn sync_tracked_header(generated: &Path, tracked: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mode = std::env::var(WRITE_HEADER_ENV).unwrap_or_default();
    if mode == "0" {
        return Ok(());
    }
    let fresh = std::fs::read(generated)?;
    if std::fs::read(tracked).is_ok_and(|current| current == fresh) {
        return Ok(());
    }
    if std::fs::write(tracked, &fresh).is_err() && mode == "1" {
        return Err(format!("cannot update {}", tracked.display()).into());
    }
    Ok(())
}
