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

function LoadPixelScene(...) end
function LoadBackgroundSprite(...) end
