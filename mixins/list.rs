fn village_quests_list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    mods.push(crate::game::native_hooks::NativeMod {
        id: "village_quests".into(),
        title: "Village Quests 0.2.0".into(),
        description: "Задания от фермера и кузнеца: присядь и нажми на жителя.".into(),
        keys: vec![],
    });
}
