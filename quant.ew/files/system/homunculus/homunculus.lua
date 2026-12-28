local rpc = net.new_rpc_namespace()
local homunculus = {}

-- EntityGetWithTag("lukki") is an engine-wide scan. It used to run once per
-- frame per player, including for players who never took the perk. Lukki perk
-- entities are created/destroyed rarely, so the owning scan is cached per
-- player entity and refreshed periodically; positions are still read every
-- frame off the cached list.
local LUKKI_RESCAN_INTERVAL = 20
local lukki_cache = {}

local function get_lukki(entity)
    local frame = GameGetFrameNum()
    local cached = lukki_cache[entity]
    if cached == nil or frame - cached.frame >= LUKKI_RESCAN_INTERVAL then
        -- Drop entries for players that no longer exist so this can't grow.
        for ent, _ in pairs(lukki_cache) do
            if not EntityGetIsAlive(ent) then
                lukki_cache[ent] = nil
            end
        end
        local found = {}
        for _, child in ipairs(EntityGetWithTag("lukki") or {}) do
            if EntityHasTag(child, "perk_entity") then
                -- EntityGetComponent returns nil (not an empty table) when the
                -- entity has no such component.
                local comps = EntityGetComponent(child, "VariableStorageComponent")
                local var = comps ~= nil and comps[2] or nil
                if var ~= nil and ComponentGetValue2(var, "value_int") == entity then
                    table.insert(found, child)
                end
            end
        end
        cached = { frame = frame, list = found }
        lukki_cache[entity] = cached
    end
    local alive = {}
    for _, child in ipairs(cached.list) do
        if EntityGetIsAlive(child) then
            table.insert(alive, child)
        end
    end
    return alive
end

-- Register a locally-spawned minion in the cache straight away. Without this
-- the receiver below re-derives `#l` from a list that is up to
-- LUKKI_RESCAN_INTERVAL frames stale, so every message that arrives before the
-- next rescan spawns `#lu - #l` minions again.
local function add_lukki(entity, child)
    local cached = lukki_cache[entity]
    if cached ~= nil then
        table.insert(cached.list, child)
    end
end

-- homunculus_init.lua picks one of these at random, so a copy has to be told which one it is.
local HOMUNCULUS_KINDS = {
    { file = "data/entities/projectiles/deck/bullet_slow.xml", frames = 100, distance = 120, sprite = "homunculus_dark" },
    { file = "data/entities/projectiles/deck/bullet.xml", frames = 50, distance = 180, sprite = "homunculus" },
    { file = "data/entities/projectiles/grenade_scavenger.xml", frames = 50, distance = 200, sprite = "homunculus_fire" },
    { file = "data/entities/projectiles/deck/laser.xml", frames = 120, distance = 240, sprite = "homunculus_laser" },
    { file = "data/entities/projectiles/deck/spitter.xml", frames = 20, distance = 150, sprite = "homunculus_heal" },
}

-- Returns nil if it isn't any of the known ones.
local function get_homunculus_kind(entity)
    local ai = EntityGetFirstComponentIncludingDisabled(entity, "AnimalAIComponent")
    if ai == nil then
        return nil
    end
    local file = ComponentGetValue2(ai, "attack_ranged_entity_file")
    for i, kind in ipairs(HOMUNCULUS_KINDS) do
        if kind.file == file then
            return i
        end
    end
end

local function set_homunculus_kind(entity, index)
    local kind = HOMUNCULUS_KINDS[index]
    local ai = EntityGetFirstComponentIncludingDisabled(entity, "AnimalAIComponent")
    if kind == nil or ai == nil then
        return
    end
    ComponentSetValue2(ai, "attack_ranged_entity_file", kind.file)
    ComponentSetValue2(ai, "attack_ranged_frames_between", kind.frames)
    ComponentSetValue2(ai, "attack_ranged_max_distance", kind.distance)
    local sprite = EntityGetFirstComponentIncludingDisabled(entity, "SpriteComponent")
    if sprite ~= nil then
        ComponentSetValue2(sprite, "image_file", "data/enemies_gfx/" .. kind.sprite .. ".xml")
        EntityRefreshSprite(entity, sprite)
    end
end

-- A copy exists for as long as its owner says so. If the game removes it on its own, the next message
-- spawns it again, over and over.
local function spawn_homunculus_copy(x, y)
    local ent = EntityLoad("data/entities/misc/homunculus.xml", x, y)
    util.make_ephemerial(ent)
    -- Kills those that are far from the camera.
    for _, com in ipairs(EntityGetComponentIncludingDisabled(ent, "CameraBoundComponent") or {}) do
        EntityRemoveComponent(ent, com)
    end
    -- Teleports to the local player instead of the owner.
    for _, com in ipairs(EntityGetComponentIncludingDisabled(ent, "LuaComponent") or {}) do
        if ComponentGetValue2(com, "script_source_file") == "data/scripts/animals/homunculus_teleport.lua" then
            EntityRemoveComponent(ent, com)
        end
    end
    local damage_model = EntityGetFirstComponentIncludingDisabled(ent, "DamageModelComponent")
    if damage_model ~= nil then
        ComponentSetValue2(damage_model, "wait_for_kill_flag_on_death", true)
    end
    return ent
