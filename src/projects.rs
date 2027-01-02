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
        name: "Statestagram",
        desc: "Social media, for StatesMC",
        link: "https://statesmc.us/news",
        back: "/images/projects/statesmc-news-banner.webp",
        repo: None,
    },
    Project {
        name: "StatesMC Map",
        desc: "A map of StatesMC, I have to have 3 things because the server is so much of my projects",
        link: "https://statesmc.us/map",
        back: "/images/projects/statesmc-map-banner.webp",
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
        desc: "My very first bevy game! Try clicking the cash register inside the building!",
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
    Project {
        name: "Sandbags",
        desc: "An abandoned multiplayer shooter game",
        link: "/projects/sandbags/",
        back: "/images/projects/sandbags-banner.webp",
        repo: None,
    },
    Project {
        name: "Amity",
        desc: "An abandoned multiplayer building game",
        link: "/projects/amity/",
        back: "/images/projects/amity-banner.webp",
        repo: Some("https://github.com/burvy/amity"),
    },
    Project {
        name: "Primer",
        desc: "An abandoned educational software",
        link: "/projects/primer/",
        back: "/images/projects/primer-banner.webp",
        repo: Some("https://github.com/burvy/primer"),
    },
    Project {
        name: "C++ Shooter",
        desc: "My very first shooter game literally ever!",
        link: "https://burvy.itch.io/game",
        back: "/images/projects/cpp-fps-banner.webp",
        repo: None,
    },
    Project {
        name: "Floret",
        desc: "Multiplayer game prototype meant for phones",
        link: "/projects/floret/",
        back: "/images/projects/floret-banner.webp",
        repo: Some("https://github.com/burvy/floret"),
    },
];
