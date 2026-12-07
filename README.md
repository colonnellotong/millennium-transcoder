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

在「打字」框输入，结果在 300 毫秒内更新。默认把整行的 UTF-8 字节按 GBK 解读，能完整反解的行自动还原。以时分秒结尾的行原样保留。

已与用户提供的原视频截图逐字核对。

```text
我这里搞定了
鎴戣繖閲屾悶瀹氫簡
```

完整原码表尚未取得，默认规则由这一组样例推导。奇数字节或非法 GBK 字节使用 � 替代，包含该字符的结果可能无法反解，这部分行为尚未取得原视频样例确认。底栏的「3755 字」按参考界面保留，当前默认转换使用编码规则。

点击底部「码表」栏导入常用字.txt 和 a.txt。每个文件用空格或换行分隔单字，两张字表按位置配对，字数必须一致，各自不能有重复字符。支持 GBK 与 UTF-8，导入的码表在本次运行中有效。

导入后按截图中的字典规则逐字转换，每行首字出现在反向码表时解码，否则编码。缺失字符替换为 □。若正反表的字符集合重叠，方向判断可能有歧义。界面按截图重绘，实际字体与像素效果取决于系统和显示缩放。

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
