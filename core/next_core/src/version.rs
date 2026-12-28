pub enum EngineVersion {
    AlphaInitial,
}

impl EngineVersion {
    const fn try_from_raw(v: (u32, u32, u32)) -> Option<Self> {
        match v {
            (0, 0, 1) => Some(EngineVersion::AlphaInitial),
            _ => None
        }
    }
}

impl TryFrom<(u32, u32, u32)> for EngineVersion {
    type Error = (u32, u32, u32);

    fn try_from(value: (u32, u32, u32)) -> Result<Self, Self::Error> {
        Self::try_from_raw(value)
            .ok_or(value)
    }
}

pub const ENGINE_VERSION: EngineVersion = match EngineVersion::try_from_raw((
    parse_engine_version(env!("CARGO_PKG_VERSION_MAJOR")),
    parse_engine_version(env!("CARGO_PKG_VERSION_MINOR")),
    parse_engine_version(env!("CARGO_PKG_VERSION_PATCH")),
)) {
    Some(version) => version,
    None => panic!(
        "Engine Version does not have an associated named engine version. \
        One should be created prior to release.",
    ),
};

const fn parse_engine_version(version_str: &str) -> u32 {
    match u32::from_str_radix(version_str, 10) {
        Ok(version) => version,
        Err(_) => panic!("Engine Version could not be parsed"),
    }
}
