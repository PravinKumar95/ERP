/// Routes accessible when the user is not signed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PublicRoute {
    SignIn,
    SignUp,
}

/// Routes accessible inside the authenticated application shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthenticatedRoute {
    Dashboard,
    Settings,
}

impl AuthenticatedRoute {
    pub fn all() -> &'static [AuthenticatedRoute] {
        &[Self::Dashboard, Self::Settings]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Settings => "Settings",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Dashboard => "▦",
            Self::Settings => "⚙",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Dashboard => "Overview and workspace status",
            Self::Settings => "Manage appearance and system information",
        }
    }
}
