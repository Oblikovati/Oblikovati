// SPDX-License-Identifier: GPL-2.0-only
//! Shared macro for `DesktopOwner` impl blocks.

macro_rules! impl_desktop_owner {
    ($($item:item)*) => {
        impl<
            O: oblikovati_session::TransactionObserver,
            W: oblikovati_session::workspace::WorkspaceObserver,
            F: oblikovati_persistence::file_access::DocumentFiles,
            G: oblikovati_model::identity::GuidSource,
            R: oblikovati_automation::DocumentObserverFactory<Observer = O>
                + crate::HeadInvalidation,
            S: oblikovati_automation::dispatch::DispatchWakeup,
        > crate::owner::DesktopOwner<O, W, F, G, R, S>
        {
            $($item)*
        }
    };
}
