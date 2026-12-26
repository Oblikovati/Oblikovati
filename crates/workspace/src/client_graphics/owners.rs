// SPDX-License-Identifier: GPL-2.0-only
//! Who made the graphics of the session. The contract gives a name to a group and not to its
//! maker, thus the host that carries the calls keeps the maker and removes what it leaves (#4389).

use super::store::GroupOwner;
use oblikovati_api::wire::{
    METHOD_CLIENT_GRAPHICS_SET, METHOD_CLIENT_GRAPHICS_SET_LEGEND,
    METHOD_INTERACTION_GRAPHICS_UPDATE,
};
use serde_json::Value;
use std::collections::BTreeMap;

/// One name that a client can fill with graphics. The name is the same in all documents.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum GraphicsItem {
    Group(GroupOwner),
    Legend(String),
}

impl GraphicsItem {
    fn shown_by(method: &str, request: &Value) -> Option<Self> {
        let text = |value: &Value| value.as_str().map(str::to_owned);
        match method {
            METHOD_CLIENT_GRAPHICS_SET => text(&request["clientId"])
                .map(GroupOwner::Client)
                .map(Self::Group),
            METHOD_INTERACTION_GRAPHICS_UPDATE => text(&request["lane"])
                .map(GroupOwner::Interaction)
                .map(Self::Group),
            METHOD_CLIENT_GRAPHICS_SET_LEGEND => text(&request["legend"]["id"]).map(Self::Legend),
            _ => None,
        }
    }
}

/// The maker `K` of each group and legend. The last maker of a name owns it, thus the end of an
/// older maker does not remove the graphics of a newer one.
#[derive(Debug, Eq, PartialEq)]
pub struct GraphicsOwners<K>(BTreeMap<GraphicsItem, K>);

impl<K> Default for GraphicsOwners<K> {
    fn default() -> Self {
        Self(BTreeMap::new())
    }
}

impl<K: PartialEq> GraphicsOwners<K> {
    /// True when no client has graphics here.
    ///
    /// # Example
    /// ```
    /// assert!(oblikovati_workspace::GraphicsOwners::<u64>::default().is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Add the entries of `other`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::GraphicsOwners;
    /// let mut left = GraphicsOwners::<u64>::default();
    /// left.extend(GraphicsOwners::default());
    /// assert!(left.is_empty());
    /// ```
    pub fn extend(&mut self, other: Self) {
        self.0.extend(other.0);
    }

    pub(super) fn items(&self) -> impl Iterator<Item = &GraphicsItem> {
        self.0.keys()
    }

    /// Remember that `owner` made what an accepted call shows. Other methods change nothing.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::GraphicsOwners;
    /// let mut owners = GraphicsOwners::default();
    /// owners.note(7, "clientGraphics.set", &serde_json::json!({"clientId": "fea"}));
    /// assert!(!owners.take(&[7]).is_empty());
    /// ```
    pub fn note(&mut self, owner: K, method: &str, request: &Value) {
        if let Some(item) = GraphicsItem::shown_by(method, request) {
            self.0.insert(item, owner);
        }
    }

    /// Take out the graphics of `owners`, because these clients are gone. The result is for
    /// [`crate::Workspace::forget_client_graphics`].
    ///
    /// # Example
    /// ```
    /// let mut owners = oblikovati_workspace::GraphicsOwners::<u64>::default();
    /// assert!(owners.take(&[7]).is_empty());
    /// ```
    pub fn take(&mut self, owners: &[K]) -> Self {
        let all = std::mem::take(&mut self.0).into_iter();
        let (gone, kept): (BTreeMap<_, _>, BTreeMap<_, _>) =
            all.partition(|(_, owner)| owners.contains(owner));
        self.0 = kept;
        Self(gone)
    }
}
