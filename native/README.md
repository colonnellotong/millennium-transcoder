# Rust 转码核心

`src/codec.rs` 实现桌面版转码，和独立网页版保持同样规则：UTF-8 字节按 Python GBK 解码，完整乱码严格反解；丢失字节显示 `［缺字］`，只有当前会话已知且无冲突的原文才能补全。会话记录最多 256 条，不写入磁盘。

## GBK 数据来源与校验

`src/gbk-table.bin` 来自 `web/转码器.html` 的 `gbkCharacters` 映射，已逐项对照 Python 标准库 `gbk` 编解码器。不是浏览器 `TextDecoder("gbk")` 的扩展映射。

按首字节 `0x81…0xFE`、尾字节 `0x40…0xFE`（跳过 `0x7F`）排列，共 23,940 个 UTF-16LE 数值、47,880 字节。其中 21,791 个有效字符，零值代表无效字节对。解码遇到无效字节时每次仅消耗一个字节，保留原版的替换行为。

在项目根目录重新生成并校验：

```sh
python3 native/tests/generate-gbk-table.py
```

## 与网页版对照

黄金用例直接执行现有网页版算法生成，涵盖视频输入、部分还原、混合标签、时间头、Unicode 空白、随机字符、会话碰撞和淘汰顺序。更新算法时重新生成后运行 Rust 测试：

```sh
node native/tests/generate-codec-fixtures.cjs
cargo test --manifest-path native/Cargo.toml
```

`tests/` 仅用于开发校验，不打包进应用。GBK 反查表和时间正则通过 `OnceLock` 初始化一次；每次输入复用它们。
