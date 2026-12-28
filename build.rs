use std::{env, path::{Path, PathBuf}, process::Command};

fn find_vcvars64() -> Option<PathBuf> {
    let vswhere = Path::new(r"C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe");
    if !vswhere.exists() { return None; }
    let out = Command::new(vswhere).args([
        "-latest", "-products", "*", "-requires",
        "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
        "-property", "installationPath",
    ]).output().ok()?;
    if !out.status.success() { return None; }
    let root = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if root.is_empty() { return None; }
    let vcvars = PathBuf::from(root).join(r"VC\Auxiliary\Build\vcvars64.bat");
    vcvars.exists().then_some(vcvars)
}

fn main() {
    println!("cargo:rerun-if-changed=tap/glassify_tap.cpp");
    println!("cargo:rerun-if-changed=tap/glassify_tap.def");
    println!("cargo:rerun-if-changed=src/liquid.hlsl");
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let Some(vcvars) = find_vcvars64() else {
        panic!("Glassify requires the Visual Studio C++ x64 build tools and Windows SDK (vcvars64.bat, cl.exe and fxc.exe).");
    };
    let cpp = manifest.join("tap").join("glassify_tap.cpp");
    let def = manifest.join("tap").join("glassify_tap.def");
    let hlsl = manifest.join("src").join("liquid.hlsl");
    let dll = out.join("glassify_tap.dll");
    let obj = out.join("glassify_tap.obj");
    let vs = out.join("liquid_vs.cso");
    let blur = out.join("liquid_ps_blur.cso");
    let main = out.join("liquid_ps_main.cso");
    let opt = if env::var("PROFILE").as_deref() == Ok("release") { "/O2" } else { "/Od" };
    let bat = out.join("build_glassify_tap.bat");
    let script = format!(
        "@echo off\r\ncall \"{}\" >nul\r\nfxc.exe /nologo /O3 /T vs_4_0 /E vs_main /Fo \"{}\" \"{}\" || exit /b 1\r\nfxc.exe /nologo /O3 /T ps_4_0 /E ps_blur /Fo \"{}\" \"{}\" || exit /b 1\r\nfxc.exe /nologo /O3 /T ps_4_0 /E ps_main /Fo \"{}\" \"{}\" || exit /b 1\r\ncl.exe /nologo /std:c++20 /EHsc {} /MT /LD /DUNICODE /D_UNICODE \"{}\" /Fe:\"{}\" /Fo:\"{}\" /link /DEF:\"{}\" windowsapp.lib ole32.lib user32.lib gdi32.lib dxguid.lib dwmapi.lib\r\n",
        vcvars.display(), vs.display(), hlsl.display(), blur.display(), hlsl.display(),
        main.display(), hlsl.display(), opt, cpp.display(), dll.display(), obj.display(), def.display()
    );
    std::fs::write(&bat, script).expect("cannot write native tap build script");
    let status = Command::new("cmd.exe").arg("/C").arg(&bat).status().expect("cannot run cmd.exe");
    if !status.success() { panic!("Glassify native tap or shader compilation failed."); }
}
