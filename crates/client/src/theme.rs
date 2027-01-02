//! Terrain pigments, sky gradient and sunlight. Team dyes and interactive blocks stay consistent.
use rift_arena::Arena;
pub struct Theme {
    pub lacquer: bool,
    pub basalt: u32,
    pub stone: u32,
    pub soil: u32,
    pub turf: u32,
    pub tile: u32,
    pub beam: u32,
    pub copper: u32,
    pub plank: u32,
    pub bark: u32,
    pub leaf: u32,
    pub bloom: u32,
    pub lamp: u32,
    pub sky: [u32; 4],
    pub sun: u32,
}
pub fn theme(arena: Arena) -> Theme {
    let [
        basalt,
        stone,
        soil,
        turf,
        tile,
        beam,
        copper,
        plank,
        bark,
        leaf,
        bloom,
        lamp,
        deep,
        low,
        horizon,
        zenith,
        sun,
    ] = match arena {
        Arena::Sunvault => [
            0x412537, 0xa44827, 0xc76d39, 0xeab152, 0xfff2b4, 0x763231, 0xfca527, 0xd78646, 0x6b4934,
            0x09867b, 0xdd522b, 0xfff495, 0x84334c, 0xf08039, 0xffdc90, 0x14568c, 0xffdf9d,
        ],
        Arena::Breakwater => [
            0x71423e, 0x683933, 0x904a3b, 0x57b285, 0xffefc7, 0x261d3c, 0xeea136, 0xc27041, 0x5e2e2c,
            0x1aa38c, 0xd92d41, 0xffe064, 0x152e61, 0xd55775, 0xffa26a, 0x211b5c, 0xffc397,
        ],
        Arena::Crags => [
            0x242836, 0x706051, 0x824735, 0x98bd45, 0xf0c877, 0x542835, 0xdc793c, 0xe49f56, 0x693725,
            0x2f8651, 0xb3cd38, 0xfffa96, 0x0b414d, 0x469983, 0xecffbf, 0x1265a0, 0xfff4bd,
        ],
        Arena::Fjord => [
            0x212656, 0x5572b6, 0x839ce6, 0xe0f7ff, 0xf6faff, 0x2e3261, 0xfc8920, 0x8bb3e1, 0x3d4881,
            0x6ac7ff, 0xc3b8ff, 0x9ee1b3, 0x141853, 0x4063c5, 0x73d3f7, 0x100d40, 0xf1f8f6,
        ],
        Arena::Caldera => [
            0x311f30, 0x813939, 0x572739, 0xc6704f, 0xffe3b3, 0x441a30, 0xc99646, 0xe9a77d, 0x4d2534,
            0x58834c, 0xe03d21, 0xffbb37, 0x941b36, 0xff4b19, 0xff9961, 0x25122f, 0xffaf69,
        ],
        Arena::Spires => [
            0x1b183c, 0x383058, 0x262049, 0x325572, 0x7ec1d2, 0x291743, 0x883abe, 0x465392, 0x96d8de,
            0x1ad1cf, 0xea578a, 0xfff6b4, 0x060622, 0x332466, 0x673c98, 0x03051d, 0xc6baff,
        ],
        Arena::Highlands => [
            0x3a2634, 0x55495e, 0x755469, 0x749675, 0xe7c5bc, 0x92332b, 0xc83928, 0x343346, 0x492531,
            0xe987aa, 0xfdbfd1, 0xffd070, 0x271633, 0x984171, 0xf19ca4, 0x151039, 0xffc2cb,
        ],
        Arena::Summit => [
            0x193b52, 0x7596a6, 0x715863, 0x629f78, 0xb5d0dc, 0x24526b, 0xc8864c, 0x825043, 0x6e5536,
            0x548446, 0xde8a4c, 0xffda6e, 0xb8cdef, 0xf6d8cc, 0xffedc4, 0x194fb2, 0xfff5df,
        ],
    };
    Theme {
        lacquer: arena == Arena::Highlands,
        basalt,
        stone,
        soil,
        turf,
        tile,
        beam,
        copper,
        plank,
        bark,
        leaf,
        bloom,
        lamp,
        sky: [deep, low, horizon, zenith],
        sun,
    }
}
