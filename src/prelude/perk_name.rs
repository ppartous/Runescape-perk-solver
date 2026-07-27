use strum::{Display, EnumIter};
use strum_macros::{EnumCount, EnumString, IntoStaticStr, VariantNames};

#[derive(
    Debug,
    Display,
    Default,
    PartialEq,
    Eq,
    Clone,
    Copy,
    PartialOrd,
    Ord,
    Hash,
    EnumCount,
    EnumIter,
    VariantNames,
    EnumString,
    IntoStaticStr,
)]
#[strum(serialize_all = "title_case", ascii_case_insensitive, use_phf)]
pub enum PerkName {
    #[default]
    Empty,
    Absorbative,
    Aftershock,
    Biting,
    Brassican,
    Breakdown,
    BriefRespite,
    Bulwark,
    Careless,
    Caroming,
    Charitable,
    ClearHeaded,
    Crackling,
    CrystalShield,
    DemonSlayer,
    Devoted,
    DragonSlayer,
    Efficient,
    Energising,
    EnhancedDevoted,
    EnhancedEfficient,
    Enlightened,
    Equilibrium,
    Eruptive,
    Explosive,
    Fatiguing,
    Flanking,
    Fortune,
    Furnace,
    Genocidal,
    GlowWorm,
    Hallucinogenic,
    Hasty,
    Hoarding,
    Honed,
    Impatient,
    ImpSouled,
    Invigorating,
    Looting,
    Lucky,
    Lunging,
    Mobile,
    Mysterious,
    Naturalist,
    Oblivious,
    PlantedFeet,
    Polishing,
    Precise,
    Preparation,
    Preservationist,
    Prosper,
    Pyromaniac,
    Rapid,
    Refined,
    Reflexes,
    Relentless,
    Ruthless,
    Scavenging,
    Scraps,
    ShieldBashing,
    Spendthrift,
    Talking,
    Taunting,
    Tinker,
    #[strum(
        serialize = "Trophy-taker's",
        serialize = "Trophy-taker",
        serialize = "Trophy taker"
    )]
    TrophyTaker,
    Turtling,
    Ultimatums,
    UndeadSlayer,
    Venomblood,
    WildRunes,
    Wise,
}

impl PerkName {
    pub const A: PerkName = PerkName::Absorbative;
    pub const B: PerkName = PerkName::Biting;
    pub const C: PerkName = PerkName::Caroming;
    pub const D: PerkName = PerkName::Devoted;
    pub const E: PerkName = PerkName::Efficient;
    pub const F: PerkName = PerkName::Fatiguing;
    pub const G: PerkName = PerkName::Genocidal;
    pub const H: PerkName = PerkName::Hallucinogenic;
    pub const I: PerkName = PerkName::Impatient;
    pub const J: PerkName = PerkName::ImpSouled;
    pub const L: PerkName = PerkName::Looting;
}

impl From<PerkName> for usize {
    fn from(value: PerkName) -> Self {
        value as usize
    }
}
