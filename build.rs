fn main() {
    // 仅在 Windows 平台生效
    if cfg!(target_os = "windows") {
        // 告诉链接器：将程序标记为“窗口应用”（而非控制台应用）
        println!("cargo:rustc-link-arg=/SUBSYSTEM:WINDOWS");
        // 指定程序入口点（避免链接器报错“无法找到 mainCRTStartup”）
        println!("cargo:rustc-link-arg=/ENTRY:mainCRTStartup");
    }
}