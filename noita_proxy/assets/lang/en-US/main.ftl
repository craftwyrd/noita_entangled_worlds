connect_steam = Connect using steam
connect_steam_create = Create lobby
connect_steam_connect = Connect to lobby in clipboard
connect_steam_workaround_label = Connect by pasting lobby id in this field: (In case you are using Wayland and the normal way doesn't work)
connect_steam_connect_2 = Connect to lobby in the text field
connect_steam_connect_invalid_lobby_id = Clipboard does not contain a lobby code

connect_ip = Connect using ip

lang_picker = Choose a language

button_confirm = Confirm
button_continue = Continue
button_retry = Retry
button_select_again = Select again
button_back = Back

button_set_lang = Select language
button_qq_group = QQ group
qq_group_copy = Copy group number

modman = Mod manager
modman_found_automatically = Found a path automatically:
modman_use_this = Use this one
modman_select_manually = Select manually
modman_path_to_exe = Select path to noita.exe
modman_invalid_path = This path is not valid
modman_downloading = Downloading mod...
modman_receiving_rel_info = Receiving release info...
modman_unpacking = Unpacking mod...
modman_installed = Mod has been installed!
modman_will_install_to = Proxy will install the mod to:
modman_another_path = Select a different path

player_host = Host
player_me = Me
player_player = Player

version_latest = (latest)
version_check_failed = (could not check for updates)
version_checking = (checking for updates)
version_new_available = Update available to { $new_version }

selfupdate = Self update
selfupdate_confirm = Confirm update
selfupdate_receiving_rel_info = Receiving release info...
selfupdate_updated = Proxy updated! Restart it now.
selfupdate_unpacking = Unpacking...

noita_not_yet = Not yet ready. Please wait before starting noita.
noita_can_connect = Awaiting Noita connection. It's time to start new game in Noita now!
noita_connected = Local Noita instance connected.

netman_save_lobby = Save lobby id to clipboard
netman_show_settings = Show settings screen
netman_apply_settings = Apply settings to be used in the next run
apply_default_settings = Resets settings to default

ip_note = Note: steam networking is more reliable. Use it, if possible.
ip_connect = Connect to IP
ip_host = Create a server
ip_host_port = Port:

error_occured = An error occured:
error_missing_version_field = Lobby does not have a version field. The lobby was created by an old proxy version.
error_version_mismatch = Lobby was created by proxy with a different version: { $remote_version }. You have { $current_version } currently installed.
error_lobby_does_not_exist = Lobby does not exist. ensure your steam networking settings above mina color picker in main menu match the hosts.

launcher_already_started = Noita is already started.
launcher_no_command = Can't start noita: no launch command.
launcher_no_command_2 = Launch command can be specified with --launch-cmd <command> option.
launcher_no_command_3 = You can put `noita_proxy --launch-cmd "%command%"` in steam's launch options to intercept whatever command steam uses to start the game.
launcher_start_game = Start noita
launcher_end_run = End run
launcher_end_run_confirm = Confirm
launcher_only_when_awaiting = Can only launch the game in "waiting for noita connection" state.

connect_settings = Game settings
connect_settings_debug = Debug settings
connect_settings_debug_en = Debug/cheat mode
connect_settings_debug_fixed_seed = Use fixed seed
connect_settings_seed = Seed:
connect_settings_max_players = Max players
connect_settings_wsv = World sync version to use:
connect_settings_player_tether = Player tether enabled
connect_settings_player_tether_desc = Player tether: Teleports clients to host if they get far enough.
connect_settings_player_tether_length = Tether length
connect_settings_item_dedup = Deduplicate (sync) items spawned by world generation.
connect_settings_enemy_hp_scale = Enemy hp scale.
connect_settings_local = Local settings
connect_settings_autostart = Start the game automatically

## Game settings

Player-have-same-starting-loadout = Players have the same starting loadout
connect_settings_spacewars = Allow using steam networking even if you don't have the game on steam, in case you have the gog version of the game. All players need this ticked to work, restart proxy to take effect
Health-per-player = Health per player
Enable-friendly-fire = Enable friendly fire, allows picking teams in game settings
Have-perk-pools-be-independent-of-each-other = Have perk pools be independent of each other
Amount-of-chunks-host-has-loaded-at-once-synced-enemies-and-physics-objects-need-to-be-loaded-in-by-host-to-be-rendered-by-clients = Amount of chunks host has loaded at once, synced enemies and physics objects need to be loaded in by host to be rendered by clients
local_health_desc_1 = Every player has their own health, run ends when all player are dead.
local_health_desc_2 = There is a respawn mechanic.
Health-percent-lost-on-reviving = Percent of Max HP lost on reviving
global_hp_loss = Lose HP globally
local_health_alternate_dont_run = Reviving statue does not run
revive_on_drop = Revive player anywhere when dropping heart
no_material_damage = No material damage
perma_death = Perma death
physics_damage = Physics damage
shared_health_desc_1 = Health is shared, but scales with player count.
shared_health_desc_2 = Percentage-based damage and full heals are adjusted.
shared_health_desc_3 = The original mode.
Local-health = Local health
Local-health-alt = Local health alternate
Local-health-perma = Local health perma death
Shared-health = Shared health
Game-mode = Game mode
world-sync-is-pixel-sync-note = Note: World sync refers to the part that syncs pixels(materials) of the world. Enemies and other entities aren't affected by this.
Higher-values-result-in-less-performance-impact = Higher values result in less performance impact.
World-will-be-synced-every-this-many-frames = World will be synced every this many frames.

## Saves

saves_title = Saves
saves_current = Current save:
saves_none = No run in progress
saves_not_found = Could not find Noita's save directory. Start the game once, then restart the proxy.
saves_backup_now = Back up now
saves_unload = Clear loaded save
saves_unload_desc = Moves the current save into your saves, nothing is deleted. The next lobby you create starts a new run.
saves_open = Open saves
saves_empty = No saves yet. Use "Back up now" to keep your current progress.
saves_auto_desc = Automatic backups are made before the game starts and after it closes. The last 10 automatic and the last 10 timed backups of each run are kept, renamed ones forever.
saves_kind_manual = Manual
saves_kind_stored = Stored on switch
saves_kind_auto = Automatic
saves_kind_timed = Timed
saves_timed = Back up while playing, every
saves_timed_minutes = minutes
saves_has_world = Includes the multiplayer world
saves_run_started = Started { $time }
saves_run_unknown = Unknown start time
saves_run_current = Current
saves_run_backups = Backups: { $count }
saves_last_backup = Last backup: { $time }
saves_back = Back
saves_load = Load
saves_load_desc = Switch to this save. The current one is stored here first.
saves_loaded = Loaded.
saves_loaded_autosave = Loaded. The game will ask whether to restore the autosave, choose to restore it.
saves_open_folder = Open folder
saves_rename_run = Rename run
saves_delete_run = Delete run
saves_delete_run_desc = Deletes all backups of this run. The current save in the game isn't affected.
saves_delete_run_current_desc = Deletes all backups of this run, and the current save in the game.
saves_delete_run_confirm = Confirm deleting all backups ({ $count })
saves_delete_run_current_confirm = Confirm deleting all backups ({ $count }) and the current save
saves_rename = Rename
saves_delete = Delete
saves_delete_confirm = Confirm deletion
saves_delete_current_confirm = Confirm deletion, including the current save
saves_cancel = Cancel
saves_close_game_first = Close Noita first.
saves_working = Processing saves…
saves_error = Save operation failed: { $error }
saves_tag_host = Multiplayer (host)
saves_tag_coop = Multiplayer
saves_tag_solo = Singleplayer
saves_playtime = Time { $time }
saves_seed = Seed { $seed }
saves_just_now = Just now
saves_minutes_ago = { $count } min ago
saves_hours_ago = { $count } h ago
saves_days_ago = { $count } d ago
saves_hint_continue = You have a save of this run, choose "Continue" in the game.
saves_hint_restore = You have a save of this run. The game will ask whether to restore the autosave, choose to restore it.
saves_hint_new_game = You don't have a save of this run yet, choose "New Game" in the game.
saves_hint_will_store = Your current save is from a different run. It will be moved to your saves when the game starts.
version_unknown = unknown (older version)
version_player_rejected = { $name } was removed because of a different version: they have { $remote_version }, you have { $current_version }.

## Player appearance

Gem = Gem
Amulet = Amulet
Crown = Crown
Cape-edge-color = Cape edge color
Cape-color = Cape color
Forearm-color = Forearm color
Arm-color = Arm color
Alt-color = Alt color
Main-color = Main color
Reset-colors-to-default = Reset colors to default
Shift-hue = Shift hue

## Connected

Show-debug-info = Show debug/connection info
hint_spectate = Use [',' or d-pad-left] and ['.' or d-pad-right] keys to spectate over other players. '/' for self
hint_ping = [Middle mouse button or right thumb stick] spawns a ping
Show-debug-plot = Show debug plot
Record-everything-sent-to-noita = Record EVERYTHING sent to noita.

## IP Connect

ip_could_not_connect = Could not connect
ip_wait_for_connection = Connecting to ip...
## Info

info_stress_tests = We're doing public lobbies (a.k.a stress tests) every saturday, 18:00 UTC. Join our discord for more info.
Info = Info
## Local settings

connect_settings_random_ports = Don't use a predetermined port. Makes things a bit more robust and allows multiple proxies to be launched on the same computer, but Noita will have to be launched through the proxy.

## UX settings

ping-note = Ping arrow parameters
ping-lifetime = Ping arrow lifetime in seconds.
ping-scale = Ping arrow size.
ping-lifetime-tooltip = This parameter changes how much frames (seconds*60, since game is supposed to run 60 fps?) ping arrow lives. Range: 0-60 seconds.
ping-scale-tooltip = This parameter changes size of ping arrow. I dont know which units it is, but range is 0-1.5 units.

hide-cursors-checkbox = Disable others' cursors
hide-cursors-checkbox-tooltip = Sometimes you can confuse your friends' cursors with yours. In that case, you can disable them altogether with this checkbox.
## Steam connect

Switch-mode-and-restart = Switch mode and restart
Make-lobby-public = Make lobby public
## Lobby list

Open-lobby-list = Open lobby list
Only-EW-lobbies = Only EW lobbies
Join = Join
Not-Entangled-Worlds-lobby = Not Entangled Worlds lobby
No-public-lobbies-at-the-moment = No public lobbies at the moment :(
Lobby-list-pending = Lobby list pending...
Refresh = Refresh
Lobby-list = Lobby list

## Gamemode names

game_mode_Shared = Shared health
game_mode_LocalNormal = Local health
game_mode_LocalPermadeath = Local health (Permadeath)
game_mode_LocalAlternate = Local health (Alternate)
game_mode_PvP = PvP

## PvP settings

pvp_desc = round based pvp mode
pvp_kill_steal = % money stolen on kill
pvp_dont_steal = just gain money instead of stealing
pvp_chest_on_win = spawns chest on win
pvp_timed = timed rounds/hm
pvp_wait_for_time = wait on time to finish round
pvp_time_in_hm = time in hm
pvp_time_in_round = time in round
pvp_wait_on_players = wait on players to finish round to start next round

## Host settings

settings_world_generation = World generation
duplicate_synced_entities = duplicate synced entities
duplicate_items_only = only duplicate items, keep a single copy of enemies
nice_terraforming = fix blackholes/explosions to work in unseen chunks
disable_kummitus = disable kummitus on non hosts
give_host_sampo = give host sampo on collection
spell_ban_list = spell ban list, by internal names, comma separated
settings_player = Player settings
share_gold = Share Gold
home_on_players = have homing home on players
settings_perks = Perks
perk_ban_list = Banned perks
perk_ban_list_hint = Banned perks no longer appear in holy mountains. Click a perk to ban or allow it.
perk_ban_count = { $count } banned
perk_ban_recommended = Recommended to ban (known multiplayer bugs)
perk_ban_reason_homunculus = Can crash the game while several players are connected
perk_ban_reason_saving_grace = Dying while polymorphed can leave you stuck at 1 hp and impossible to revive
perk_ban_others = Other perks
perk_ban_list_ids = Perks from other mods
perk_ban_list_ids_hint = Internal ids of all banned perks, comma separated without spaces
shared_globals = Shared perks
shared_globals_hint = When one player picks up a shared perk, the whole team gets it. Click a perk to stop or resume sharing it. Not sharing may cause undefined behaviour, please do not report issues caused by it.
shared_globals_count = { $count } shared
shared_globals_ids = Global perks from other mods
shared_globals_ids_hint = Internal ids of all global perks that are not shared, comma separated without spaces
perk_search = Search perks
perk_search_empty = No matching perks
perk_popup_done = Done

## Audio settings

audio_dropoff = drop off rate of audio from others
audio_range = maximal range of audio
audio_input_volume = global input volume
audio_output_volume = global output volume
audio_loopback = loopback audio
audio_global = have voice always be played
audio_push_to_talk = push to talk, keybinds in noita, T by default
audio_player_position = use player position rather than camera position
audio_mute_in = mute input
audio_mute_in_while_polied = mute input while polied
audio_mute_in_while_dead = mute input while dead
audio_mute_out = mute output
audio_disabled = disabled
audio_input_device = Input Device
audio_output_device = Output Device
audio_default = default

## Lobby and local options

show_host_settings = Show host settings
show_audio_settings = Show audio settings
allow_friends = Allow friends
nickname = nickname
no_more_players = don't let more players join
no_chunkmap_to_players = don't send chunk map to players
no_chunkmap = don't show chunk map (checked by default to save memory)
invert_border = Invert border
