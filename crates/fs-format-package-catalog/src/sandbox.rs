//! Pattern: Value Object – the OS sandbox a platform names for third-party `native` code. A CLOSED set: a word outside it makes
//! the profile unreadable, so a typo can never quietly allow third-party native code. Adding a word is a decision of the user,
//! never a side effect of a profile file or of a code change here.

/// The sandbox words: `landlock-seccomp` (Linux), `bubblewrap` (Linux), `app-sandbox` (Apple), `appcontainer` (Windows),
/// `android-isolated` (Android isolated process).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sandbox {
    /// `landlock-seccomp`.
    LandlockSeccomp,
    /// `bubblewrap`.
    Bubblewrap,
    /// `app-sandbox`.
    AppSandbox,
    /// `appcontainer`.
    AppContainer,
    /// `android-isolated`.
    AndroidIsolated,
}

impl Sandbox {
    /// Every sandbox word, in the order the docs list them.
    pub const ALL: [Self; 5] = [
        Self::LandlockSeccomp,
        Self::Bubblewrap,
        Self::AppSandbox,
        Self::AppContainer,
        Self::AndroidIsolated,
    ];

    /// The word as written in a profile.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::LandlockSeccomp => "landlock-seccomp",
            Self::Bubblewrap => "bubblewrap",
            Self::AppSandbox => "app-sandbox",
            Self::AppContainer => "appcontainer",
            Self::AndroidIsolated => "android-isolated",
        }
    }

    /// The sandbox of exactly this word (case counts), `None` for any other text.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|sandbox| sandbox.word() == word)
    }
}
