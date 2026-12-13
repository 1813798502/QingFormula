# 轻公式 · QingFormula

在 Windows 上用模板或 LaTeX 输入公式，直接插入 Word 和 WPS 文字。文档里的公式使用原生数学格式（OMML），可以继续编辑。

## 下载 3.0 Rust 版

| Windows 10 / 11 x64 | 适用场景 |
| --- | --- |
| [轻量版 · 2.13 MiB](https://github.com/1813798502/QingFormula/releases/download/v3.0.0/QingFormula-3.0.0-Windows-x64-Lite.zip) | 电脑已有 Microsoft Edge WebView2 运行时，建议先选这个版本 |
| [完整离线版 · 424 MiB](https://github.com/1813798502/QingFormula/releases/download/v3.0.0/QingFormula-3.0.0-Windows-x64-Offline.zip) | 内置固定版 WebView2，适合离线电脑，建议预留 1.5 GB 空间 |

两个版本的公式功能相同，无需安装 Rust、.NET 或 LaTeX。下载后请完整解压到本地硬盘，双击 **轻公式.exe**。保留同目录中的 DLL 和文件夹。GitHub 自动提供的 Source code 压缩包用于开发。

## 第一次插入公式

1. 用桌面版 Word 或 WPS 文字打开可编辑的 DOCX，单击正文中的插入位置。
2. 切回轻公式，点击“求根公式”试用，也可以点选模板，按 Tab 跳到下一个空格。
3. 核对下方的文档名。Word 和 WPS 同时打开时，在左下角选择目标软件。
4. 单击“插入公式”或按 **Ctrl + Enter**。返回文档，单击插入的公式即可编辑。

试试将下面这行粘贴到 LaTeX 输入框。

```tex
x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}
```

## 常见问题

- **程序打不开**　请先确认压缩包已完整解压。若轻量版找不到 WebView2，请使用完整离线版。
- **连接不到文档**　关闭文档弹窗，单击正文再返回编辑器。也可导出 DOCX 后复制公式。直接插入需要办公软件支持 Windows 自动化接口。
- **在 PPT 或表格中使用**　点击“复制高清图片”，或导出透明 PNG。图片需回到编辑器重新生成。
- **截图识别**　3.0 只接受公式输入和 LaTeX，暂不支持图片识别、旧版 MathType OLE 对象和任意自定义宏。
- **记录存储位置**　草稿与最近 30 条使用记录保存在本机 `%LOCALAPPDATA%\QingFormulaRust`，与 2.0 分开存储。

## 开发

3.0 使用 Rust 实现窗口、Word/WPS 自动化、MathML 转 OMML、DOCX 生成、图片和剪贴板处理。保留 MathLive、MathJax 和本地网页编辑界面。

[构建与测试](BUILD.md) · [第三方许可](licenses) · [2.0 历史版本](https://github.com/1813798502/QingFormula/releases/tag/v2.0.0)

