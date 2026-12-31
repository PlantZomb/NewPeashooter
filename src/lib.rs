#![allow(non_upper_case_globals)]
mod normals;
mod aerials;
mod smashes;
mod specials;

// shared imports: the move files get these from `use super::*;` (don't delete!)
use smash::app::{lua_bind::*, sv_animcmd::{frame, wait}, sv_battle_object, BattleObjectModuleAccessor};
use smash::lib::lua_const::*;
use smash::lua2cpp::{L2CAgentBase, L2CWeaponCommon};
use smash::phx::{Hash40, Vector3f};
use smash_script::{macros, lua_args};
use smashline::{Agent, Main, Priority::*};

// Peashooter's costume slots on Mario 
// (c65, plus the alts c82-c89)
fn costumes() -> Vec<usize> {
    let mut slots = vec![65];
    slots.extend(82..=89);
    slots
}

#[skyline::main(name = "new_peashooter")]
pub fn main() {
    let mut agent = smashline::Agent::new("mario");
    agent.set_costume(costumes());
    normals::install(&mut agent);
    aerials::install(&mut agent);
    smashes::install(&mut agent);
    specials::install(&mut agent);
    agent.install();
}
