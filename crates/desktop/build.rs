fn main() {
    println!("cargo:rerun-if-changed=../../assets/icons/icon.ico");
    println!("cargo:rerun-if-changed=../../packaging/windows/app.manifest");
    println!("cargo:rerun-if-env-changed=UUEYEOMEGA_SKIP_WINDOWS_RESOURCES");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    if std::env::var_os("UUEYEOMEGA_SKIP_WINDOWS_RESOURCES").is_some() {
        assert_ne!(
            std::env::var("PROFILE").as_deref(),
            Ok("release"),
            "Windows release builds must embed resources"
        );
        println!("cargo:warning=Windows resources explicitly skipped for a compile-only check");
        return;
    }
    winresource::WindowsResource::new().set_icon("../../assets/icons/icon.ico")
 .set("ProductName","UuEyeOmega").set("FileDescription","UuEyeOmega local WiZ light controller")
 .set("OriginalFilename","UuEyeOmega.exe").set_manifest_file("../../packaging/windows/app.manifest")
 .compile().expect("Windows resource compiler required: use an MSVC developer environment with Windows SDK");
}
