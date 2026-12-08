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

gensis/
├── core/
│   ├── agent/
│   ├── schema/
│   ├── registry/
│   ├── validation/
│   └── permissions/
│
├── runtime/
│   ├── declarative/
│   ├── javascript/
│   ├── lua/
│   └── wasm/
│
├── inference/
│   ├── api/
│   ├── ollama/
│   └── llamacpp/
│
├── platforms/
│   ├── neoforge-1.21.1/
│   ├── forge-1.20.1/
│   └── fabric/
│
├── integrations/
│   ├── kubejs/
│   ├── jei/
│   ├── create/
│   └── ftb-quests/
│
├── knowledge/
│   ├── api/
│   ├── examples/
│   └── mod-docs/
│
├── training/
│   ├── datasets/
│   ├── evaluation/
│   └── finetune/

vscode里发消息：curl http://127.0.0.1:11434/api/chat \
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
Ollama 支持通过 Modelfile 为已有模型建立自定义配置（给模型设置专属的系统提示词和运行参数
只要 Ollama 服务已经启动，项目通过 HTTP 请求指定模型，Ollama 就会自动加载该模型
启动后台服务	brew services start ollama
停止后台服务	brew services stop ollama
启动模型聊天	ollama run 模型名
退出聊天    /bye

run/ 就相当于一个独立的 Minecraft 游戏目录————我在里面放了三个mod（以.jar的形式）
你的开发世界、游戏设置和测试用 Mod 都可以放在这里，不会直接修改你原来的 Minecraft
./gradlew runClient 运行

主要流程：在对话框里输入自然语言，之后会自动调用本地ai生成中间代码，（项目用http/json与Ollama Server127.0.0.1:11434通信，然后调用qwen。读取message.content就能获得ai写的代码
中间代码通过规则变成最终的kubejs代码或者数据包，接着进行静态检查和debug，最后热加载这些代码进入游戏
下载jdk21， 引用了1.21.1NeoForge原版mc，kubeJS等,本地模型用Qwen3.5 4B

游戏里/reload	重载服务端脚本及数据包等
/kubejs reload server-scripts	服务端脚本局部重载
/kubejs reload client-scripts	客户端脚本
/kubejs reload startup-scripts	重新执行部分启动脚本
/kubejs reload textures	贴图
/kubejs reload lang	语言文件
F3 + T	客户端资源包重载

1级热加载	手动输入 /reload
2级热加载	KubeJS 自动监听文件变化	
3级热加载	项目通过 Java 主动触发 KubeJS 重载	
4级热加载	项目自有脚本运行时，局部替换单个函数	

v0.0: geneis——test.js测试kubejs的热加载
