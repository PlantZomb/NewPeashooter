use super::*;

// Neutral Special
unsafe extern "C" fn game_specialn(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 4.0);
    if macros::is_excute(agent) {
        shoot_pea(agent);
    }
    frame(agent.lua_state_agent, 14.0);
    if macros::is_excute(agent) {
        macros::FT_MOTION_RATE(agent, 0.5);
    }
}

unsafe extern "C" fn effect_specialn(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 3.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("snout_center"), 0, 0, 0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
        macros::LAST_EFFECT_SET_COLOR(agent, 0.35, 1.0, 0.25);
    }
    frame(agent.lua_state_agent, 4.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_muzzleflash"), Hash40::new("top"), 0, 10.5, 5.0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
        macros::LAST_EFFECT_SET_COLOR(agent, 0.35, 1.0, 0.25);
        macros::EFFECT_FOLLOW(agent, Hash40::new("sys_attack_line_b"), Hash40::new("top"), 0, 10.5, 4.5, 0, 0, 0, 0.8, true);
        macros::LAST_EFFECT_SET_COLOR(agent, 0.35, 1.0, 0.25);
        macros::FOOT_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, -4.0, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, false);
    }
}

// The Pea
const Pea_Speed: f32 = 2.3;

// Down Special's Shots
const Down_Special_Shots: [&str; 45] = ["shot_pea", "shot_snow", "shot_needle", "shot_butter", "shot_bean",
    "shot_star0", "shot_star1", "shot_star2", "shot_star3", "shot_star4", "shot_star5", "shot_star6", "shot_star7",
    "shot_kernel0", "shot_kernel1", "shot_kernel2", "shot_kernel3", "shot_kernel4", "shot_kernel5", "shot_kernel6", "shot_kernel7",
    "shot_kernel8", "shot_kernel9", "shot_kernel10", "shot_kernel11", "shot_kernel12", "shot_kernel13", "shot_kernel14", "shot_kernel15",
    "shot_ball0", "shot_ball1", "shot_ball2", "shot_ball3", "shot_ball4", "shot_ball5", "shot_ball6", "shot_ball7",
    "shot_ball8", "shot_ball9", "shot_ball10", "shot_ball11", "shot_ball12", "shot_ball13", "shot_ball14", "shot_ball15"];
pub unsafe fn shoot_pea(agent: &mut L2CAgentBase) {
    if ArticleModule::is_generatable(agent.module_accessor, *FIGHTER_MARIO_GENERATE_ARTICLE_FIREBALL) {
        ArticleModule::generate_article(agent.module_accessor, *FIGHTER_MARIO_GENERATE_ARTICLE_FIREBALL, false, -1);
    }
}
unsafe extern "C" fn pea_flight(pea: &mut L2CWeaponCommon) {
    let peashooter = shooter_of(pea.module_accessor);
    let life = WorkModule::get_int(pea.module_accessor, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    let just_shot = life >= WorkModule::get_int(pea.module_accessor, *WEAPON_INSTANCE_WORK_ID_INT_INIT_LIFE) - 1;

    // Fired
    if just_shot {
        for shot in Down_Special_Shots {
            ModelModule::set_mesh_visibility(pea.module_accessor, Hash40::new(shot), false);
        }
        ModelModule::set_mesh_visibility(pea.module_accessor, Hash40::new("bfnpea"), true);

        let mut snout = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
        ModelModule::joint_global_position(peashooter, Hash40::new("snout_center"), &mut snout, true);
        snout.z = 0.0;
        PostureModule::set_pos(pea.module_accessor, &snout);
        PostureModule::set_lr(pea.module_accessor, PostureModule::lr(peashooter));
        PostureModule::update_rot_y_lr(pea.module_accessor);
    }
    // Pea Lifetime
    if life <= 1 {
        AttackModule::clear_all(pea.module_accessor);
        let agent = &mut *(pea as *mut L2CWeaponCommon as *mut L2CAgentBase);
        smash_script::notify_event_msc_cmd!(agent, Hash40::new_raw(0x199c462b5d));
        return;
    }
    WorkModule::set_int(pea.module_accessor, life - 1, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    KineticModule::clear_speed_all(pea.module_accessor);
    PostureModule::add_pos(pea.module_accessor, &Vector3f { x: Pea_Speed * PostureModule::lr(pea.module_accessor), y: 0.0, z: 0.0 });
}
// Pea Hitbox
unsafe extern "C" fn game_pea(agent: &mut L2CAgentBase) {
    let peashooter = shooter_of(agent.module_accessor);
    if macros::is_excute(agent) {
        if StatusModule::status_kind(peashooter) == *FIGHTER_STATUS_KIND_ATTACK_S4 {
            smashes::fsmash_pea(agent);
        } else {
            // Neutral Pea
            macros::ATTACK(agent, 0, 0, Hash40::new("rot"), 1.4, 361, 33, 0, 20, 3.1, 0.0, 0.0, 0.0, None, None, None, 0.8, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_SPEED, false, -1.0, 0.0, 0, true, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_OBJECT);
        }
    }
}

// Pea Effect
unsafe extern "C" fn effect_pea(agent: &mut L2CAgentBase) {
    loop {
        if macros::is_excute(agent) {
            macros::EFFECT_FOLLOW(agent, Hash40::new("sys_vector"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.6, true);
            macros::LAST_EFFECT_SET_COLOR(agent, 0.1, 1.0, 0.0);
        }
        wait(agent.lua_state_agent, 5.0);
    }
}

unsafe fn shooter_of(pea: *mut BattleObjectModuleAccessor) -> *mut BattleObjectModuleAccessor {
    sv_battle_object::module_accessor(WorkModule::get_int(pea, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32)
}

// no sound
unsafe extern "C" fn quiet(_agent: &mut L2CAgentBase) {}

pub fn install(agent: &mut Agent) {
    agent.acmd("game_specialn", game_specialn, Low);
    agent.acmd("game_specialairn", game_specialn, Low);
    agent.acmd("effect_specialn", effect_specialn, Low);
    agent.acmd("effect_specialairn", effect_specialn, Low);

    // Pea
    Agent::new("mario_fireball")
        .set_costume(costumes())
        .on_line(Main, pea_flight)
        .acmd("game_regular", game_pea, Low)
        .acmd("effect_regular", effect_pea, Low)
        .acmd("sound_regular", quiet, Low)
        .install();
}
