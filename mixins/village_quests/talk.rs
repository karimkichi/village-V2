fn village_quests_talk(game: &mut crate::game::Game<'_>, state: &crate::game::trading::MerchantState) {
    let profession: &str = &state.session.profession;
    let villager = state.mob.is_some();
    const ID: &str = "village_quests";
    const RANKS: [&str; 4] = ["Новичок", "Помощник", "Мастер", "Легенда"];
    const NEED: [u32; 4] = [16, 64, 256, 1000];
    if !villager || !game.native_on(ID) || !game.keys.contains(&winit::keyboard::KeyCode::ShiftLeft) {
        return;
    }
    let (line, wanted, title, rewards): (&str, &str, &str, [(&str, u32); 4]) = match profession {
        "minecraft:farmer" => ("farm", "minecraft:wheat", "пшеница", [
            ("minecraft:bread", 8),
            ("minecraft:emerald", 8),
            ("minecraft:golden_carrot", 32),
            ("minecraft:diamond", 16),
        ]),
        "minecraft:toolsmith" | "minecraft:weaponsmith" | "minecraft:armorer" => (
            "smith", "minecraft:iron_ingot", "железные слитки", [
                ("minecraft:emerald", 4),
                ("minecraft:iron_pickaxe", 1),
                ("minecraft:diamond", 12),
                ("minecraft:netherite_ingot", 1),
            ],
        ),
        _ => return,
    };
    // Прогресс хранится отдельно для каждого мира: "сдано_заданий принято".
    let key = format!("{line}_{:x}", game.level.seed);
    let saved = game.native_setting(ID, &key).unwrap_or_default();
    let mut parts = saved.split_whitespace().map(|v| v.parse::<u32>().unwrap_or(0));
    let mut done = parts.next().unwrap_or(0);
    let mut have = parts.next().unwrap_or(0);
    let tier = (done as usize).min(3);
    let need = NEED[tier];
    let slot = game.selected;
    let held = game.inventory[slot]
        .as_ref()
        .filter(|s| &*s.item == wanted)
        .map(|s| s.count);
    let Some(count) = held else {
        game.native_chat(&format!(
            "[{}] Задание: {title} {have}/{need}. Возьми их в руку, присядь и нажми на меня.",
            RANKS[tier]
        ));
        return;
    };
    let take = count.min(need.saturating_sub(have));
    if take == count {
        game.inventory[slot] = None;
    } else if let Some(stack) = game.inventory[slot].as_mut() {
        stack.count -= take;
    }
    have += take;
    if have < need {
        game.native_chat(&format!("[Квест] Принято: {have}/{need}."));
    } else {
        done += 1;
        have = 0;
        let (item, amount) = rewards[tier];
        game.mod_give(item, amount, "");
        game.native_chat("[Квест] Задание выполнено! Награда в инвентаре.");
    }
    game.native_set_setting(ID, &key, &format!("{done} {have}"));
}
