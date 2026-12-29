//! Who and where: the places of the journey, the travelling companions and the chapter bosses.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MapKind {
    #[default]
    Village,
    Bamboo,
    Cave,
    MoonEchoCorridor,
    RiverTown,
    RiverReedBed,
    PlagueVillage,
    PlagueShrinePath,
    Capital,
    CapitalMansion,
    MansionMirrorGallery,
    SouthernRoad,
    ThunderDrumPath,
    FinalSanctum,
    DreamWaterway,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Companion {
    Linger,
    SwordSister,
    SpiritWitch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossKind {
    MountainFiend,
    MoonWraith,
    RiverDemon,
    MiasmaRoot,
    MirrorMinister,
    ThunderQilin,
    DreamEclipse,
}
