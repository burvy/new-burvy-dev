//! Project list that askama
//! uses to build the website

pub struct Project {
    /// a short name
    pub name: &'static str,
    /// a longer description
    pub desc: &'static str,
    /// destination link
    pub link: &'static str,
    /// background image link
    pub back: &'static str,
    /// github repo link.
    /// Open source: Some("https://...")
    /// Closed source: None
    pub repo: Option<&'static str>,
}

pub const PROJECTS: &[Project] = &[Project {
    name: "StatesMC Website",
    desc: "StatesMC is a Minecraft server featuring fully animated FPS guns!",
    link: "https://statesmc.us/",
    back: "/images/projects/statesmc-banner.webp",
    repo: None,
}];
