# 千禧转码器

根据《千禧网络怪谈》第 13 期的截图制作，提供 XP 风格 Windows 桌面版和单文件离线网页版。

## 下载与运行

在 [Releases](https://github.com/colonnellotong/millennium-transcoder/releases/latest) 下载所需文件。

| 文件 | 用途 |
| --- | --- |
| MillenniumTranscoder-版本-x64-portable.exe | 双击运行的便携版 |
| MillenniumTranscoder-版本-x64-nsis.exe | 安装版，可创建桌面快捷方式 |
| 转码器.html | 浏览器离线版 |

桌面版支持 Windows 10 / 11 64 位。外观采用 XP 风格，运行环境要求为现代 Windows。发行程序尚未签名，Windows 可能提示未知发布者。

## 使用

在「打字」框输入，上下文本框每 300 毫秒内更新一次。每行首字出现在反向码表时解码，否则编码。以时分秒结尾的行原样保留，码表中缺失的字符替换为 □。行为依据截图里的 Python 程序实现。

点击底部「码表」栏导入常用字.txt 和 a.txt。每个文件用空格或换行分隔单字，两张字表按位置配对，字数必须一致，各自不能有重复字符。支持 GBK 与 UTF-8，导入的码表在本次运行中有效。

内置 3755 字演示码表，采用 GB2312 一级汉字和 GBK 扩展字符生成。剧中原码表尚未取得，演示结果与剧中密文的对应关系无法保证。界面按截图重绘，实际字体与像素效果取决于系统和显示缩放。

## 本地开发

需要 Node.js 24 或更高版本。

```sh
npm ci
npm start
npm test
```

在 Windows 上构建便携版和安装版。

```sh
npm run build:win
```

产物位于 dist。GitHub Actions 会在 main 更新时构建和验证 Windows 版，推送 v 开头的标签后发布 Release。web/转码器.html 同时作为桌面界面和独立网页版使用。

## 图标来源

红色 Tk 图标来自 Tcl/Tk 官方历史版本 core-8-4-16 的 [win/rc/tk.ico](https://github.com/tcltk/tk/blob/core-8-4-16/win/rc/tk.ico)，Tk 8.5.0 中也包含相同资源。[tk_base.rc](https://github.com/tcltk/tk/blob/core-8-4-16/win/rc/tk_base.rc) 将它注册为默认窗口图标。

标题栏和网页标签使用原始红色 16×16 帧，Windows 程序图标按该帧生成多个尺寸。原文件和许可保存在 assets 目录，许可同时内嵌于离线 HTML。
