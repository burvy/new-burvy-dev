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

pub const PROJECTS: &[Project] = &[
    Project {
        name: "StatesMC Website",
        desc: "StatesMC is a Minecraft server featuring fully animated FPS guns!",
        link: "https://statesmc.us/",
        back: "/images/projects/statesmc-banner.webp",
        repo: None,
    },
    Project {
        name: "Cellular Automata",
        desc: "Game of life. Press SPACE to pause, SCROLL to change speed, LEFT CLICK to spawn and RIGHT CLICK to kill",
        link: "/projects/life/",
        back: "/images/projects/life-banner.webp",
        repo: Some("https://github.com/burvy/life-v2"),
    },
    Project {
        name: "Venture",
        desc: "Singleplayer hand-drawn battle simulator",
        link: "/projects/venture/",
        back: "/images/projects/venture-banner.webp",
        repo: Some("https://github.com/burvy/venture"),
    },
    Project {
        name: "Adventure",
        desc: "My very first bevy game! Try clicking the cash register inside the building! Also click and press ESC a few times until it works",
        link: "/projects/adventure/",
        back: "/images/projects/adventure-banner.webp",
        repo: Some("https://github.com/burvy/adventure"),
    },
    Project {
        name: "Metric Playground",
        desc: "An explorer for curved spaces. 1|2|3: Spaces, F: Fly, Q|E: Vertical Flight, W|A|S|D: Move, R: Return, P: Place",
        link: "/projects/metric-playground/",
        back: "/images/projects/metric-playground-banner.webp",
        repo: Some("https://github.com/burvy/metric-playground"),
    },
];
