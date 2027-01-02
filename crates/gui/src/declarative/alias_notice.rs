// SPDX-License-Identifier: GPL-2.0-only
//! When the status bar shows the typed alias, and when it shows the result of the host.

/// The alias that the user types, until the host tells a new result.
///
/// The typed text stays in the command line after a refusal, thus the line showed the alias in
/// place of the reason (#4429).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct AliasNotice {
    alias: Option<String>,
    /// The text of the host when the user typed the last letter.
    status: Option<String>,
}

impl AliasNotice {
    /// The alias to show now; `None` after a new result, until the user types again.
    /// Example: `notice.follow(Some("8"), request.status.as_deref())`.
    pub(crate) fn follow<'a>(
        &mut self,
        alias: Option<&'a str>,
        status: Option<&str>,
    ) -> Option<&'a str> {
        if self.alias.as_deref() != alias {
            self.alias = alias.map(str::to_owned);
            self.status = status.map(str::to_owned);
        }
        alias.filter(|_| self.status.as_deref() == status)
    }
}
