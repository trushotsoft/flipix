<div align="center">

# 翻翻相册 Flipix

用方向键逐张整理照片与视频，按下即定去留，支持自动查重与 HEIC、RAW 读取。

[下载最新版](https://github.com/trushotsoft/flipix/releases/latest) · [更新日志](./CHANGELOG.md) · [反馈问题](https://github.com/trushotsoft/flipix/issues) · [全部软件](https://www.qunxiang.com.cn/products/)

</div>

![翻翻相册 Flipix 主界面](./images/preview.png)

*翻翻相册 v1.0.0 · 未加载文件夹时的主界面*

## 快速开始

> 删除先移入被整理文件夹下的 `.flipix-trash` 暂存区，再由「汇总」统一处理；「彻底删除」会直接从磁盘移除文件，无法恢复。

1. 打开[最新版发布页](https://github.com/trushotsoft/flipix/releases/latest)，在 **Assets** 中下载 `Flipix-setup-1.0.0.exe`，双击运行并按向导完成安装。
2. 启动翻翻相册，点「选择文件夹」，也可将文件夹拖入窗口，或粘贴路径后回车。
3. 按方向键逐张处理：`↑` 保留，`↓` 删除（移入暂存区），`空格` 跳过，`←` 与 `→` 浏览上一张与下一张；`Ctrl+Z` 撤销上一步。
4. 整理结束后打开「汇总」，选择「送回收站」「全部还原」或「彻底删除」；跳过项可点「回看跳过项」复查。
5. 点左侧「重复文件」查看查重结果，确认每组保留项后点「清理选中」，误删时可点「撤销本次清理」。

## 功能

| 功能 | 说明 |
| --- | --- |
| **逐张整理** | 方向键保留、删除或跳过，可撤销上一步 |
| **暂存区** | 删除先移入暂存区，汇总时统一处理 |
| **撤销与还原** | `Ctrl+Z` 撤销上一步，暂存区可整批还原 |
| **导入查重** | 按字节与画面比对，每组默认保留一份，可改选 |
| **格式支持** | 读取常见图片、HEIC 与相机 RAW，部分视频需 ffmpeg |
| **缓存清理** | 查看预览与转码缓存占用并清理 |

## 使用边界

- 「送回收站」将暂存区文件移入系统回收站，可从回收站恢复；「彻底删除」直接从磁盘移除文件，无法从回收站恢复。
- 视频缩略图与部分格式的播放需本机安装 ffmpeg，可在「设置」的「视频解码」中填写 bin 目录；MP4、MOV 等格式可由系统直接解码，视频播放时左右方向键改为快退或快进 5 秒。
- HEIC/HEIF 照片需系统安装「HEIF 图像扩展」；部分相机 RAW 的预览依赖系统编解码器。
- 查重按字节与画面相似度分组，结果仅供参考；清理前请逐组确认保留项。
- 整理直接作用于所选文件夹中的文件，不生成副本；操作前请确认备份。

> 重要照片与视频请另行备份；因「彻底删除」或存储介质故障造成的数据丢失无法找回。

## 运行要求

| 项目 | 要求 |
| --- | --- |
| 系统 | Windows 10 及以上，64 位 |
| 内存 | 1 GB 及以上 |
| 磁盘 | 可用空间 500 MB 以上 |
| WebView2 | 需具备 WebView2 运行时，Windows 11 已自带，Windows 10 通常已随 Microsoft Edge 安装 |

## 从源码构建

1. 准备 Windows 10/11、Rust 稳定版工具链（MSVC）、Visual Studio 生成工具（勾选「使用 C++ 的桌面开发」与 Windows SDK）及 WebView2 运行时。
2. 在仓库根目录运行 `build.bat`，产物位于 `build\Flipix.exe`；也可在 `src-tauri` 目录执行 `cargo build --release`。
3. 需要视频功能时，将 `ffmpeg.exe` 与 `ffprobe.exe` 放入任意目录，在程序「设置」的「视频解码」中指定该目录即可，无需与程序同目录。

首次编译需下载并编译 Rust 依赖，耗时数分钟。`src-tauri/.cargo/config.toml` 已配置静态链接 MSVC 运行库，产物不依赖 `VCRUNTIME140.dll`。修改 `src/` 后须重新编译；新增界面汉字时需运行 `node tools/make-font-subset.mjs` 重新裁剪字体，否则新增字符将回退为系统字体。

## 反馈

请在 [Issues](https://github.com/trushotsoft/flipix/issues) 中注明软件版本、系统版本、操作步骤与报错原文。截图请遮盖照片中的人物与个人信息，勿上传原始文件。

## 许可

本项目采用 [MIT](./LICENSE) 许可。第三方组件声明见 [THIRD_PARTY_NOTICES.md](./THIRD_PARTY_NOTICES.md)，许可证全文见 [licenses/](./licenses/)。

---

群像设计工作室 · [hi@qunxiang.com.cn](mailto:hi@qunxiang.com.cn)
