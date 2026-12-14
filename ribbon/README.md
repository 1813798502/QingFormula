# 轻公式 3.2 的可选功能区原型

这份源码演示如何从功能区唤起桌面程序。它不接收文档内容，不创建后台服务，也不会自行加载。两个原型都需要在目标电脑上单独部署和联调。日常使用不依赖这些文件。

## Word 桌面版

Word 目录下的 QingFormula.bas 提供手动运行的 ShowQingFormula 宏。它通过窗口标题激活已运行的 3.2，程序未启动时仅提示。最小验证方法是在允许 VBA 的临时模板中导入模块，按 Word 的[自定义功能区说明](https://support.microsoft.com/zh-cn/word/customize-the-ribbon-in-word)将该宏加入自定义组。也可以由模板开发者在单独的签名模板内嵌入 customUI.xml 并绑定 ShowQingFormulaRibbon。卸载时移除该自定义组与临时模板。

[AppActivate 的窗口行为](https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/appactivate-statement)受原有窗口状态影响，测试时让窗口保持展开。若单位禁用宏，可评估[微软的 Word 加载项命令](https://learn.microsoft.com/en-us/samples/officedev/office-add-in-samples/word-add-in-commands/)，无需降低宏安全性。

## WPS 文字

WPS 目录是 JavaScript 加载项的最小源码。按[官方加载项结构](https://open.wps.cn/documents/app-integration-dev/wps365/client/wpsoffice/wps-integration-mode/wps-addin-development/wps-addin-development-instructions)在隔离开发环境中载入 ribbon.xml 与 main.js。在 main.js 的 qingPath 填写可信本地路径，例如 "D:\\Apps\\QingFormula\\轻公式.exe"。按钮仅在点击后调用 [OAAssist.ShellExecute](https://open.wps.cn/documents/app-integration-dev/wps365/client/wpsoffice/jsapi/addin-api/OAAssist/member/ShellExecute)，使用 --activate 请求复用已打开的窗口。未配置或不支持时不会启动进程。测试完从加载项管理中移除。

两个宿主应分别确认选区保留、窗口焦点、重复点击、无文档情况及移除后的界面。当前已静态检查 XML 和脚本回调，尚未实装到办公软件。
