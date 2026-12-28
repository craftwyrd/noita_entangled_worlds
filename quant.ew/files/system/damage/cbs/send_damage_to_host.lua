local adjust_damage = dofile_once("mods/quant.ew/files/system/damage/cbs/adjust_damage.lua").adjust_damage

local function is_synced_and_mine(entity)
    for _, v in ipairs(EntityGetComponentIncludingDisabled(entity, "VariableStorageComponent") or {}) do
        if ComponentGetValue2(v, "name") == "ew_gid_lid" then
            return ComponentGetValue2(v, "value_bool")
        end
    end
    return false
end

-- Called on clients when they get damage and redirects it to the host's hp over the network, ignoring any resists.
function damage_received(damage, message, entity_thats_responsible, is_fatal, projectile_thats_responsible)
    if entity_thats_responsible == GameGetWorldStateEntity() then
        return
    end

    -- Change our health back
    local entity_id = GetUpdatedEntityID()
    local damageModelComponent = EntityGetFirstComponentIncludingDisabled(entity_id, "DamageModelComponent")
    if damageModelComponent ~= nil then
        local health = ComponentGetValue2(damageModelComponent, "hp")
        if health then
            ComponentSetValue2(damageModelComponent, "hp", math.max(health + damage, 0.01))
        end
    end

    local dtypes = GetDamageDetails().damage_types
    damage = adjust_damage(damage, dtypes)

    -- Melee is reported by whoever owns the attacker, everyone else only has a harmless copy of it.
    if dtypes ~= 1 or entity_thats_responsible == 0 or is_synced_and_mine(entity_thats_responsible) then
        -- Damage the host
        CrossCall("ew_ds_damaged", damage, message)
    end
end
