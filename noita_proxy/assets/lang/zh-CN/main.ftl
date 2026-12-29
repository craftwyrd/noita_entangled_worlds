connect_steam = 使用 Steam 联机
connect_steam_create = 创建联机大厅
connect_steam_connect = 连接到剪贴板中的大厅
connect_steam_workaround_label = 将大厅 ID 粘贴到输入框进行连接：(如果你使用的是 Wayland，且常规方式不起作用)
connect_steam_connect_2 = 连接到文本框中的大厅
connect_steam_connect_invalid_lobby_id = 剪贴板内不包含大厅代码

connect_ip = 使用 IP 联机

lang_picker = 选择语言

button_confirm = 确认
button_continue = 继续
button_retry = 重试
button_select_again = 再次选择
button_back = 返回

button_set_lang = 设置语言
button_qq_group = QQ 交流群
qq_group_copy = 复制群号

modman = Mod 管理
modman_found_automatically = 自动寻找路径：
modman_use_this = 使用这个路径
modman_select_manually = 手动选择路径
modman_path_to_exe = 选择 noita.exe 的路径
modman_invalid_path = 无效路径
modman_downloading = 正在下载 Mod...
modman_receiving_rel_info = 正在接收版本信息...
modman_unpacking = 正在解压 Mod...
modman_installed = Mod 已安装！
modman_will_install_to = noita_proxy 将会把 Mod 安装到：
modman_another_path = 选择其他路径

player_host = 房主
player_me = 我
player_player = 玩家

version_latest = (最新版)
version_check_failed = (无法检查更新)
version_checking = (检查更新中)
version_new_available = 有可用的更新：版本{ $new_version }

selfupdate = 软件更新
selfupdate_confirm = 确认更新
selfupdate_receiving_rel_info = 正在接收版本信息...
selfupdate_updated = noita_proxy 已更新！重启软件以完成更新。
selfupdate_unpacking = 正在解压中...

noita_not_yet = 还没准备好，请等待Noita启动。
noita_can_connect = 正在等待 Noita 连接。现在可以在 Noita 中开始新游戏了！
noita_connected = 本地 Noita 实例已连接。

netman_save_lobby = 将大厅 ID 保存到剪贴板
netman_show_settings = 显示设置窗口
netman_apply_settings = 应用设置并在下一次启动时生效
apply_default_settings = 将设置重置为默认值

ip_note = 注意：Steam 联机更可靠。如果可以，请使用 Steam 联机。
ip_connect = 连接至 IP
ip_host = 创建服务器
ip_host_port = 端口：

error_occured = 发生错误：
error_missing_version_field = 大厅没有版本字段。该大厅是由旧版 noita_proxy 创建的。
error_version_mismatch = 版本不匹配，大厅是由不同版本的 noita_proxy 创建的：{ $remote_version }。你当前安装的是 { $current_version }。
error_lobby_does_not_exist = 大厅不存在。请确认主菜单中 Mina 颜色选择器上方的 Steam 网络设置与房主一致。

launcher_already_started = Noita 已启动。
launcher_no_command = 无法启动 Noita：没有启动命令。
launcher_no_command_2 = 可以使用 --launch-cmd <command> 选项指定启动命令。
launcher_no_command_3 = 你可以在 Steam 启动选项中填入 `noita_proxy --launch-cmd "%command%"`，以拦截 Steam 用来启动游戏的命令。
launcher_start_game = 启动 Noita
launcher_end_run = 结束游戏
launcher_end_run_confirm = 确认
launcher_only_when_awaiting = 只能在“等待 Noita 连接”状态下启动游戏。

connect_settings = 游戏设置
connect_settings_debug = 调试设置
connect_settings_debug_en = 调试/作弊模式
connect_settings_debug_fixed_seed = 使用固定种子(每局都生成相同的世界)
connect_settings_seed = 种子：
connect_settings_max_players = 最大联机玩家数
connect_settings_wsv = 要使用的世界同步版本：
connect_settings_player_tether = 启用玩家系绳
connect_settings_player_tether_desc = 玩家系绳：当客户端玩家离主机足够远时，将其传送到主机。
connect_settings_player_tether_length = 系绳距离
connect_settings_item_dedup = 消除由世界生成产生的重复物品
connect_settings_enemy_hp_scale = 敌人生命值倍率(1 为原版)
connect_settings_local = 本地设置
connect_settings_autostart = 自动启动游戏

