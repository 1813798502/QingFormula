# 轻公式 · QingFormula

在 Windows 上用模板或 LaTeX 输入公式，直接插入 Word 和 WPS 文字。文档里的公式使用原生数学格式（OMML），可以继续编辑。

## 下载轻公式 3.3 · Windows 10 / 11 x64

| [3.3 发布页](https://github.com/1813798502/QingFormula/releases/tag/v3.3.0) | 如何选择 |
| --- | --- |
| [预装轻量模型版 · 35.0 MiB](https://github.com/1813798502/QingFormula/releases/download/v3.3.0/QingFormula-3.3.0-Windows-x64-WithLiteModel.zip) | 推荐。解压后即可离线识别公式 |
| [按需下载版 · 5.1 MiB](https://github.com/1813798502/QingFormula/releases/download/v3.3.0/QingFormula-3.3.0-Windows-x64-OnDemand.zip) | 不含 OCR 权重，可先使用公式编辑器，需要识别时再下载 |

完整解压到本地可写目录，保留同目录下的 DLL 和文件夹。双击 **轻公式.exe** 可独立使用。两个版本均使用系统的 Microsoft Edge WebView2 运行时，无需安装 Rust、Python 或 LaTeX。

## 新增 Word 和 WPS 文字功能区

两个压缩包都带有可选的 32 位和 64 位原生加载项。解压后不会自动安装。

1. 在固定目录双击 **功能区管理.exe**，选择“是”安装或修复。此工具使用系统的 .NET Framework 4.x，仅为当前用户注册。
2. 保存文档并重新启动 Word 或 WPS 文字。打开“轻公式”选项卡，即可编辑公式、读取原生公式、截图识别或开启迷你窗口。
3. “论文排版”组可设置公式编号、管理交叉引用、调整样式或批量统一正文公式格式。多个同类进程同时运行时，请在插入前核对编辑器底部的文档名。

移动目录后请在新位置重新安装。需要移除时，运行管理工具并选择“否”。详见[功能区说明](ribbon/README.md)。

## 截图识别和论文工具

按 Ctrl + Alt + S 框选并离线识别公式。可在“截图识别”顶部的模型菜单中按需下载、导入、切换、移除和重新安装权重。轻量模式使用 [Pix2Text-MFR INT8](https://huggingface.co/allahurodrigues/pix2text-mfr-int8-kv)，高精度模式使用 [Pix2Text-MFR FP32](https://huggingface.co/breezedeus/pix2text-mfr)。自定义来源需要提供完全一致的权重。两种模式共用词表，识别结果请校对。

在 Word 或 WPS 中选中一个原生公式，点击“读取公式”，修改后可替换原式。自动编号默认关闭，可选八种样式或自定义，开启后请在空白段落插入。详见[使用说明](使用说明.txt)。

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

- **程序打不开**　请先确认压缩包已完整解压，并检查系统是否安装了 Microsoft Edge WebView2 运行时。
- **连接不到文档**　关闭文档弹窗，单击正文再返回编辑器。也可导出 DOCX 后复制公式。直接插入需要办公软件支持 Windows 自动化接口。
- **在 PPT 或表格中使用**　点击“导出 → 复制高清图片”，或导出透明 PNG。图片需回到编辑器重新生成。
- **截图识别**　可直接粘贴图片，或者在“截图识别”中选择本机文件。一次框选一条印刷公式。旧版 MathType OLE 对象不支持直接回读。
- **编号**　插入或导出成功后序号递增。编号为普通文本，移动或删除公式后可在编号设置里调整下一序号。
- **记录存储位置**　草稿与最近 30 条使用记录保存在本机 `%LOCALAPPDATA%\QingFormulaRust`，与 2.0 分开存储。

## 开发

使用 Rust 实现窗口、Word/WPS 自动化、公式转换、DOCX 生成、截图和剪贴板处理。界面使用 MathLive、MathJax，识别使用本地 ONNX Runtime Web。

[构建与测试](BUILD.md) · [第三方许可](licenses) · [3.2 历史版本](https://github.com/1813798502/QingFormula/releases/tag/v3.2.0) · [3.1 历史版本](https://github.com/1813798502/QingFormula/releases/tag/v3.1.0) · [3.0 历史版本](https://github.com/1813798502/QingFormula/releases/tag/v3.0.0) · [2.0 历史版本](https://github.com/1813798502/QingFormula/releases/tag/v2.0.0)

