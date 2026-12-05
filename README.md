Entity： 只是 ID （entity不用嵌套，而是把另一个entity的component移到父entity上
Component： 只有数据，没有逻辑————纯结构体，一个结构体一般就1，2个变量，0个变量也可以（表示临时事件或用于做状态机：增加/删除组件（一般为空结构体），来达到状态的变化） 
System： 要尽可能小一点，职责要单一 。system间通过数据流协作，而不是互相调用 （System 按“阶段”而不是“对象”组织，数据流是单向的）
有个别特别复杂耦合单一的系统，复杂UI+事件驱动，配置系统（热更新），编辑器工具，复杂剧情模式  可能不适合完全ecs化，可能需要回归传统的oop
一般流程： Game Loop ├─ Input Systems ├─ Gameplay Systems ├─ Physics Systems ├─ Animation Systems ├─ AI Systems ├─ Rendering Systems └─ Cleanup Systems

│ Presentation Layer │ ← 渲染 / 音效 ：输出层 【只读 ECS 数据】 ├─────────────────────────┤ │ Simulation Layer │ ← 规则 / 战斗 / AI 游戏核心！ ├─────────────────────────┤ │ Physics Layer │ ← 物理 / 碰撞 /空间划分 物理层 ├─────────────────────────┤ │ Core ECS Layer │ ← Entity / Component / System 引擎层（Entity 管理，Archetype / Chunk，查询系统（Query），生命周期管理） ├─────────────────────────┤ │ Platform Layer │ ← OS / Input / File 硬件层

mc类游戏：chunk固定网格（如1616256），chunk是调度单位，存储单位，网络单位 现代大地图：人工划分不同区域——————复杂的mc引擎也得学习其空间剪裁+巨型不规则地形+网络同步 unity dots：c#+ecs模式，适合做大型mc

component manager:负责组件的存储方式，生命周期，查询接口，内存布局，并发安全，读写访问声明，查询缓存 （存组件数据，entity-》index映射，提供查询接口） 参考hybrid：基础组件——soa storage，稳定组合——archetype，动态实体——sparse storage system manager:管理，调度多个system entity manager:不存组件数据（也不碰内存布局），分配entity id，管理generation world:只读，只负责调度；跨系统获取资源；网络同步与回放；维护时间系统 world manager （engine）：进行world的切换

https://github.com/GuYeying/starfish
该引擎目前依赖starfish，但将来也可以换一个更好的底层。基于该引擎可做cdda，矮人要塞，mc
rua脚本可以调用引擎的api，引擎又调用starfish，egui，骨骼动画，声音，rapier物理

engine	引擎统一入口
engine-app	生命周期、插件、游戏循环
engine-ecs	实体组件系统
engine-transform	空间变换与实体层级
engine-platform	Starfish 窗口、输入及平台适配
engine-render	Starfish GPU 渲染适配
bevy_time 和 starfish-time 可能有部分重复

v0.1.0:能写出sprites上下左右移动的example了，接下来深入挖掘voxel系统（借鉴Dust，Veloren，bevy-voxel-world
v0.2.0:借鉴Voxelize，希望基于此能凑出mc的完整骨架
v0.2.2:继续修复voxel（该版本为错误版本，让chatgpt修正）
v0.2.3: 修复了上个版本中meshing.rs 56行中的get_all_lights函数