fn main() {
    // tauri-build 自己只声明 tauri.conf.json 和 capabilities 两个 rerun-if-changed，
    // 图标与前端资源都不在其中。于是改了 icons/icon.ico 或 src/ 之后 cargo 认为一切都没变，
    // build.rs 不重跑、resource.lib 不重生成，exe 会一直链着上一次的图标，
    // 而 generate_context! 也不会重新内嵌前端资源。这里显式补上。
    println!("cargo:rerun-if-changed=icons/icon.ico");
    println!("cargo:rerun-if-changed=icons/icon.png");
    println!("cargo:rerun-if-changed=../src");

    tauri_build::build()
}
