-- Loaded before a wang spawn fn in its own Lua context. Makes the fn spawn only items,
-- as everything else has already been spawned by another player.
local is_item_path = dofile_once("mods/quant.ew/files/resource/is_item_path.lua")

local old_EntityLoad = EntityLoad
function EntityLoad(path, ...)
    if is_item_path(path) then
        return old_EntityLoad(path, ...)
    end
    return 0
end

local old_EntityLoadCameraBound = EntityLoadCameraBound
function EntityLoadCameraBound(path, ...)
    if is_item_path(path) then
        return old_EntityLoadCameraBound(path, ...)
    end
end

-- Pixel scenes have to be loaded, as many items are only spawned by markers inside of them
-- (wands by wand_altar.png, orbs by orbroom.png, shop items by temple/altar.png).
-- Enemy markers are still deduplicated by wang_hooks, except for the ones in these scenes.
local skip_scenes = {
    ["data/biome_impl/boss_limbs_arena.png"] = true,
    ["data/biome_impl/boss_victoryroom.png"] = true,
}

local old_LoadPixelScene = LoadPixelScene
function LoadPixelScene(materials_filename, ...)
    if not skip_scenes[materials_filename] then
        return old_LoadPixelScene(materials_filename, ...)
    end
end
