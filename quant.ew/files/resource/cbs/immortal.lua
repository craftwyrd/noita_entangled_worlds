function damage_about_to_be_received(damage, x, y, entity_thats_responsible, critical_hit_chance)
    local dtypes = GetDamageDetails().damage_types
    -- Has to get through to damage_received, which forwards it to the actual player.
    if dtypes == 1 and entity_thats_responsible ~= GameGetWorldStateEntity() then
        return damage, 0
    end

    if entity_thats_responsible ~= GameGetWorldStateEntity() then
        return 2 ^ -38, 0
    end

    if damage < 0 then
        return -2 ^ -38, 0
    end

    return damage, 0
end
