-- Tells items apart from enemies, props, etc. by entity filename.
-- Also used outside of the mod's Lua context, so it can't rely on mod globals.

-- These are in the items folder, but are actually enemies or traps.
local not_items = {
    ["data/entities/items/pickup/potion_mimic.xml"] = true,
    ["data/entities/items/pickup/chest_leggy.xml"] = true,
    ["data/entities/items/mine.xml"] = true,
}

return function(path)
    if path == nil or not_items[path] then
        return false
    end
    -- Not anchored to data/, so that items from other mods work too.
    return string.find(path, "/entities/items/", 1, true) ~= nil
        or string.find(path, "/entities/buildings/chest_", 1, true) ~= nil
end
