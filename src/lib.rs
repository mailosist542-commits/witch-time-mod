#![feature(concat_idents, proc_macro_hygiene)]

use smash::{
    app::{lua_bind::*, *},
    lib::lua_const::*,
    lua2cpp::*,
};
use smashline::*;

// Globale Frame-Funktion, die für ALLE Kämpfer ausgeführt wird
unsafe extern "C" fn global_witch_time_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let status_kind = StatusModule::status_kind(boma);

    // Prüft, ob der Charakter gerade den Up-Taunt (Spott nach oben) ausführt
    // Für ALLE Spotts nutze: status_kind == *FIGHTER_STATUS_KIND_APPEAL
    if status_kind == *FIGHTER_STATUS_KIND_APPEAL_HI {
        // Löst Zeitlupe aus:
        // Parameter 1 (fighter): Der Kämpfer, der immun bleibt
        // Parameter 2 (4): Stärke der Verlangsamung (höher = langsamer, z.B. 4 oder 6)
        // Parameter 3 (180): Dauer in Frames (60 Frames = 1 Sekunde -> 180 = 3 Sekunden)
        macros::SLOW_OPPONENT(fighter, 5.0, 240.0);
    }
}

#[skyline::main(name = "taunt_witch_time")]
pub fn main() {
    // Registriert die Funktion für jeden Kämpfer ("fighter") in Smashline 2
    Agent::new("fighter")
        .on_line(Main, global_witch_time_frame)
        .install();
}