end

local function get_entities(entity)
    local homunculy = {}
    local ghost = {}
    for _, child in ipairs(EntityGetAllChildren(entity) or {}) do
        if EntityHasTag(child, "homunculus") then
            table.insert(homunculy, child)
        elseif
            EntityHasTag(child, "angry_ghost")
            or EntityHasTag(child, "hungry_ghost")
            or EntityHasTag(child, "ghostly_ghost")
            or EntityHasTag(child, "death_ghost")
        then
            table.insert(ghost, child)
        end
    end
    return homunculy, get_lukki(entity), ghost
end

-- Sent all the time while there is anything to sync, so a lost message is replaced by the next one.
function rpc.send_positions(ho, lu, gh, f)
    local h, l, g = get_entities(ctx.rpc_player_data.entity)
    if #ho ~= 0 or #h ~= 0 then
        for i, child in ipairs(h) do
            if ho[i] == nil then
                EntityKill(child)
            else
                EntitySetTransform(child, ho[i][1], ho[i][2])
                if ho[i][3] ~= nil and ho[i][3] ~= get_homunculus_kind(child) then
                    set_homunculus_kind(child, ho[i][3])
                end
            end
        end
        for i = 1, #ho - #h do
            local n = spawn_homunculus_copy(ho[#h + i][1], ho[#h + i][2])
            EntityAddChild(ctx.rpc_player_data.entity, n)
        end
    end
    if #lu ~= 0 or #l ~= 0 then
        for i, child in ipairs(l) do
            if lu[i] == nil then
                EntityKill(child)
            else
                util.set_phys_info(child, lu[i][3], ctx.rpc_player_data.fps)
            end
        end
        for i = 1, #lu - #l do
            local n = EntityLoad("data/entities/misc/perks/lukki_minion.xml", lu[#l + i][1], lu[#l + i][2])
            util.set_phys_info(n, lu[#l + i][3], ctx.rpc_player_data.fps)
            EntityAddComponent(n, "VariableStorageComponent", {
                name = "owner_id",
                value_int = ctx.rpc_player_data.entity,
            })
            EntityRemoveComponent(n, EntityGetFirstComponent(n, "LuaComponent"))
            EntityAddTag(n, "perk_entity")
            util.make_ephemerial(n)
            add_lukki(ctx.rpc_player_data.entity, n)
        end
    end
    if #gh ~= 0 then
        for i, child in ipairs(g) do
            if gh[i] == nil then
                EntityKill(child)
            else
                EntitySetTransform(child, gh[i][1], gh[i][2])
                local var
                for _, v in ipairs(EntityGetComponentIncludingDisabled(child, "VariableStorageComponent") or {}) do
                    if ComponentGetValue2(v, "name") == "ew_frame" then
                        var = v
                        break
                    end
                end
                if var == nil then
                    var = EntityAddComponent(child, "VariableStorageComponent")
                    ComponentSetValue2(var, "name", "ew_frame")
                end
                ComponentSetValue2(var, "value_int", f)
                local rnd = EntityGetFirstComponentIncludingDisabled(child, "VariableStorageComponent", "ew_ghost_rnd")
                if rnd ~= nil then
                    ComponentSetValue2(rnd, "value_float", gh[i][3])
                end
            end
        end
    end
end
local had_any = false

local SEND_INTERVAL = 2
local SEND_INTERVAL_NONE_LEFT = 60

function homunculus.on_world_update()
    if GameGetFrameNum() % SEND_INTERVAL ~= 0 then
        return
    end
    local h, l, g = get_entities(ctx.my_player.entity)
    local ho, lu, gh = {}, {}, {}
    for _, child in ipairs(h) do
        local x, y = EntityGetTransform(child)
        table.insert(ho, { x, y, get_homunculus_kind(child) })
    end
    for _, child in ipairs(l) do
        local x, y = EntityGetTransform(child)
        table.insert(lu, { x, y, util.get_phys_info(child) })
    end
    for _, child in ipairs(g) do
        local x, y = EntityGetTransform(child)
        local rnd = EntityGetFirstComponentIncludingDisabled(child, "VariableStorageComponent", "ew_ghost_rnd")
        if rnd ~= nil then
            rnd = ComponentGetValue2(rnd, "value_float")
            table.insert(gh, { x, y, rnd })
        end
    end
    local any = #ho ~= 0 or #lu ~= 0 or #gh ~= 0
    had_any = had_any or any
    -- Keep sending now and then after the last of them is gone, so that others remove theirs too.
    if any or (had_any and GameGetFrameNum() % SEND_INTERVAL_NONE_LEFT == 0) then
        rpc.send_positions(ho, lu, gh, GameGetFrameNum())
    end
end
return homunculus
