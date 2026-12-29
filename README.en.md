# Noita Entangled Worlds (craftwyrd's fork)

[简体中文](README.md) | **English**

Noita Entangled Worlds is an online co-op multiplayer mod for Noita that lets you and your friends play in the same world.

This repository is a fork of [IntQuant/noita_entangled_worlds](https://github.com/IntQuant/noita_entangled_worlds). It has been maintained and released independently since official v1.6.8.

## Why this fork exists

The official version is updated slowly, some known issues have gone unresolved for a long time, and its Chinese localization is incomplete. This fork uses AI-assisted development to make larger, ongoing improvements, focusing on:

- Resolving outstanding issues from the official repository
- Improving the overall architecture
- Improving the Chinese interface and descriptions

### Current differences from the official version

- Host settings, voice settings and lobby options are available in Chinese, and unclear Chinese descriptions have been rewritten
- App updates and mod downloads both come from this repository's releases

See [Releases](https://github.com/craftwyrd/noita_entangled_worlds/releases) for the changes in each version.

> [!IMPORTANT]
> **You can't play with people on the official version.** Every player needs the same version from this repository.

## What is synced

- Players' positions, health, perks and inventories
- Wand and item usage
- Items in the world (one player can throw a wand, potion, spell or item, and another can pick it up)
- Enemies and their attacks
- Pixels of the world
- Fungal shifts
- Polymorphing

## Installation

1. Download the archive for your system from [Releases](https://github.com/craftwyrd/noita_entangled_worlds/releases):

   | System | File |
   | --- | --- |
   | Windows | `noita_proxy-win.zip` |
   | Linux | `noita_proxy-linux.zip` |
   | macOS (Apple silicon) | `noita_proxy-macos-arm64.zip` |
   | macOS (Intel) | `noita_proxy-macos-intel.zip` |

2. Unpack it and run `noita_proxy` ("the proxy" below). It installs the mod automatically, so you don't need to download `quant.ew.zip` yourself. The Windows archive includes the mod and installs it without a network connection, so keep the unpacked files in the same folder. On other systems the mod is downloaded.
3. Start Noita. In the "Mods" menu, enable unsafe mods, then enable the "Quant's Entangled Worlds" mod.

![Proxy main window](https://github.com/user-attachments/assets/817cd204-1815-4834-803b-58761b21dc51)

![Enabling the mod in Noita](https://github.com/IntQuant/noita_entangled_worlds/assets/10220080/3a45f0ad-2ef1-4896-805c-1c1266e039c4)

<details>
<summary>Switching from the official version</summary>

The official version only updates itself to newer official versions, so you need to download the proxy from this repository manually the first time. Later updates will come from this repository.

</details>

<details>
<summary>macOS (provided by @Ownezx and @Roenalt)</summary>

1. Install the GOG version of Noita using [Porting Kit](https://www.portingkit.com/). Follow the guide on its Noita page, with these options in the "Advance Settings" step:
   1. Set the Engine to "WS12WineKegworks10.0-battle.net"
   2. Set the Operating System to "Windows 11"
2. After confirming that the game launches, open the folder containing `noita.exe` (usually `/Users/{User}/Applications/Noita.app/Contents/SharedSupport/prefix/drive_c/GOG Games/Noita`) and add it to the Finder sidebar.
3. Download and unpack the proxy archive for your chip.
4. Run the proxy and select `noita.exe` when asked. The proxy then downloads and installs the mod.
5. Close the proxy and start it again from a terminal with this command, adjusting the proxy path to where you unpacked it:

   ```bash
   ~/Applications/noita_proxy-macos/noita_proxy --launch-cmd '"/Users/{User}/Applications/Noita.app/Contents/MacOS/wineskinlauncher" --run "C:\GOG Games\Noita\noita.exe"'
   ```

6. Enable the mod in Noita's "Mods" menu.

You need to start the proxy with the command above every time you want to play multiplayer.

</details>

<details>
<summary>Linux with Lutris (provided by @merll002)</summary>

1. Install the GOG version of Noita through the Lutris game installer:

   <img width="596" height="64" alt="Noita installer entry in Lutris" src="https://github.com/user-attachments/assets/dfc2f415-1557-4716-b3e2-c62aae941344" />

2. Put [`scripts/start-linux.sh`](scripts/start-linux.sh) from this repository in the proxy's directory.
3. Run `bash start-linux.sh` in that directory.
4. Enable the mod as described in the main steps above.

</details>

## Playing together

### Via Steam

1. The host clicks "Create lobby" in the proxy, then "Save lobby id to clipboard", and sends the ID to their friends.
2. Friends copy the ID and click "Connect to lobby in clipboard".
3. Everyone starts a new game in Noita.

![Connecting via Steam](https://github.com/user-attachments/assets/45cf2be6-090c-4d83-aa6b-516d94748cc5)

You can use Steam networking without the Steam version of the game (for example, with the GOG version). Tick "Allow using steam networking even if you don't have the game on steam" on the proxy's main screen, then restart the proxy. Every player needs to do this.

### Via IP

The host creates a server in the IP section of the proxy, and the other players connect using the host's IP and port. The default port is 5123 (UDP), it can be changed next to "Create a server". Everyone needs the same version of the proxy.

### Via the command line

```bash
noita_proxy --host steam           # host a Steam lobby
noita_proxy --host 5123            # host an IP server on the given port
noita_proxy --lobby <lobby code>   # connect to a Steam lobby
noita_proxy --lobby <IP>:<port>    # connect to an IP server
```

### "New Game" or "Continue"?

- **New Game**: you're joining a multiplayer run you haven't joined before.
- **Continue**: you're reconnecting to a multiplayer run that you've joined before and that hasn't ended yet.

Start the game with "Start noita" in the proxy. It tells you which one to choose and gets your save ready: a save from a different run is moved to your saves first, so the main menu doesn't offer "Continue", and your save of this run is put back automatically.

When the host creates a lobby, the previous run is continued if it's the current save in Noita, otherwise a new one is started. To continue a different run, load it from your saves first.

### Saves

Open them in the bottom right corner of the proxy's main screen. They are grouped by run. Click a run to see its backups from different times, and load, rename or delete them. You can also rename or delete the whole run.

- Backups are made automatically before the game starts and after it closes. The last 10 of each run are kept. Renamed ones are never removed automatically.
- While playing, a backup is made every 10 minutes by default, and another 10 of these are kept for each run. Load one to continue after dying: the game then asks whether to restore the autosave, choose to restore it. In multiplayer, every player has to load their own backup. The interval and the switch are in the saves window. Backups follow Noita's own autosave (about every 3 minutes), so they can be slightly late.
- To start a new run, click "Clear loaded save": the current save is moved into your saves, and the next lobby you create has a new world. If you are already in a lobby, the host can end the run there instead.
- Loading a save stores the current one first. Close Noita before that.
- Deleting a whole run, or its last backup, also deletes the current save in the game if it's of that run. Close Noita before that.
- The host's backups include the multiplayer world. After loading one, create a lobby again to continue that run.
- Only the run itself is affected, not your unlocks and stats.
- Backups are in the `save_library` folder in the proxy's directory, click "Open folder" to see them. If you move the proxy, move this folder with it.

## Global perks

These perks affect the entire world, so they are shown for every player:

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

## Compatibility with other mods

The community maintains a [mod compatibility spreadsheet](https://docs.google.com/spreadsheets/d/1nMdqzrLCav_diXbNPB9RgxPcCQzDPgXdEv-klKWJyS0) that anyone can add test results to. It covers the official version, so mods may behave differently with this fork.

## Community and feedback

Join QQ group **1137811029** to find players, chat or report problems (mostly in Chinese):

<img width="260" alt="QR code for QQ group 1137811029" src="noita_proxy/assets/qq_group.png" />

- Please report problems in the QQ group or [this repository](https://github.com/craftwyrd/noita_entangled_worlds). Don't report problems with this fork to the official project.
- To build from source, see [contributing.md](contributing.md).

## Thanks

This project builds on the work of the official project. Thanks to:

- [IntQuant](https://github.com/IntQuant), bgkillas and everyone who contributed to the official project. You can [support bgkillas on Liberapay](https://liberapay.com/bgkillas/).
- @EvaisaDev for allowing the use of code from the Noita Arena mod.
- @dextercd for NoitaPatcher.
- @stefnotch for the original installation instructions.
- The creators of the other libraries used in this project.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), like the official project.
