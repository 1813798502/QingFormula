# 轻公式 3.3 功能区

在 Windows 桌面版 Word 或 WPS 文字中使用。在本地可写的固定目录解压完整包，双击“功能区管理.exe”点“是”。保存工作并重新打开办公软件。如果移动了目录，在新位置重新执行安装。点“否”移除功能区注册，点“取消”保持原状。编辑器、历史记录、模型和文档不受卸载影响。

| 分组 | 按钮 | 用法 |
| --- | --- | --- |
| 公式编辑 | 打开轻公式、迷你窗口 | 复用已开启的 3.3 窗口并切换显示模式 |
| 公式编辑 | 读取公式 | 将光标放在原生公式内，然后点击。覆盖不同草稿前会提示 |
| 公式编辑 | 截图识别 | 框选单条公式，按 Esc 取消 |
| 论文排版 | 公式编号、公式样式 | 选择编号规则或字体、字号和颜色 |
| 论文排版 | 交叉引用、批量统一 | 打开相应的论文工具。批量修改前再次确认 |

按钮根据发起进程选择 Word 或 WPS。多个同类进程同时运行时，宿主自动化接口可能指向另一窗口，请核对编辑器底部的文档名。若已有模态对话框或待替换的公式，请先完成当前操作。

## 部署和诊断

- 主程序为 Rust x64。Connect.cpp 实现原生 COM 功能区接口，内嵌 customUI.xml。32 位宿主加载 QingFormula.Office32.dll，64 位宿主加载 QingFormula.Office64.dll。安装工具独立运行，办公软件无需为了轻公式加载 .NET。仅在点击时启动同目录的轻公式.exe。命令行只传宿主标识和固定命令，文档名和正文不作为参数。
- 注册位置为当前用户 Software\Classes 下本组件的 ProgID 和 CLSID，以及 Software\Microsoft\Office\Word\Addins\QingFormula.Ribbon、Software\Kingsoft\Office\WPS\Addins\QingFormula.Ribbon。管理器同时支持 --install 和 --remove。安装不需要 VBA，不改信任策略或第三方加载项。
- 注册成功后，可在 [Word COMAddIns](https://learn.microsoft.com/en-us/office/vba/api/office.comaddins) 或 [WPS COMAddIns](https://open.wps.cn/documents/app-integration-dev/wps365/client/wpsoffice/jsapi/kso/COMAddIns/obj) 中检查 QingFormula.Ribbon 的 Connect 状态。注册与实际加载是两个步骤。如果未显示，请在文件管理器内从当前用户账户运行管理器，检查文件是否完整并核对宿主的加载项列表。若受版本或组织策略限制，请直接打开编辑器。
- Word 和 WPS 子目录是 3.2 的早期宏和 JavaScript 示例，不参与构建。无需导入宏或修改脚本。
