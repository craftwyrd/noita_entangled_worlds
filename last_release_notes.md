## Noita Entangled Worlds v2.1.1（craftwyrd 版）

基于官方 [v1.6.8](https://github.com/IntQuant/noita_entangled_worlds/releases/tag/v1.6.8) 的独立版本。

本次更新主要修复官方仓库中长期未解决的问题。括号内是官方仓库的 issue 编号。

## 更新内容

复活与玩家状态：

- 修复雕像复活模式下，拿着雕像的玩家死亡、变形或掉线后，雕像消失、死者无法再复活的问题。现在雕像会掉在原地，可以重新捡起（[#522](https://github.com/IntQuant/noita_entangled_worlds/issues/522)，可能也与 [#415](https://github.com/IntQuant/noita_entangled_worlds/issues/415) 有关）
- 带有"死里逃生"（Saving Grace）天赋的玩家死亡后，替身不再继承该天赋，避免卡在 1 点生命、无法被击杀复活（[#381](https://github.com/IntQuant/noita_entangled_worlds/issues/381)）

世界与物品：

- 修复宝珠数量可能不同步的问题：同步用的宝珠如果没捡到就消失，现在会重新补发，不用重启游戏；同时修复首次拾取这种宝珠时的脚本错误（[#533](https://github.com/IntQuant/noita_entangled_worlds/issues/533)，参考了官方 PR [#534](https://github.com/IntQuant/noita_entangled_worlds/pull/534)）
- 修复圣山商店中托住第二排法术的砖块缺失、法术掉落堆叠的问题（[#495](https://github.com/IntQuant/noita_entangled_worlds/issues/495)）
- 修复"只复制物品"选项开启时，祭坛法杖、宝珠和圣山商店物品等没有为其他玩家生成的问题

稳定性：

- 实体的物理体失效时，不再反复报错 `couldn't find body with id: 2147483647`，该实体也不再因此停止同步。该报错常出现在崩溃之前，但尚不确定能否消除相关崩溃（[#427](https://github.com/IntQuant/noita_entangled_worlds/issues/427)、[#387](https://github.com/IntQuant/noita_entangled_worlds/issues/387)）
- 改进人造人（Homunculus）天赋的同步（[#447](https://github.com/IntQuant/noita_entangled_worlds/issues/447)）：
  - 其他玩家看到的人造人，攻击类型和外观与主人一致，不再各自随机
  - 其他玩家的人造人不再传送到自己身边，也不会因离镜头太远或受伤而被移除后反复重新生成
  - 位置消息的发送频率减半，并改为不重传，减少网络拥堵

区块地图与性能（[#475](https://github.com/IntQuant/noita_entangled_worlds/issues/475)）：

- 关闭区块地图时（默认），不再在后台复制区块数据和生成图片，降低 CPU 和内存占用，读档时也不再处理全部区块
- 开启后只绘制窗口内可见的区块，缩小时使用低分辨率图片，移出窗口的图片会释放，显存占用不再随探索范围持续增长
- 对局中途开启时，会显示已保存的区块，而不只是之后更新的部分；关闭时会释放占用的内存

IP 联机：

- 主界面可以修改 IP 开房使用的端口，默认仍为 5123（[#453](https://github.com/IntQuant/noita_entangled_worlds/issues/453)）

## 安装

仅提供 Windows 版。下载并解压 `noita_proxy-win.zip`，然后运行 `noita_proxy.exe`。mod 会自动下载安装，无需手动下载 `quant.ew.zip`。

首次运行时需要选择 `noita.exe` 的路径。如果使用 Steam 版游戏且 Steam 正在运行，程序会自动找到它。

## 更新

已安装旧版的用户可以点击主界面左下角的更新按钮，自动更新到本版本。

## 注意

所有玩家的版本必须一致，请一起更新到 v2.1.1。本版本不能与官方版本一起联机。
