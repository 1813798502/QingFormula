# 轻公式 2.0 离线版

`release` 是可运行目录。分发包只放程序及运行文件，不包含个人资料和测试数据。`src` 保留项目源码和前端资源。

## 构建

使用 .NET 10 SDK 在本目录执行

```powershell
dotnet publish .\src\Qing.csproj -c Release -r win-x64 --self-contained true -o .\release
```

从 [微软官方页面](https://developer.microsoft.com/microsoft-edge/webview2/) 下载 Fixed Version x64 CAB。用 expand.exe 解包，将包含 msedgewebview2.exe 的完整目录放到 `release\WebView2`。发布包保留 ui、licenses、WebView2、轻公式.exe 和使用说明.txt。更换固定运行时时应同时更新使用说明中的版本号。参见 [WebView2 部署文档](https://learn.microsoft.com/microsoft-edge/webview2/concepts/distribution)。

## 验证

构建测试版时在 publish 命令中附加 `-p:RunChecks=true`，输出到独立目录，复制同版 WebView2 子目录。先在当前工作目录新建 build 文件夹。测试版使用独立的缓存，验证实际运行时路径，测试面板模板转换和 DOCX、PNG 输出。若设置环境变量 `CHECK_OFFICE=1`，还会创建临时 Word、WPS 文档进行插入测试，请在没有其他编辑任务的环境下执行。正式发布不带测试入口。

已在本机用自带 .NET 10.0.16 与 WebView2 159.0.4402.55 验证 192 项转换及五类公式读回。该机器同时装有 Word 和 WPS。原生公式转换由 src/NativeMath.cs 完成，不调用 Word 或外部 XSL。
