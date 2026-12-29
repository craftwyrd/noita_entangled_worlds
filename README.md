# Noita Entangled Worlds（craftwyrd 版）

**简体中文** | [English](README.en.md)

Noita Entangled Worlds 是 Noita 的在线联机合作 mod，让你和朋友在同一个世界里一起冒险。

本仓库 fork 自 [IntQuant/noita_entangled_worlds](https://github.com/IntQuant/noita_entangled_worlds)，从官方 v1.6.8 开始独立维护和发布。

## 为什么有这个版本

官方版本更新较慢，一些已知问题长期没有解决，中文体验也不完善。这个版本借助 AI 辅助开发，持续做较大幅度的改进，主要方向是：

- 解决官方仓库中遗留的 issue
- 改进整体架构
- 优化中文界面和说明

### 目前与官方的区别

- 房主设置、语音设置和大厅选项支持中文，并重写了含义不清的中文说明
- 程序更新和 mod 下载都使用本仓库的 release

每个版本的具体改动见 [Releases](https://github.com/craftwyrd/noita_entangled_worlds/releases)。

> [!IMPORTANT]
> **本版本不能与官方版本一起联机。** 所有玩家都要使用本仓库的同一个版本。

## 同步内容

- 玩家的位置、生命值、天赋和物品栏
- 法杖和物品的使用
- 世界中的物品（一名玩家扔出的法杖、药水、法术或物品，其他玩家可以捡起）
- 敌人及其攻击
- 世界中的像素
- 真菌转化
- 变形

## 安装

1. 在 [Releases](https://github.com/craftwyrd/noita_entangled_worlds/releases) 下载适合你系统的压缩包：

   | 系统 | 文件 |
   | --- | --- |
   | Windows | `noita_proxy-win.zip` |
   | Linux | `noita_proxy-linux.zip` |
   | macOS（Apple 芯片） | `noita_proxy-macos-arm64.zip` |
   | macOS（Intel） | `noita_proxy-macos-intel.zip` |

2. 解压并运行 `noita_proxy`（下文称"代理"）。它会自动安装 mod，无需手动下载 `quant.ew.zip`。Windows 压缩包自带 mod，安装时不需要联网，请把压缩包里的文件解压到同一个文件夹；其他系统会自动下载。
3. 启动 Noita，在"Mods"菜单中先允许不安全的 mod，再启用"Quant's Entangled Worlds"。

![代理主界面](https://github.com/user-attachments/assets/817cd204-1815-4834-803b-58761b21dc51)

![在 Noita 中启用 mod](https://github.com/IntQuant/noita_entangled_worlds/assets/10220080/3a45f0ad-2ef1-4896-805c-1c1266e039c4)

<details>
<summary>从官方版本换过来</summary>

官方版本的自动更新只会更新到官方的新版本，所以第一次需要从本仓库手动下载代理。之后的更新会来自本仓库。

</details>

<details>
<summary>macOS 安装步骤（由 @Ownezx 和 @Roenalt 提供）</summary>

1. 使用 [Porting Kit](https://www.portingkit.com/) 安装 GOG 版 Noita。按照它的 Noita 页面上的指南操作，并在"Advance Settings"步骤中设置：
   1. Engine 选择"WS12WineKegworks10.0-battle.net"
   2. Operating System 选择"Windows 11"
2. 确认游戏能启动后，打开 `noita.exe` 所在的文件夹（通常是 `/Users/{User}/Applications/Noita.app/Contents/SharedSupport/prefix/drive_c/GOG Games/Noita`），把它添加到访达边栏。
3. 下载并解压适合你芯片的代理压缩包。
4. 运行代理，按提示选择 `noita.exe`，代理会自动下载并安装 mod。
5. 关闭代理，在终端中用以下命令重新启动（代理路径按实际解压位置修改）：

   ```bash
   ~/Applications/noita_proxy-macos/noita_proxy --launch-cmd '"/Users/{User}/Applications/Noita.app/Contents/MacOS/wineskinlauncher" --run "C:\GOG Games\Noita\noita.exe"'
   ```

6. 在 Noita 的"Mods"菜单中启用 mod。

以后每次联机都要用上面的命令启动代理。

</details>

<details>
<summary>Linux + Lutris 安装步骤（由 @merll002 提供）</summary>

1. 通过 Lutris 的游戏安装器安装 GOG 版 Noita：

   <img width="596" height="64" alt="Lutris 中的 Noita 安装项" src="https://github.com/user-attachments/assets/dfc2f415-1557-4716-b3e2-c62aae941344" />

2. 把本仓库的 [`scripts/start-linux.sh`](scripts/start-linux.sh) 放到代理所在的目录。
3. 在该目录中运行 `bash start-linux.sh`。
4. 按上面的主要步骤启用 mod。

</details>

## 开始联机

### 通过 Steam

1. 房主在代理中点击"创建联机大厅"，再点击"将大厅 ID 保存到剪贴板"，把 ID 发给朋友。
2. 朋友复制这个 ID，点击"连接到剪贴板中的大厅"。
3. 所有人在 Noita 中开始新游戏。

![通过 Steam 联机](https://github.com/user-attachments/assets/45cf2be6-090c-4d83-aa6b-516d94748cc5)

没有 Steam 版游戏（例如使用 GOG 版）也可以使用 Steam 网络：在代理主界面勾选"即使你没有 Steam 版游戏……"选项，然后重启代理。所有玩家都需要勾选。

### 通过 IP

房主在"使用 IP 联机"中创建服务器，其他玩家输入房主的 IP 和端口进行连接。默认端口是 5123（UDP），可以在"创建服务器"旁边修改。所有人的代理版本必须一致。

### 通过命令行

```bash
noita_proxy --host steam           # 创建 Steam 大厅
noita_proxy --host 5123            # 在指定端口创建 IP 服务器
noita_proxy --lobby <大厅代码>      # 连接 Steam 大厅
noita_proxy --lobby <IP>:<端口>     # 连接 IP 服务器
```

### 选"新游戏"还是"继续"

- **新游戏**：加入一局你没有参加过的联机游戏。
- **继续**：重新连接一局你参加过、还没有结束的联机游戏。

在代理中点击"启动 Noita"，代理会提示该点哪一个，并提前处理好存档：不属于这一局的存档会先收进存档库，主菜单中就不会出现"继续"；你在这一局的存档会自动换回来。

房主创建房间时，如果 Noita 的当前存档就是自己上次开的那一局，会接着那一局；否则开新的一局。想继续别的局，先在存档库中加载它。

### 存档库

在代理主界面右下角打开。存档按每局游戏分组，点进一局可以看到它在不同时间的备份，并加载、改名或删除，也可以给整局改名或删除整局。

- 启动游戏前和关闭游戏后会自动备份，每局保留最近 10 份。改过名的备份不会被自动删除。
- 游戏中默认每 10 分钟定时备份一次，每局另外保留最近 10 份，死亡后可以加载它继续玩：启动游戏后会问是否恢复自动存档，点"恢复"。联机时每个玩家都要加载自己的备份。间隔和开关在存档库中设置。备份跟在 Noita 自己的自动存档之后（约 3 分钟一次），所以实际时间会稍晚一点。
- 想开新的一局，点"清理当前加载存档"：当前存档会收进存档库，下次创建房间就是新的地图。已经在房间里时，房主点"结束游戏"即可。
- 加载存档时，当前存档会先收进存档库。请先关闭 Noita。
- 删除整局，或删除一局的最后一份备份时，如果它就是当前存档，游戏里的当前存档也会一起删除。请先关闭 Noita。
- 房主的备份包含联机世界的数据，加载后可以重新创建房间继续这一局。
- 只处理单局进度，不影响已解锁的内容和统计数据。
- 备份保存在代理所在目录的 `save_library` 文件夹中，点击"打开文件夹"可以直接查看。移动代理时，请把它一起移走。

## 全局天赋

以下天赋会影响整个世界，因此所有玩家都会显示：

- No More Shuffle
- Unlimited Spells
- Trick Blood Money
- Gold is Forever
- Greed
- Trick Greed
- Peace with Gods
- Extra Item in Holy Mountain
- More Love
- More Hatred
- More Blood

## 与其他 mod 的兼容性

社区维护了一份 [mod 兼容性表格](https://docs.google.com/spreadsheets/d/1nMdqzrLCav_diXbNPB9RgxPcCQzDPgXdEv-klKWJyS0)，任何人都可以补充测试结果。表格针对官方版本，在本版本中的表现可能不同。

## 交流与反馈

欢迎加入 QQ 群 **1137811029**，一起联机、交流或反馈问题：

<img width="260" alt="QQ 群 1137811029 的二维码" src="noita_proxy/assets/qq_group.png" />

- 遇到问题请在 QQ 群或[本仓库](https://github.com/craftwyrd/noita_entangled_worlds)反馈，不要把本版本的问题报告给官方。
- 从源码构建请看 [contributing.md](contributing.md)。

## 致谢

本项目建立在官方项目的工作之上，感谢：

- [IntQuant](https://github.com/IntQuant)、bgkillas 和所有官方项目的贡献者。你可以[在 Liberapay 上支持 bgkillas](https://liberapay.com/bgkillas/)。
- @EvaisaDev，允许使用 Noita Arena mod 的代码。
- @dextercd，NoitaPatcher 的作者。
- @stefnotch，编写了最初的安装说明。
- 本项目使用的其他库的作者。

## 许可证

沿用官方项目的 [MIT](LICENSE-MIT) 或 [Apache 2.0](LICENSE-APACHE) 双许可证。
