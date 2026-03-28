use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Root {
    C = 0,      // Self / identity
    D = 1,      // Other / you
    E = 2,      // Time / memory
    F = 3,      // Space / place
    G = 4,      // Need / want
    A = 5,      // Action / will
    B = 6,      // Question / unknown
    CSharp = 7, // Collective / we
    Eb = 8,     // Danger / warning
    FSharp = 9, // Joy / celebration
    Ab = 10,    // Loss / grief
    Bb = 11,    // Agreement / truth
}

impl Root {
    pub const ALL: [Root; 12] = [
        Root::C,
        Root::D,
        Root::E,
        Root::F,
        Root::G,
        Root::A,
        Root::B,
        Root::CSharp,
        Root::Eb,
        Root::FSharp,
        Root::Ab,
        Root::Bb,
    ];

    pub fn symbol(&self) -> &'static str {
        match self {
            Root::C => "C",
            Root::D => "D",
            Root::E => "E",
            Root::F => "F",
            Root::G => "G",
            Root::A => "A",
            Root::B => "B",
            Root::CSharp => "C#",
            Root::Eb => "Eb",
            Root::FSharp => "F#",
            Root::Ab => "Ab",
            Root::Bb => "Bb",
        }
    }

    pub fn meaning(&self) -> &str {
        match self {
            Root::C => "Self / identity",
            Root::D => "Other / you",
            Root::E => "Time / memory",
            Root::F => "Space / place",
            Root::G => "Need / want",
            Root::A => "Action / will",
            Root::B => "Question / unknown",
            Root::CSharp => "Collective / we",
            Root::Eb => "Danger / warning",
            Root::FSharp => "Joy / celebration",
            Root::Ab => "Loss / grief",
            Root::Bb => "Agreement / truth",
        }
    }

    pub fn aliases(&self) -> Vec<&'static str> {
        let mut a = vec![self.symbol()];
        match self {
            Root::C => a.extend(["self", "identity", "i"]),
            Root::D => a.extend(["other", "you"]),
            Root::E => a.extend(["time", "memory"]),
            Root::F => a.extend(["space", "place"]),
            Root::G => a.extend(["need", "want"]),
            Root::A => a.extend(["action", "will"]),
            Root::B => a.extend(["question", "unknown"]),
            Root::CSharp => a.extend(["we", "collective", "c#"]),
            Root::Eb => a.extend(["danger", "warning"]),
            Root::FSharp => a.extend(["joy", "celebration", "f#"]),
            Root::Ab => a.extend(["loss", "grief"]),
            Root::Bb => a.extend(["agreement", "truth"]),
        }
        a
    }

    pub fn freq(&self) -> f64 {
        let a = 440.0_f64;
        let b = 1.059463094359_f64;
        let n = match self {
            Root::C => -9.0,
            Root::CSharp => -8.0,
            Root::D => -7.0,
            Root::Eb => -6.0,
            Root::E => -5.0,
            Root::F => -4.0,
            Root::FSharp => -3.0,
            Root::G => -2.0,
            Root::Ab => -1.0,
            Root::A => 0.0,
            Root::Bb => 1.0,
            Root::B => 2.0,
        };
        a * b.powf(n)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Quality {
    Major,
    Minor,
    Major7,
    HalfDiminished,
}

impl Quality {
    pub const ALL: [Quality; 4] = [
        Quality::Major,
        Quality::Minor,
        Quality::Major7,
        Quality::HalfDiminished,
    ];

    pub fn symbol(&self) -> &'static str {
        match self {
            Quality::Major => "△",
            Quality::Minor => "−",
            Quality::Major7 => "△7",
            Quality::HalfDiminished => "ø",
        }
    }

    pub fn alias(&self) -> &'static str {
        self.aliases()[0]
    }

    pub fn aliases(&self) -> Vec<&'static str> {
        match self {
            Quality::Major => vec!["maj", "major", "pos", "positive", "affirming", "△"],
            Quality::Minor => vec!["min", "minor", "neg", "negative", "difficult", "-", "−"],
            Quality::Major7 => vec!["open", "hope", "hopeful", "maj7", "major7", "7", "△7"],
            Quality::HalfDiminished => vec![
                "hd",
                "halfdim",
                "half-dim",
                "uncer",
                "uncertain",
                "incomplete",
                "ø",
            ],
        }
    }

    pub fn meaning(&self) -> &str {
        match self {
            Quality::Major => "positive, affirming",
            Quality::Minor => "negative, difficult",
            Quality::Major7 => "hopeful, open",
            Quality::HalfDiminished => "uncertain, incomplete",
        }
    }

    pub fn ratios(&self) -> Vec<f64> {
        match self {
            Quality::Major => vec![1.0, 1.26, 1.5],
            Quality::Minor => vec![1.0, 1.189, 1.5],
            Quality::Major7 => vec![1.0, 1.26, 1.5, 1.888],
            Quality::HalfDiminished => vec![1.0, 1.189, 1.414, 1.782],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Urgency {
    SlowPulse,
    Medium,
    FastPulse,
    Syncopated,
}

impl Urgency {
    pub const ALL: [Urgency; 4] = [
        Urgency::SlowPulse,
        Urgency::Medium,
        Urgency::FastPulse,
        Urgency::Syncopated,
    ];

    pub fn symbol(&self) -> &'static str {
        match self {
            Urgency::SlowPulse => "●○○",
            Urgency::Medium => "●●○",
            Urgency::FastPulse => "●●●",
            Urgency::Syncopated => "●○●",
        }
    }

    pub fn dots(&self) -> &'static str {
        self.symbol()
    }

    pub fn alias(&self) -> &'static str {
        self.aliases()[0]
    }

    pub fn aliases(&self) -> Vec<&'static str> {
        match self {
            Urgency::SlowPulse => vec!["Past", "slow", "memory", "●○○"],
            Urgency::Medium => vec!["Pres", "present", "med", "medium", "calm", "●●○"],
            Urgency::FastPulse => vec!["Urgent", "fast", "pres-urgent", "●●●"],
            Urgency::Syncopated => vec!["Fut", "future", "sync", "syncopated", "imagined", "●○●"],
        }
    }

    pub fn meaning(&self) -> &'static str {
        match self {
            Urgency::SlowPulse => "past / memory",
            Urgency::Medium => "present, calm",
            Urgency::FastPulse => "present, urgent",
            Urgency::Syncopated => "future / imagined",
        }
    }

    pub fn beats(&self) -> Vec<f64> {
        match self {
            Urgency::SlowPulse => vec![0.0],
            Urgency::Medium => vec![0.0, 0.3],
            Urgency::FastPulse => vec![0.0, 0.18, 0.36],
            Urgency::Syncopated => vec![0.0, 0.4],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Register {
    High,
    MidHigh,
    MidLow,
    Low,
}

impl Register {
    pub const ALL: [Register; 4] = [
        Register::High,
        Register::MidHigh,
        Register::MidLow,
        Register::Low,
    ];

    pub fn symbol(&self) -> &'static str {
        match self {
            Register::High => "◯",
            Register::MidHigh => "◉",
            Register::MidLow => "●",
            Register::Low => "▪",
        }
    }

    pub fn alias(&self) -> &'static str {
        self.aliases()[0]
    }

    pub fn aliases(&self) -> Vec<&'static str> {
        match self {
            Register::High => vec!["Self", "i", "high", "◯"],
            Register::MidHigh => vec!["You", "directed", "midhigh", "◉"],
            Register::MidLow => vec!["We", "shared", "midlow", "●"],
            Register::Low => vec!["World", "collective", "low", "▪"],
        }
    }

    pub fn meaning(&self) -> &'static str {
        match self {
            Register::High => "self (I)",
            Register::MidHigh => "you (directed)",
            Register::MidLow => "we / shared",
            Register::Low => "collective / world",
        }
    }

    pub fn multiplier(&self) -> f64 {
        match self {
            Register::High => 2.0,
            Register::MidHigh => 1.5,
            Register::MidLow => 1.0,
            Register::Low => 0.75,
        }
    }
}
