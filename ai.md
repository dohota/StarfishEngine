有ui的正式游戏引擎分支：
v0.x： 先学习一下ide的构成，借鉴vscode
v1.x： 将之前写的 文本编辑器+构建工具+版本控制系统+ai助手（或者外接ai）一起编译，同时也需要删改/增加代码 只保留ide和核心/必要功能就行
v2.x： 最后变成了一个轻量性能好，专门适应此项目的ide（类似gearry，codelite，textadept，luanti的chunk系统） 并且像clion一样自动保存，自动编译文件，点击运行按钮就可以运行项目 注：底层渲染是文本文件的渲染，不知道要不要和游戏引擎的渲染共用同一个。还是只将其嵌入游戏引擎
最终可以制作/修改mc（内置mcIDE，并且有类似mcborn的可视化编辑）；导出mc（跨平台，支持交叉编译，像zig，go那样）； 运行mc（内置mc启动器，像curseforge那样读取存档）

TextEditor分支：
这是一个文本文件编辑器，也是mc引擎（mce，mcengine）的一部分
0.x： 详细了解一下，实验一下文本编辑器的架构和主要功能
1.x： 抄scintilla的源码，基本不要变，因为它本身性能就很好了
2.x： 在scintilla至少封装一层ui（最好用imgui，为之后游戏引擎做铺垫）
3.x： 完整实现文本文件编辑器的功能：编辑，保存，管理多个文件，多文件夹 注：底层渲染管线我不知道怎么办，可能之后要用游戏引擎的渲染管线吧

Rust 自带 Debug 编译模式，但真正的断点调试仍然需要 LLDB、GDB 等调试器。
对于你现在正在开发的模块化游戏引擎，Cargo Workspace 尤其有用。你可以在同一个项目中管理几十个独立模块，并统一处理它们的依赖、测试和编译。

Rust 的开发工具链主要由以下几个部分组成：
rustc	Rust 编译器
cargo	项目管理、构建、测试、依赖管理
rustup	安装和管理 Rust 工具链
rustfmt	自动格式化代码
clippy	静态代码检查与优化建议
rustdoc	生成 API 文档
rust-analyzer	IDE 代码补全、跳转、类型分析
rust-lldb	Rust 适配的 LLDB 调试器入口
rust-gdb	Rust 适配的 GDB 调试器入口