## Game settings

Player-have-same-starting-loadout = 所有玩家的初始法杖和药水相同(不勾选则各自随机)
connect_settings_spacewars = 即使你没有 Steam 版游戏(例如使用 GOG 版)，也允许使用 Steam 网络联机。所有玩家都需要勾选此项才能生效，重启 noita_proxy 后生效
Health-per-player = 每名玩家为共享生命值增加的上限
Enable-friendly-fire = 启用友军伤害(启用后可在 Noita 的模组设置中选择队伍)
Have-perk-pools-be-independent-of-each-other = 每名玩家的天赋池相互独立(各自在神山刷出不同的天赋)
Amount-of-chunks-host-has-loaded-at-once-synced-enemies-and-physics-objects-need-to-be-loaded-in-by-host-to-be-rendered-by-clients = 主机一次加载的区块数量；同步的敌人和物理对象需要由主机加载，客户端才能渲染
local_health_alternate_dont_run = 玩家死后变成的心脏雕像留在原地，不会长腿走动
revive_on_drop = 队友拾起雕像后，在任意位置丢下即可复活该玩家(不勾选则需丢到完全治疗道具旁)
local_health_desc_1 = 每名玩家拥有独立的生命值，所有玩家都死亡时本局游戏结束。
local_health_desc_2 = 允许玩家复活
Health-percent-lost-on-reviving = 每次复活时损失的当前生命值和最大生命值百分比
global_hp_loss = 有人复活时，其他玩家也按上述比例损失生命值
no_material_damage = notplayer(玩家死后变成的敌对分身，被击败后该玩家复活)免疫火焰、毒液、溺水等材料伤害
perma_death = 玩家永久死亡
physics_damage = notplayer 会受到物理物体的撞击伤害
shared_health_desc_1 = 所有玩家共享生命值，生命值上限随玩家数量增加。
shared_health_desc_2 = 按百分比计算的伤害和完全治疗效果会相应调整。
shared_health_desc_3 = 这是本模组最初的游戏模式。
Local-health = 独立生命值模式(击败复活)
Local-health-alt = 独立生命值模式(雕像复活)
Local-health-perma = 独立生命值模式(永久死亡)
Shared-health = 共享生命值模式
Game-mode = 游戏模式
world-sync-is-pixel-sync-note = 注意：世界同步指的是同步世界中的像素(材质)的部分。敌人和其他实体不受此影响。
Higher-values-result-in-less-performance-impact = 值越高，对性能影响越小。
World-will-be-synced-every-this-many-frames = 世界将每隔这么多帧同步一次。

## Saves

saves_title = 存档库
saves_current = 当前存档：
saves_none = 没有进行中的游戏
saves_not_found = 没有找到 Noita 的存档目录。启动过一次游戏后再重启本软件。
saves_backup_now = 立即备份
saves_unload = 清理当前加载存档
saves_unload_desc = 把当前加载的存档收进存档库，不会删除任何存档。下次创建房间会开新的一局。
saves_open = 打开存档库
saves_empty = 还没有存档。点"立即备份"可以保存当前进度。
saves_auto_desc = 启动游戏前和关闭游戏后会自动备份。自动备份和定时备份每局各留最近 10 份，单独改过名的备份会一直保留。
saves_kind_manual = 手动备份
saves_kind_stored = 切换时存入
saves_kind_auto = 自动备份
saves_kind_timed = 定时备份
saves_timed = 游戏中定时备份，每隔
saves_timed_minutes = 分钟一次
saves_has_world = 含联机世界
saves_run_started = { $time } 开局
saves_run_unknown = 开局时间未知
saves_run_current = 当前
saves_run_backups = { $count } 份备份
saves_last_backup = 最近备份：{ $time }
saves_back = 返回
saves_load = 加载
saves_load_desc = 换成这个存档。当前存档会先收进存档库。
saves_loaded = 已加载。
saves_loaded_autosave = 已加载。启动游戏后会问是否恢复自动存档，请点"恢复"。
saves_open_folder = 打开文件夹
saves_rename_run = 整局改名
saves_delete_run = 删除整局
saves_delete_run_desc = 删除这一局的所有备份，不影响游戏里的当前存档。
saves_delete_run_current_desc = 删除这一局的所有备份，以及游戏里的当前存档。
saves_delete_run_confirm = 确认删除 { $count } 份备份
saves_delete_run_current_confirm = 确认删除 { $count } 份备份和当前存档
saves_rename = 改名
saves_delete = 删除
saves_delete_confirm = 确认删除
saves_delete_current_confirm = 确认删除，当前存档也会删除
saves_cancel = 取消
saves_close_game_first = 请先关闭 Noita。
saves_working = 正在处理存档…
saves_error = 存档操作失败：{ $error }
saves_tag_host = 联机·房主
saves_tag_coop = 联机
saves_tag_solo = 单人
saves_playtime = 时长 { $time }
saves_seed = 种子 { $seed }
saves_just_now = 刚刚
saves_minutes_ago = { $count } 分钟前
saves_hours_ago = { $count } 小时前
saves_days_ago = { $count } 天前
saves_hint_continue = 你有这一局的存档，进游戏后点"继续"。
saves_hint_restore = 你有这一局的存档，进游戏后会问是否恢复自动存档，请点"恢复"。
saves_hint_new_game = 你还没有这一局的存档，进游戏后点"新游戏"。
saves_hint_will_store = 当前存档不属于这一局，启动时会先收进存档库。
version_unknown = 未知(旧版本)
version_player_rejected = { $name } 的版本不符，已移出房间：对方是 { $remote_version }，你是 { $current_version }。

