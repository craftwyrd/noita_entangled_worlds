# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Noita Entangled Worlds 是 Noita 的在线联机合作 mod，由三部分组成：游戏内的 Lua mod、注入游戏的 Rust DLL、独立运行的 Rust 代理程序。

## 项目背景

本仓库（`craftwyrd/noita_entangled_worlds`）fork 自官方 `IntQuant/noita_entangled_worlds`，从官方 v1.6.8 起独立维护和发布，目标是让用户直接使用本版本联机。主要方向是解决官方遗留的 issue、改进整体架构、优化中文体验。

- 自更新和 mod 下载都指向本仓库的 release，地址在 `noita_proxy/src/bookkeeping/releases.rs`。不要改回官方地址。
- 不要求与官方版本联机兼容。
- `README.md` 是中文（默认），`README.en.md` 是英文，修改时两份保持同步。

## 命令

根目录没有 Cargo workspace，`noita_proxy`、`ewext`、`noita_api`、`shared` 各自独立，cargo 命令要进入对应目录执行。

```bash
# 代理（在 noita_proxy/ 下）
cargo build
cargo test -p noita_proxy                 # CI 运行的测试
cargo test -p noita_proxy lobby_code      # 按名称过滤，运行单个测试或模块
cargo test -p tangled                     # 底层网络库的测试，CI 不跑

# ewext（在 ewext/ 下）
cargo test                                # 可在 64 位主机目标上运行，CI 不跑
cargo build --release --target=i686-pc-windows-gnu   # 产物需复制为 quant.ew/ewext.dll

# lint：CI 对 ewext 和 noita_proxy 分别执行
cargo fmt --check
cargo clippy -- -D clippy::all
```

`Justfile` 封装了常用流程（按 Linux + wine 编写）：`just build_ext` 编译 ewext 并复制到 mod 目录；`just run` 编译 ewext 并启动代理；`just run2`、`just run3` 用于在本机启动更多实例。

- `tangled` 的测试固定使用 UDP 端口 55999–56007。在 Windows 上若全部报 `os error 10013`，通常是端口被系统保留，可用 `netsh interface ipv4 show excludedportrange protocol=udp` 确认。
- Noita 是 32 位程序，实际使用的 ewext 必须是 i686。依赖游戏内存布局的代码用 `#[cfg(target_arch = "x86")]` 隔开，其他架构只有桩实现，所以主机上测试通过不代表这部分代码有效。
- CI 用固定的 `nightly-2026-10-02` 编译 ewext：更新的 nightly 会让 windows-gnu 使用原生 TLS，DLL 被 Noita 加载后崩溃。mingw 工具链也有最低版本要求，原因见 `.github/workflows/` 中 release 工作流的注释。
- 运行代理需要 Steam 动态库，文件在 `redist/`，需放到可执行文件旁。
- 不要随手运行 `just release`：它会执行 `git add -A`、提交、打 tag 并推送，推送的 `v*` tag 会触发 CI 发布。版本号取自 `noita_proxy/Cargo.toml`。

### 调试用环境变量

| 变量 | 作用 |
| --- | --- |
| `NP_SKIP_MOD_CHECK=1` | 跳过 mod 版本检查和自动安装。开发时要设，否则代理会因缺少 `files/version.lua` 或版本不符而重新安装 mod |
| `NP_NOITA_ADDR=127.0.0.1:21252` | 代理与游戏的通信地址，默认端口 21251。本机多开时每对代理和游戏用不同端口，两边都要设 |
| `NP_DISABLE_STEAM=1` | 不初始化 Steam |
| `NP_APPID=480` | 覆盖 Steam app id |

## 架构

```
Noita 进程                                             代理进程
quant.ew (Lua) <-Lua C API-> ewext (DLL) <-本机 TCP-> noita_proxy <-Steam / tangled(QUIC)-> 其他玩家的代理
```

- `quant.ew/`：Lua mod，入口是 `init.lua`。大部分玩法同步逻辑在这里。
- `ewext/`：Lua 通过 `require("ewext")` 加载的 cdylib，导出函数在 `ewext/src/lib.rs` 的 `luaopen_ewext` 中注册。负责与代理的连接、实体同步，以及直接读写游戏内存中的像素。
- `noita_proxy/`：egui 界面与命令行、大厅和联机、世界与实体的存储及权限管理、语音、mod 安装和自更新。
- `noita_proxy/tangled/`：基于 quinn 的网络库，用于 IP 直连；Steam 连接走 `net/steam_networking.rs`。两者由 `net/omni.rs` 统一成 `OmniPeerId` 和 `PeerVariant`。
- `shared/`：ewext 与代理共用的消息类型（`NoitaInbound`、`NoitaOutbound`、`des` 模块）和 TCP 分帧。
- `noita_api/`：Noita Lua API 的 Rust 绑定。组件和函数由 `noita_api_macro` 根据 `components.json`、`lua_api.json` 生成。生成这两个 JSON 的 `scripts/parse_*.py` 里的输出路径仍是旧的 `ewext/noita_api_macro/`。

