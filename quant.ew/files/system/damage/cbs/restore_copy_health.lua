-- Damage to a copy of another player only matters to that player, the copy must not die from it.
function damage_received(damage, message, entity_thats_responsible, is_fatal, projectile_thats_responsible)
    if entity_thats_responsible == GameGetWorldStateEntity() then
        return
    end
    local damage_model = EntityGetFirstComponentIncludingDisabled(GetUpdatedEntityID(), "DamageModelComponent")
    if damage_model ~= nil then
        ComponentSetValue2(damage_model, "hp", ComponentGetValue2(damage_model, "hp") + damage)
    end
end
