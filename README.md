Installation information
=======

This template repository can be directly cloned to get you started with a new
mod. Simply create a new repository cloned from this one, by following the
instructions provided by [GitHub](https://docs.github.com/en/repositories/creating-and-managing-repositories/creating-a-repository-from-a-template).

Once you have your clone, simply open the repository in the IDE of your choice. The usual recommendation for an IDE is either IntelliJ IDEA or Eclipse.

If at any point you are missing libraries in your IDE, or you've run into problems you can
run `gradlew --refresh-dependencies` to refresh the local cache. `gradlew clean` to reset everything 
{this does not affect your code} and then start the process again.

Mapping Names:
============
By default, the MDK is configured to use the official mapping names from Mojang for methods and fields 
in the Minecraft codebase. These names are covered by a specific license. All modders should be aware of this
license. For the latest license text, refer to the mapping file itself, or the reference copy here:
https://github.com/NeoForged/NeoForm/blob/main/Mojang.md

Additional Resources: 
==========
Community Documentation: https://docs.neoforged.net/  
NeoForged Discord: https://discord.neoforged.net/
## 理想架构：在游戏对话框里输入自然语言，自动调用ai生成代码，然后热加载这些代码形成新的游戏功能
各模块应该尽量独立，减少耦合。实现跨平台
主要适用各版本的mc，兼容各种mod。尽量用本地ai，也支持连接外部ai
ai生产的是中间代码，一般为js；中间代码通过严格的规则变成正式的KubeJS代码或者数据包；最后进行静态检查和debug

├── core/   不依赖 Minecraft
agent/
schema/
validation/
permissions/

├── inference/  AI 推理适配层
ollama/
llamacpp/

├── runtime/    脚本执行环境
javascript/
lua/
wasm/

├── platforms/  mc不同版本适配
neoforge-1.21.1/
forge-1.20.1/
fabric/

├── integrations/
kubejs/
jei/
ftb-quests/

├── models/
Modelfile

├── docs/
├── tests/
README.md
LICENSE     许可证
TEMPLATE_LICENSE.txt

## 环境搭建
下载openjdk21， 引用了1.21.1NeoForge原版mc，kubeJS等,本地模型用ollama的Qwen3.5 4B
一般用http/json与Ollama Server127.0.0.1:11434通信，然后调用qwen。读取message.content就能获得ai写的代码
./gradlew runClient 运行程序

只要 Ollama 服务已经启动，项目通过 HTTP 请求指定模型，Ollama 就会自动加载该模型
启动后台服务	brew services start ollama
停止后台服务	brew services stop ollama
启动模型聊天	ollama run 模型名
退出聊天    /bye
#### vscode终端：
curl http://127.0.0.1:11434/api/chat \
-H "Content-Type: application/json" \
-d '{
    "model": "qwen2.5-coder:3b",
    "stream": false,
    "messages": [
        {
            "role": "system",
            "content": "You are a JavaScript code generator. Output only valid ES5 JavaScript code."
        },
        {
            "role": "user",
            "content": "Write a function that calculates sword damage based on player level."
        }
    ],
    "options": {
        "temperature": 0.1,
        "num_ctx": 4096,
        "num_predict": 512
    },
    "keep_alive": "5m"
}'
#### 热加载
手动输入 /reload；KubeJS 自动监听文件变化；项目通过 Java 主动触发 KubeJS 重载；项目自有脚本运行时，局部替换单个函数。
游戏里/reload	重载服务端脚本及数据包等
/kubejs reload server-scripts	服务端脚本局部重载
/kubejs reload client-scripts	客户端脚本
/kubejs reload startup-scripts	重新执行部分启动脚本
/kubejs reload textures	贴图
/kubejs reload lang	语言文件
F3 + T	客户端资源包重载

## 技术架构
.gradle/    gradle项目缓存
.vscode/    vscode配置
build/      编译输出
gradle/     Gradle 构建工具（一般不看这个文件）
#### Ollama 模型配置
models/ Modelfile       Ollama 支持通过 Modelfile 为已有模型建立自定义配置（给模型设置专属的系统提示词和运行参数
.gitignore  不能提交聊天记录或者ai热加载的代码
#### run/ 
相当于独立的mc游戏目录，不会修改原来的mc
    mods/   用于保存开发环境中额外安装的 Mod JAR（目前删掉了，因为不再需要）
#### run/kubejs/
     未来项目最重要的运行时目录。KubeJS 实际加载和执行的 JavaScript 脚本
     Rhino是Java实现的Js引擎，ProbeJS会根据当前安装的 Minecraft，KubeJS和其他 Mod 生成类型信息
        startup_scripts/    用于游戏启动阶段的内容注册，例如新物品和方块。部分修改需要重新启动游戏才能完整生效
        server_scripts/ 服务端脚本，例如配方、游戏事件和部分行为逻辑。项目早期动态内容生成最适合从这里开始
        client_scripts/ 客户端脚本，例如部分提示信息、显示逻辑及客户端事件
        assets/     为KubeJS提供游戏资源
        data/   为KubeJS提供数据包
    config/     保存 NeoForge、Minecraft Mod 等组件的**运行**配置
    saves/  保存开发用的 Minecraft 世界
    logs/   对Debug非常重要。macOS 终端可以实时查看日志：tail -f run/logs/latest.log。只查询项目相关信息：grep -i genesis run/logs/latest.log

#### src/     
项目源代码.java和资源
OllamaClient.java   负责 Java 程序与 Ollama Server 之间的通信 （未来不应该硬编码，而是由配置文件决定）
ChatService.java    AI 对话管理层（实现了默认模型，最大历史记录，不同玩家分别保存记录，同时处理1个请求）并且保存了项目的系统提示词
GenesisCommands.java    利用 Minecraft 的 Brigadier 指令系统，让玩家在游戏内通过指令操作项目。进行了异步处理，目前要求 Minecraft 权限等级至少为2
ExampleModClient.java   仅在 Minecraft 客户端加载的初始化类，主要负责客户端配置界面和客户端初始化事件
Config.java     NeoForge 的配置系统示例
resources/assets/   主要用于客户端资源
            data/   标准 Minecraft 服务端数据目录
templates/META-INF/neoforge.mods.toml    Mod 的元数据模板
gradle.properties（定义 mod_id、mod_name、mod_version）-》neoforge.mods.toml 模板（使用变量占位符）-〉generateModMetadata（Gradle 自动生成最终元数据）-》Mod JAR（neoforge.mods.toml）

## 各版本功能
v0.0: geneis——test.js测试kubejs的热加载
v0.1: 增加了一些java文件
v0.2: 修复了一些bug

【未来】mod改名字，提交到modrinth上，尽量宣传该mod使更多人注意；借鉴mineclawd，somnium的注解
第一阶段	AI 动态生成配方
第二阶段	AI 动态生成服务端事件逻辑
第三阶段	AI 动态修改贴图、模型和客户端表现
第四阶段	AI 动态修改预先注册的物品行为
第五阶段	实现虚拟物品注册系统
第六阶段	实现虚拟方块和实体系统
第七阶段	AI 动态生成复杂游戏机制
第八阶段	AI 自主推动游戏世界的演化