use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=res/notchneik.rc");
    println!("cargo:rerun-if-changed=res/notchneik.manifest");
    println!("cargo:rerun-if-changed=res/namibar.ico");
    // Chỉ các bản build cho Windows mới có biểu tượng, manifest (DPI Per-Monitor V2) và phiên bản.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Tự động lấy phiên bản từ Cargo.toml để không phải sửa thủ công notchneik.rc.
        let ver = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".into());
        let maj = std::env::var("CARGO_PKG_VERSION_MAJOR").unwrap_or_else(|_| "0".into());
        let min = std::env::var("CARGO_PKG_VERSION_MINOR").unwrap_or_else(|_| "0".into());
        let pat = std::env::var("CARGO_PKG_VERSION_PATCH").unwrap_or_else(|_| "0".into());
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
        let manifest_dir = manifest_dir.replace('\\', "/");
        let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR");
        let manifest = std::fs::read_to_string("res/notchneik.manifest")
            .expect("read Windows manifest")
            .replace("@VER_DOTTED@", &format!("{maj}.{min}.{pat}.0"));
        let out_manifest = Path::new(&out_dir).join("notchneik.manifest");
        std::fs::write(&out_manifest, manifest).expect("write versioned Windows manifest");
        let out_manifest = out_manifest.to_string_lossy().replace('\\', "/");
        let rc = std::fs::read_to_string("res/notchneik.rc").expect("read res/notchneik.rc");
        let rc = rc
            .replace("@VER_NUM@", &format!("{maj},{min},{pat},0"))
            .replace("@VER_STR@", &ver)
            .replace("\"namibar.ico\"", &format!("\"{manifest_dir}/res/namibar.ico\""))
            .replace("\"notchneik.manifest\"", &format!("\"{out_manifest}\""));
        let out_rc = Path::new(&out_dir).join("notchneik.rc");
        std::fs::write(&out_rc, rc).expect("write generated notchneik.rc");
        // Chỉ nhúng resource/manifest vào binary chính, không nhúng vào các binary test.
        embed_resource::compile_for(&out_rc, ["namibar"], embed_resource::NONE);
        // MSVC: chỉ phân giải các DLL import không phải KnownDLLs (d2d1, dwrite,
        // dwmapi, winmm) từ System32, không bao giờ từ thư mục của exe.
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
            println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
        }
    }
}