## Player appearance

Gem = 宝石
Amulet = 护身符
Crown = 皇冠
Cape-edge-color = 斗篷边缘颜色
Cape-color = 斗篷颜色
Forearm-color = 前臂颜色
Arm-color = 手臂颜色
Alt-color = 次要颜色
Main-color = 主要颜色
Reset-colors-to-default = 将颜色重置为默认值
Shift-hue = 调整色相

## Connected

Show-debug-info = 显示调试/连接信息
hint_spectate = 使用 [',' 或十字键左] 和 ['.' 或十字键右] 键旁观其他玩家。按 '/' 回到自己视角。
hint_ping = [鼠标中键或右摇杆] 会生成一个标记
Show-debug-plot = 显示调试图表
Record-everything-sent-to-noita = 记录发送给 Noita 的所有内容

## IP Connect

ip_could_not_connect = 无法连接
ip_wait_for_connection = 正在连接至 IP...
## Info

info_stress_tests = 我们会在每周六 18:00 UTC 开启公共大厅(也称为压力测试)。加入我们的 Discord 以获取更多信息。
Info = 信息
## Local settings

connect_settings_random_ports = 不使用预设端口。这会让系统更稳定，并允许在同一台计算机上启动多个 proxy，但 Noita 必须通过 proxy 启动。

## UX settings

ping-note = 标记箭头参数
ping-lifetime = 标记箭头持续时间(秒)。
ping-scale = 标记箭头大小。
ping-lifetime-tooltip = 此参数会改变标记箭头存活的帧数(秒数*60，因为游戏应该以 60 fps 运行)。范围：0-60 秒。
ping-scale-tooltip = 此参数会改变标记箭头的大小。我不知道单位是什么，但范围是 0-1.5 个单位。)

hide-cursors-checkbox = 禁用其他人的光标
hide-cursors-checkbox-tooltip = 有时候你可能会把朋友的光标和自己的光标混淆。这种情况下，你可以通过这个复选框将它们全部禁用。
## Steam connect

Switch-mode-and-restart = 切换模式并重启
Make-lobby-public = 将大厅设为公开
## Lobby list

