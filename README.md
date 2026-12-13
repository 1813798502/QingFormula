# 轻公式 · QingFormula

轻公式是一款 Windows 桌面公式编辑器。可以点选模板，也可以粘贴 LaTeX，再把公式插入 Microsoft Word 或 WPS 文字。插入的公式使用 Office 原生数学格式（OMML），可在文档中继续编辑。

## 下载和运行

在本仓库的 **Releases → v2.0.0 → Assets** 中下载 `QingFormula-2.0.0-Windows-x64.zip`。GitHub 自动生成的 `Source code` 压缩包只包含源码。

1. 在 Windows 10 或 11 的 x64 电脑上预留约 1.5 GB 空间，将压缩包完整解压到本地硬盘。
2. 保留 `WebView2`、`ui` 和 `licenses` 文件夹，双击 `轻公式.exe`。
3. 打开 Word 或 WPS 文字文档，在要插入公式的位置单击。切回轻公式，核对下方的目标文档名。
4. 选一个模板，按 Tab 跳到下一个空格，或在 LaTeX 输入框粘贴公式。按 Ctrl + Enter 插入。

例如，粘贴以下内容可生成一元二次方程的求根公式。

```tex
x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}
```

## 功能与限制

- 192 个模板和符号按钮，支持可视化编辑、LaTeX 双向同步、最近使用记录和窗口置顶。
- 可导出含可编辑公式的 DOCX，或为演示文稿和表格生成透明 PNG。图片需回到编辑器修改并重新生成。
- 离线版自带 .NET 和 WebView2。直接插入需要支持自动化接口的桌面版 Word 或 WPS 文字。编辑、转换和导出不依赖 Word。
- 两款软件同时打开时，在左下角选择目标软件。无法连接时，可先导出 DOCX 再复制公式。
- 草稿与最近使用记录保存在本机。旧版 MathType OLE 对象、自定义宏和部分复杂的数学排版不在支持范围内。

## 构建和第三方组件

桌面端使用 C# 和 .NET 10，界面采用 MathLive 与 MathJax。参见[构建与验证说明](BUILD.md)和[第三方许可](src/licenses)。
