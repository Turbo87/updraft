mod ac_4_russia;
mod antares_18;
mod antares_20;
mod antares_23;
mod apis;
mod arcus;
mod as_33;
mod as_34;
mod asg_29;
mod asg_32;
mod ash_25;
mod ash_26;
mod ash_30;
mod ash_31;
mod ask_13;
mod ask_14;
mod ask_16;
mod ask_21;
mod ask_23;
mod astir;
mod asw_15;
mod asw_17;
mod asw_19;
mod asw_20;
mod asw_22;
mod asw_24;
mod asw_27;
mod asw_28;
mod capstan;
mod carat;
mod cirrus;
mod club_libelle;
mod cobra;
mod dg_100;
mod dg_1000;
mod dg_200;
mod dg_300;
mod dg_400;
mod dg_500;
mod dg_600;
mod dg_800;
mod diana;
mod diana_3;
mod dimona;
mod discus;
mod discus_2;
mod duo_discus;
mod eb_28;
mod eb_29;
mod eta;
mod genesis;
mod glasfluegel_304;
mod gp_14_velo;
mod hornet;
mod hph_304_shark;
mod is_28;
mod is_29;
mod jantar_1;
mod jantar_2;
mod jantar_standard;
mod janus;
mod js1;
mod js2;
mod js3;
mod js5;
mod junior;
mod ka_6;
mod ka_8;
mod kestrel;
mod l_13_blanik;
mod l_23_super_blanik;
mod l_33_solo;
mod lak_17;
mod lak_19;
mod lambada;
mod ls_1;
mod ls_10;
mod ls_3;
mod ls_4;
mod ls_6;
mod ls_7;
mod ls_8;
mod mini_lak;
mod mini_nimbus;
mod mistral;
mod mosquito;
mod nimbus_2;
mod nimbus_3;
mod nimbus_3d;
mod nimbus_4;
mod nimbus_4d;
mod orlik;
mod pegase;
mod perkoz;
mod phoebus;
mod phoenix;
mod piccolo;
mod pik_20;
mod pik_30;
mod pilatus_b4;
mod pirat;
mod puchacz;
mod pw_5;
mod quintus;
mod reiher;
mod salto;
mod sf_26;
mod sf_27;
mod sf_34;
mod sgs_1_26;
mod sgs_2_33;
mod silent_2;
mod sinus;
mod speed_astir;
mod standard_cirrus;
mod standard_libelle;
mod stemme_s10;
mod stemme_s12;
mod szd_55;
mod taurus;
mod tst_10_atlas;
mod tst_14_bonus;
mod twin_astir;
mod twin_shark;
mod ventus;
mod ventus_2;
mod ventus_3;
mod versvs;
mod vso_10;

use crate::Family;

/// All families with built-in presets.
pub const FAMILIES: &[Family] = &[
    ac_4_russia::FAMILY,
    antares_18::FAMILY,
    antares_20::FAMILY,
    antares_23::FAMILY,
    apis::FAMILY,
    arcus::FAMILY,
    as_33::FAMILY,
    as_34::FAMILY,
    asg_29::FAMILY,
    asg_32::FAMILY,
    ash_25::FAMILY,
    ash_26::FAMILY,
    ash_30::FAMILY,
    ash_31::FAMILY,
    ask_13::FAMILY,
    ask_14::FAMILY,
    ask_16::FAMILY,
    ask_21::FAMILY,
    ask_23::FAMILY,
    astir::FAMILY,
    asw_15::FAMILY,
    asw_17::FAMILY,
    asw_19::FAMILY,
    asw_20::FAMILY,
    asw_22::FAMILY,
    asw_24::FAMILY,
    asw_27::FAMILY,
    asw_28::FAMILY,
    capstan::FAMILY,
    carat::FAMILY,
    cirrus::FAMILY,
    club_libelle::FAMILY,
    cobra::FAMILY,
    dg_100::FAMILY,
    dg_1000::FAMILY,
    dg_200::FAMILY,
    dg_300::FAMILY,
    dg_400::FAMILY,
    dg_500::FAMILY,
    dg_600::FAMILY,
    dg_800::FAMILY,
    diana::FAMILY,
    diana_3::FAMILY,
    dimona::FAMILY,
    discus::FAMILY,
    discus_2::FAMILY,
    duo_discus::FAMILY,
    eb_28::FAMILY,
    eb_29::FAMILY,
    eta::FAMILY,
    genesis::FAMILY,
    glasfluegel_304::FAMILY,
    gp_14_velo::FAMILY,
    hornet::FAMILY,
    hph_304_shark::FAMILY,
    is_28::FAMILY,
    is_29::FAMILY,
    jantar_1::FAMILY,
    jantar_2::FAMILY,
    jantar_standard::FAMILY,
    janus::FAMILY,
    js1::FAMILY,
    js2::FAMILY,
    js3::FAMILY,
    js5::FAMILY,
    junior::FAMILY,
    ka_6::FAMILY,
    ka_8::FAMILY,
    kestrel::FAMILY,
    l_13_blanik::FAMILY,
    l_23_super_blanik::FAMILY,
    l_33_solo::FAMILY,
    lak_17::FAMILY,
    lak_19::FAMILY,
    lambada::FAMILY,
    ls_1::FAMILY,
    ls_10::FAMILY,
    ls_3::FAMILY,
    ls_4::FAMILY,
    ls_6::FAMILY,
    ls_7::FAMILY,
    ls_8::FAMILY,
    mini_lak::FAMILY,
    mini_nimbus::FAMILY,
    mistral::FAMILY,
    mosquito::FAMILY,
    nimbus_2::FAMILY,
    nimbus_3::FAMILY,
    nimbus_3d::FAMILY,
    nimbus_4::FAMILY,
    nimbus_4d::FAMILY,
    orlik::FAMILY,
    pegase::FAMILY,
    perkoz::FAMILY,
    phoebus::FAMILY,
    phoenix::FAMILY,
    piccolo::FAMILY,
    pik_20::FAMILY,
    pik_30::FAMILY,
    pilatus_b4::FAMILY,
    pirat::FAMILY,
    puchacz::FAMILY,
    pw_5::FAMILY,
    quintus::FAMILY,
    reiher::FAMILY,
    salto::FAMILY,
    sf_26::FAMILY,
    sf_27::FAMILY,
    sf_34::FAMILY,
    sgs_1_26::FAMILY,
    sgs_2_33::FAMILY,
    silent_2::FAMILY,
    sinus::FAMILY,
    speed_astir::FAMILY,
    standard_cirrus::FAMILY,
    standard_libelle::FAMILY,
    stemme_s10::FAMILY,
    stemme_s12::FAMILY,
    szd_55::FAMILY,
    taurus::FAMILY,
    tst_10_atlas::FAMILY,
    tst_14_bonus::FAMILY,
    twin_astir::FAMILY,
    twin_shark::FAMILY,
    ventus::FAMILY,
    ventus_2::FAMILY,
    ventus_3::FAMILY,
    versvs::FAMILY,
    vso_10::FAMILY,
];