Open-lobby-list = 打开大厅列表
Only-EW-lobbies = 仅显示 EW 大厅
Join = 加入
Not-Entangled-Worlds-lobby = 不是 Entangled Worlds 大厅
No-public-lobbies-at-the-moment = 目前没有公开大厅 :(
Lobby-list-pending = 大厅列表加载中...
Refresh = 刷新
Lobby-list = 大厅列表

## Gamemode names

game_mode_Shared = 共享生命值模式
game_mode_LocalNormal = 独立生命值模式(击败复活)
game_mode_LocalPermadeath = 独立生命值模式(永久死亡)
game_mode_LocalAlternate = 独立生命值模式(雕像复活)
game_mode_PvP = PvP

## PvP settings

pvp_desc = 回合制 PvP：各回合在不同生物群系中对战，回合之间在神山休整。
pvp_kill_steal = 击杀玩家时获得对方金币的百分比(启用金币共享时无效)
pvp_dont_steal = 击杀者获得金币，但被击杀者不会损失金币
pvp_chest_on_win = 回合获胜者在神山获得一个宝箱
pvp_timed = 限制回合和神山休整的时间
pvp_wait_for_time = 回合必须等倒计时结束(只剩一名幸存者时不会提前结束，也不判定胜者)
pvp_time_in_hm = 神山休整时间(秒)
pvp_time_in_round = 每回合时间(秒)
pvp_wait_on_players = 等所有玩家都结束当前回合后，才能开始下一回合

## Host settings

settings_world_generation = 世界生成
duplicate_synced_entities = 不对同步实体去重(每个玩家都可能各生成一份，同一物品或敌人会出现多个)
duplicate_items_only = 仅物品生成多份，怪物只保留一份
nice_terraforming = 让黑洞和爆炸也能破坏尚未探索过的区块
disable_kummitus = 仅在房主端保留 Kummitus(手持你过往法杖的玩家幽灵)，其他玩家端不生成
give_host_sampo = 其他玩家拾取 Sampo 时，将其转移到房主所在位置
spell_ban_list = 禁用的法术：填写内部 ID，用英文逗号分隔且不加空格，例如 NUKE,BLACK_HOLE
settings_player = 玩家设置
share_gold = 所有玩家共享金币
home_on_players = 追踪类法术也会追踪玩家
settings_perks = 天赋
perk_ban_list = 禁用的天赋
perk_ban_list_hint = 禁用后不再出现在神山中。点击天赋即可禁用或恢复。
perk_ban_count = 已禁用 { $count } 个
perk_ban_recommended = 推荐禁用（联机时有已知 bug）
perk_ban_reason_homunculus = 多人同时在线时可能导致游戏崩溃
perk_ban_reason_saving_grace = 变形状态下死亡可能卡在 1 点生命值，无法被复活
perk_ban_others = 其他天赋
perk_ban_list_ids = 其他 mod 的天赋
perk_ban_list_ids_hint = 所有禁用天赋的内部 ID，用英文逗号分隔且不加空格
shared_globals = 向队友共享的天赋
shared_globals_hint = 一人拾取，全队生效。点击天赋即可取消或恢复共享。取消共享可能导致异常，由此产生的问题请勿反馈。
shared_globals_count = 共享 { $count } 个
shared_globals_ids = 其他 mod 的全局天赋
shared_globals_ids_hint = 所有不共享的全局天赋的内部 ID，用英文逗号分隔且不加空格
perk_search = 搜索天赋
perk_search_empty = 没有匹配的天赋
perk_popup_done = 完成

## Audio settings

audio_dropoff = 他人语音随距离衰减的速度(越大衰减越快，0 为不衰减)
audio_range = 语音最远可听距离(像素，超出后听不到)
audio_input_volume = 麦克风总音量
audio_output_volume = 语音播放总音量
audio_loopback = 监听自己的声音(用于测试麦克风)
audio_global = 让其他人无论距离多远都能听到我
audio_push_to_talk = 按键说话(默认 T 键，可在 Noita 的模组设置中修改)
audio_player_position = 以角色位置而非镜头位置计算语音距离
audio_mute_in = 关闭麦克风
audio_mute_in_while_polied = 被变形时关闭麦克风
audio_mute_in_while_dead = 死亡时关闭麦克风
audio_mute_out = 不播放他人语音
audio_disabled = 完全禁用语音功能
audio_input_device = 输入设备(麦克风)
audio_output_device = 输出设备(扬声器/耳机)
audio_default = 恢复默认语音设置

## Lobby and local options

show_host_settings = 显示房主设置(游戏规则)
show_audio_settings = 显示语音设置
allow_friends = 允许 Steam 好友加入(公开大厅时无需勾选)
nickname = 昵称
no_more_players = 禁止新玩家加入
no_chunkmap_to_players = 不向其他玩家发送区块地图
no_chunkmap = 不显示区块地图（默认勾选，可节省内存）
invert_border = 反转边框颜色
