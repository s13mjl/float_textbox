use embed_manifest::manifest::{DpiAwareness, MaxVersionTested, SupportedOS};
use embed_manifest::{embed_manifest, new_manifest};
use std::path::PathBuf;

// 定位 Windows SDK 中的 rc.exe 所在目录（...\bin\<版本>\x64）。
// winres 默认通过 `reg query` 查询注册表找 SDK；在某些受限环境（注册表查询被
// 禁用或 SDK 不在默认盘）会失败，导致图标/版本资源静默缺失。这里改为直接检查
// 环境变量和常见安装目录，不依赖注册表。
fn find_rc_dir() -> Option<PathBuf> {
    // 1. 环境变量直接指向 bin\<版本>\x64
    if let Ok(p) = std::env::var("WindowsSdkVerBinPath") {
        let dir = PathBuf::from(p);
        if dir.join("rc.exe").exists() {
            return Some(dir);
        }
    }
    // 2. WindowsSdkDir 指向 SDK 根（...\Windows Kits\10）
    let mut found: Vec<PathBuf> = Vec::new();
    if let Ok(p) = std::env::var("WindowsSdkDir") {
        let root = PathBuf::from(p);
        for dir in [root.join(r"bin\x64"), root.join(r"bin\x86")] {
            if dir.join("rc.exe").exists() {
                return Some(dir);
            }
        }
        if let Ok(entries) = root.join("bin").read_dir() {
            for e in entries.filter_map(|e| e.ok()) {
                let dir = e.path().join("x64");
                if dir.join("rc.exe").exists() {
                    found.push(dir);
                }
            }
        }
    }
    // 3. 扫描常见安装根目录：Program Files 下以及各盘符根目录
    let mut roots: Vec<PathBuf> = Vec::new();
    for key in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Ok(pf) = std::env::var(key) {
            roots.push(PathBuf::from(pf).join(r"Windows Kits\10\bin"));
        }
    }
    for drive in ["C", "D", "E", "F", "G"] {
        roots.push(PathBuf::from(format!(r"{drive}:\Windows Kits\10\bin")));
    }
    for root in roots {
        let direct = root.join("x64");
        if direct.join("rc.exe").exists() {
            found.push(direct);
        }
        if let Ok(entries) = root.read_dir() {
            for e in entries.filter_map(|e| e.ok()) {
                let dir = e.path().join("x64");
                if dir.join("rc.exe").exists() {
                    found.push(dir);
                }
            }
        }
    }
    // 多个版本并存时取目录名（版本号）最大的。
    found.sort();
    found.pop()
}

fn main() {
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        // 嵌入 Windows 清单。embed-manifest 1.5 的 new_manifest 默认依赖
        // Common Controls v6；DPI 显式写成 PerMonitorV2Only，避免依赖库的默认值。
        embed_manifest(
            new_manifest("FloatTextBox")
                .supported_os(SupportedOS::Windows10..=SupportedOS::Windows10)
                .dpi_awareness(DpiAwareness::PerMonitorV2Only)
                .max_version_tested(MaxVersionTested::Windows11Version22H2),
        )
        .expect("无法嵌入 Windows 清单文件");

        // 嵌入 exe 图标与版本资源
        let mut res = winres::WindowsResource::new();
        if let Some(rc_dir) = find_rc_dir() {
            let rc_dir = rc_dir.to_string_lossy().into_owned();
            res.set_toolkit_path(&rc_dir);
        }
        res.set_icon("assets/app.ico");
        res.set("FileDescription", "悬浮文本框");
        res.set("ProductName", "Float TextBox");
        res.set("LegalCopyright", "MIT License");
        if let Err(e) = res.compile() {
            eprintln!("cargo:warning=无法嵌入图标资源: {}", e);
        }
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/app.ico");
}
