# 构建轻公式 3.3

本项目在 Windows x64 使用 Rust GNU 工具链、MinGW-w64、PowerShell 7 构建。请将 x86_64-w64-mingw32-gcc 和 windres 加到 PATH。建议编译工具链和 CARGO_TARGET_DIR 使用纯英文路径，避免 GNU 链接器解析路径失败。

## 编译与运行

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu
rustup override set stable-x86_64-pc-windows-gnu
cargo test --locked --release
.\tools\build.ps1 -Output build\QingFormula-3.3
.\build\QingFormula-3.3\轻公式.exe
```

构建脚本会把 x64 WebView2Loader.dll、编辑器资源和第三方许可复制到输出目录。仅复制 cargo build 产生的可执行文件无法运行。

## 按需下载包与预装轻量包

默认构建仅提供运行所需的 ONNX Runtime Web、词表和模型管理界面。启动后可下载模型。若要同时生成预装轻量版，把已下载的三个轻量 ONNX 文件放到 build\QingFormula-3.3\ui\ocr\lite。运行 python tools/package33.py，脚本会校验权重并打包。Windows x64 需要 Microsoft Edge WebView2 运行时。原生按钮组件用 Zig 0.13.0 的 C++ 交叉编译器生成，需将 zig.exe 加入 PATH 或设置 ZIG_EXE 为它的完整路径。也可运行 python -m pip install --target build/toolchain33 ziglang==0.13.0。仅独立的功能区管理工具使用系统 .NET Framework 4.x csc.exe。执行 .\tools\build-ribbon.ps1 -Output build\ribbon-test -Checks 可独立检查 x86 和 x64 的 COM 生命周期、XML 和按钮映射。两个压缩包都带可选组件，解压不会注册。若当前目录中的 DLL 正被办公软件占用，请指定新输出目录。

## 3.0 历史完整离线包

从[微软官方下载页](https://developer.microsoft.com/microsoft-edge/webview2/)获取 Fixed Version x64 CAB，解包后定位到包含 msedgewebview2.exe 的目录。先完成上一节的轻量版构建，再将固定运行时的路径作为参数传给打包脚本。该脚本使用 Python 3 标准库，同时生成两种 ZIP 并逐个比对文件。

```powershell
python tools/package.py "D:\WebView2"
```

## 本地验证

可选模型测试需要在 build\checks\ui\ocr 下准备 lite 和 full 两套权重，并在构建前设置 $env:CHECK_MODELS='1'。执行 cargo test --locked --release -- --include-ignored 同时验证本地导入。桌面自检使用独立配置，截图窗口自动取消，裁剪测试使用合成位图。

```powershell
.\tools\build.ps1 -Checks
.\build\checks\轻公式.exe
```

测试版启用独立配置目录，加载测试脚本，逐项生成 192 个模板及符号的 OMML，并导出五个示例 DOCX 和一张 PNG。设置环境变量 `CHECK_OFFICE=1` 后再启动测试版，会在新建的 Word 和 WPS 文字临时文档中验证原生插入、段落数、前后正文和选区保护。建议在没有其他文档编辑任务时运行。发布版不带测试入口。

3.0.0 构建环境使用 Rust 1.100.1、MinGW-w64 GCC 15.2.0。完整包附带 WebView2 159.0.4402.55。更新依赖后请同步更新 licenses 中的声明并重新验证。