### 消息路径

1. **Lua RPC（玩家之间）**：`net.new_rpc_namespace()` 返回的表，给它赋值函数就注册了一个 RPC，调用即广播。`rpc.opts_reliable()` 和 `rpc.opts_everywhere()` 只对紧接着定义的那一个 RPC 生效。回调中用 `ctx.rpc_peer_id`、`ctx.rpc_player_data` 获取调用者。
   - RPC 编号按注册顺序分配，因此所有玩家加载的系统及顺序必须一致。外部 mod 使用带 id 的命名空间来避免冲突。
2. **Lua → 代理**：`net.proxy_send(key, value)` 发送以空格分隔的文本，由 `noita_proxy/src/net.rs` 的 `handle_message_to_proxy` 解析；二进制消息用 `net.proxy_bin_send`，对应 `handle_bin_message_to_proxy`。
3. **代理 → Lua**：由 `quant.ew/files/core/net_handling.lua` 的 `net_handling.proxy.<key>` 处理。游戏设置在连接时通过 `try_ws_write_option` 下发，Lua 端从 `ctx.proxy_opt` 读取。
4. **ewext ↔ 代理、ewext ↔ 其他玩家的 ewext**：使用 `shared` 中的类型。代理之间的消息是 `net/messages.rs` 的 `NetMsg`。

消息和存档用 bitcode 编码，格式不自描述，枚举按变体的位置编码：`EntityUpdate` 等枚举的新变体只能加在末尾。改动 `shared` 后，ewext 和代理都要重新编译。改动存档结构时，注意 `bookkeeping/save_state.rs` 中靠更换 run info 文件名来作废旧存档的机制。

### 每局编号与存档库

每局有一个随机编号（`save_state.rs` 的 `RunId`），随 `GameSettings` 发给客机，由 `quant.ew/init.lua` 写入 Noita 全局变量 `ew_run_id`。`bookkeeping/save_library.rs` 在启动游戏前比对编号，换出不属于这一局的存档；Lua 端加载世界时再查一次，不符则停止同步。界面在 `save_manager.rs`。

### Lua 系统

每个功能是 `quant.ew/files/system/<name>/<name>.lua`，返回一个 `module` 表，其中 `on_` 开头的函数自动注册为钩子（列表见 `docs/hooks.md`）。新系统要在 `init.lua` 的 `load_modules()` 中用 `ctx.load_system` 加载，部分系统只在特定 `game_mode` 或选项下加载。

- `ctx`、`net`、`util`、`player_fns`、`inventory_helper`、`constants`、`np`（NoitaPatcher）、`ewext` 是 `init.lua` 设置的全局变量。
- 同一功能在不同模式下的多种实现通过 `ctx.cap` 提供，见 `docs/capabilities.md`。例如 `local_health` 模式下 `ctx.cap.health` 只有部分函数。
- 修改原版脚本通常用 `ModLuaFileAppend`，追加的文件放在系统目录的 `append/` 下。这些脚本不在 mod 的 Lua 上下文中运行，要通过 `util.add_cross_call` 和 `CrossCall` 调用 mod 函数。
- `quant.ew/data/` 中的文件会覆盖游戏同路径的原版文件。
- 供其他 mod 使用的稳定接口在 `files/api/`，示例见 `ew_api_example/`；`ew_api_example/module.lua` 末尾的注释列出了各个 `ew_*` 标签和变量组件的含义。

### 同步与权限

- **实体（DES，Distributed Entity Sync）**：`ewext/src/modules/entity_sync.rs` 及其子目录。每个实体归一个玩家所有，各玩家广播自己的兴趣范围，范围内的玩家会收到所有者的实体数据。`LocalDiffModel` 管理自己拥有的实体，`RemoteDiffModel` 管理他人的实体。`Gid` 是跨重新加载不变的全局 id，`Lid` 是所有者分配的 id。代理端的 `net/des.rs` 负责存储实体和分配所有权。
- **像素世界**：`system/world_sync` 经 ewext 读取像素并发给代理，由 `net/world.rs` 按区块管理权限、监听、存储和爆炸计算。
- **主机**：由代理判定，保存权威的世界、实体和标志数据；Lua 端有只在主机或客户端触发的钩子。

## 本地化

代理界面文本在 `noita_proxy/assets/lang/<语言>/main.ftl`，代码中用 `tr("key")` 或 `tr_a` 读取。缺失的翻译回退到 `en-US`，所以新键至少要加到 `en-US`。新增语言还要在 `noita_proxy/src/util/lang.rs` 的 `LANGS` 中登记。游戏内文本在 `quant.ew/translations.csv`，与前者相互独立。
