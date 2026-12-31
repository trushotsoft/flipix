//! 把暂存区里的文件送进 Windows 回收站。
//!
//! 用 `IFileOperation` 而不是老的 `SHFileOperationW`：前者支持长路径，
//! 也不会弹任何确认框（标志位已关）。误删后用户还能从回收站右键还原。

use std::path::PathBuf;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::{
    FileOpenDialog, FileOperation, IFileOpenDialog, IFileOperation, IShellItem,
    SHCreateItemFromParsingName, ShellExecuteW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI,
    FOF_SILENT, FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::Win32::Foundation::HWND;

/// RPC_E_CHANGED_MODE：此线程已按别的模型初始化过 COM，可继续用。
const RPC_E_CHANGED_MODE: i32 = -2147417850;

pub fn recycle(paths: &[PathBuf]) -> Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }
    unsafe {
        let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if hr.is_err() && hr.0 != RPC_E_CHANGED_MODE {
            return Err(format!("COM 初始化失败: {hr:?}"));
        }
        let r = inner(paths);
        let _ = CoUninitialize();
        r
    }
}

unsafe fn inner(paths: &[PathBuf]) -> Result<(), String> {
    let op: IFileOperation =
        CoCreateInstance(&FileOperation, None, CLSCTX_ALL).map_err(|e| format!("创建文件操作失败: {e}"))?;

    op.SetOperationFlags(FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT)
        .map_err(|e| format!("设置操作标志失败: {e}"))?;

    for p in paths {
        let wide = HSTRING::from(p.to_string_lossy().as_ref());
        let item: IShellItem = SHCreateItemFromParsingName(&wide, None)
            .map_err(|e| format!("无法定位 {}: {e}", p.display()))?;
        op.DeleteItem(&item, None)
            .map_err(|e| format!("加入删除队列失败 {}: {e}", p.display()))?;
    }

    op.PerformOperations()
        .map_err(|e| format!("送入回收站失败: {e}"))?;

    if op.GetAnyOperationsAborted().map(|b| b.as_bool()).unwrap_or(false) {
        return Err("回收站操作被系统中止".into());
    }
    Ok(())
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// 用系统默认关联程序打开文件。
pub fn shell_open(path: &str) -> Result<(), String> {
    let op = wide("open");
    let file = wide(path);
    unsafe {
        let r = ShellExecuteW(
            None,
            PCWSTR(op.as_ptr()),
            PCWSTR(file.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
        // ShellExecuteW 的返回值 > 32 才算成功（它是伪 HINSTANCE）
        if r.0 as isize <= 32 {
            return Err(format!("系统没能打开这个文件（错误码 {}）", r.0 as isize));
        }
    }
    Ok(())
}

/// 弹出系统「选择文件夹」对话框。返回 None 表示用户取消。
///
/// 必须在自己的 STA 线程里调用：命令处理线程可能已经按 MTA 初始化过 COM，
/// 同线程改模型会拿到 RPC_E_CHANGED_MODE，对话框随之不可用。
pub fn pick_folder(owner: Option<isize>) -> Result<Option<String>, String> {
    unsafe {
        let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if hr.is_err() && hr.0 != RPC_E_CHANGED_MODE {
            return Err(format!("COM 初始化失败: {hr:?}"));
        }
        let r = pick_folder_inner(owner);
        let _ = CoUninitialize();
        r
    }
}

unsafe fn pick_folder_inner(owner: Option<isize>) -> Result<Option<String>, String> {
    let dlg: IFileOpenDialog =
        CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL).map_err(|e| format!("创建选择框失败: {e}"))?;

    // 保留原有选项，叠加「只选文件夹 / 必须是真实路径 / 路径必须存在」
    let opts = dlg.GetOptions().map_err(|e| format!("读取对话框选项失败: {e}"))?;
    dlg.SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)
        .map_err(|e| format!("设置对话框选项失败: {e}"))?;

    let title = HSTRING::from("选择要整理的文件夹");
    let _ = dlg.SetTitle(PCWSTR(title.as_ptr()));
    let ok = HSTRING::from("整理这个文件夹");
    let _ = dlg.SetOkButtonLabel(PCWSTR(ok.as_ptr()));

    let hwnd = owner.map(|v| HWND(v as *mut core::ffi::c_void));
    match dlg.Show(hwnd) {
        Ok(()) => {}
        // 用户按取消：ERROR_CANCELLED = 0x800704C7
        Err(e) if e.code().0 == 0x8007_04C7u32 as i32 => return Ok(None),
        Err(e) => return Err(format!("选择框出错: {e}")),
    }

    let item = dlg.GetResult().map_err(|e| format!("取选择结果失败: {e}"))?;
    let name = item
        .GetDisplayName(SIGDN_FILESYSPATH)
        .map_err(|e| format!("取文件夹路径失败: {e}"))?;
    let s = name.to_string().map_err(|e| format!("路径解码失败: {e}"))?;
    Ok(Some(s))
}

/// 在资源管理器里选中该文件。
pub fn shell_reveal(path: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new("explorer.exe");
    cmd.raw_arg(format!("/select,\"{path}\""));
    cmd.creation_flags(0x0800_0000);
    cmd.spawn().map_err(|e| format!("无法打开资源管理器: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    /// 真实调用一次 IFileOperation。会在回收站里留下一个 3 字节的 to_bin.txt。
    #[test]
    fn recycle_goes_to_bin() {
        let d = std::env::temp_dir().join("flipix_recycle_test");
        let _ = std::fs::create_dir_all(&d);
        let f = d.join("to_bin.txt");
        std::fs::write(&f, b"bye").unwrap();
        assert!(f.is_file());

        super::recycle(&[f.clone()]).expect("送入回收站应成功");
        assert!(!f.exists(), "送入回收站后原位置不应再有该文件");
        let _ = std::fs::remove_dir_all(&d);
    }
}
