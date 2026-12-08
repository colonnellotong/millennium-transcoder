## 按平台下载

| 平台 | 下载 | 运行方式 |
| --- | --- | --- |
| Windows 10 / 11（64 位） | [安装版 EXE（3.0 MB）](https://github.com/colonnellotong/millennium-transcoder/releases/download/v1.1.0/MillenniumTranscoder-1.1.0-x64-setup.exe) · [便携版 EXE（11.1 MB）](https://github.com/colonnellotong/millennium-transcoder/releases/download/v1.1.0/MillenniumTranscoder-1.1.0-x64-portable.exe) | 安装版可创建快捷方式，便携版双击即用 |
| macOS 13+（Apple Silicon 与 Intel 通用） | [安装镜像 DMG（9.3 MB）](https://github.com/colonnellotong/millennium-transcoder/releases/download/v1.1.0/MillenniumTranscoder-1.1.0-mac-universal.dmg) · [应用 ZIP（8.0 MB）](https://github.com/colonnellotong/millennium-transcoder/releases/download/v1.1.0/MillenniumTranscoder-1.1.0-mac-universal.zip) | 打开 DMG 后将应用拖入「应用程序」，或解压 ZIP 后打开应用 |
| 离线网页版 | [单文件 HTML（102 KB）](https://github.com/colonnellotong/millennium-transcoder/releases/download/v1.1.0/transcoder.html) | 下载后用浏览器打开，无需安装，可离线使用 |

[Windows 合集 ZIP](https://github.com/colonnellotong/millennium-transcoder/releases/download/v1.1.0/MillenniumTranscoder-1.1.0-windows-x64.zip)（含安装版、便携版、离线网页和许可文件） · [SHA-256 校验文件](https://github.com/colonnellotong/millennium-transcoder/releases/download/v1.1.0/SHA256SUMS.txt)

源码可在发布页底部下载 Source code ZIP 或 tar.gz。

## 更新内容

1.1.0 将 Windows 和 Mac 桌面版重写为 Rust + egui 原生程序。界面和转码均在本地运行，不再依赖 Electron、HTML、浏览器或 WebView2；独立离线网页版继续提供。

- 轻量化：Windows 安装包约 3.0 MB、便携程序约 11.1 MB；Mac 通用 DMG 约 9.3 MB，应用约 21.6 MB，较上一版约 505 MB 的 Electron 应用缩小约 96%。
- XP 界面：保留红色 Tk 图标、上下输入框和码表栏，修复标题栏按钮的多重白边。最小化、最大化／还原、关闭控制真实系统窗口，悬停和按下时加深。
- 内嵌字体：统一采用 GNU Unifont 18.0.02 的 16px 开源点阵字体，覆盖 GBK 的全部 21,791 个字符映射。它是接近截图的替代字体，并非已确认的视频原字库；版权与 OFL 许可随包提供。
- 自动双向转换：在上框输入正常文字或粘贴乱码即可自动转换，保留混合标签、常见标点、表情分段和 Windows 换行下的聊天时间戳。
- 残缺反解：尽量还原仍能确定的文字，丢失部分标为［缺字］。本次运行记住最多 256 条有损转换，已知且无冲突的原文可完整还原；退出后清空，不写入磁盘。
- 原生码表导入：点击底栏，选择常用字.txt 和 a.txt；支持 GBK、UTF-8 和 UTF-8 BOM。失败导入不会替换当前码表。

运行要求：Windows 10 / 11 x64，需要可用的 OpenGL 显卡驱动；macOS 13+，Mac 通用包包含 Apple Silicon 和 Intel 两种架构。Windows 程序未进行代码签名；Mac 使用 ad-hoc 签名，未经过 Apple 公证。

验证：Rust 核心通过 6,137 个输入及 475 步会话差分用例，独立网页版通过 5,000 次回环检查。Mac 已检查正反向转码、复制、系统文件选择、GBK / UTF-8 BOM 码表导入、最大化／还原、长文本和内嵌字体。Windows 包已交叉构建并检查 PE 格式、架构和系统库依赖，尚未进行 Windows 实机 GUI 测试。

还原范围：已核对第 13 期多组视频示例，包括「我这里搞定了」↔「鎴戣繖閲屾悶瀹氫簡」。完整原码表尚未取得，底栏默认「3755 字」用于还原界面；导入码表后显示实际条目数。外部乱码中的 � 已丢失字节，无法保证补全，本程序不猜词。系统显示缩放仍会影响最终像素效果。
