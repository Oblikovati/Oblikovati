// SPDX-License-Identifier: GPL-2.0-only
//! Native OS scroll/key-combo wrappers and AT-SPI widget interaction helpers on [`BddWorld`] (#4301).

use crate::{
    a11y::{A11yNode, find_widget_by_name, query_atspi_widgets},
    world::BddWorld,
};

impl BddWorld {
    /// Scroll the mouse wheel at screen coordinate `(x, y)` by `delta_y` notches via native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _ = world.scroll_at(200, 200, 2);
    /// ```
    pub fn scroll_at(&mut self, x: i16, y: i16, delta_y: i16) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        {
            crate::input::NativeOsInput::x11_scroll(
                &mut self.provenance,
                [x, y],
                i32::from(delta_y),
            )
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (x, y, delta_y);
            Err("scroll_at: native OS scroll is only available on Linux".into())
        }
    }

    /// Press modifier keysyms, tap `keysym`, then release modifiers via native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::{BddWorld, KEYSYM_CONTROL_L};
    /// let mut world = BddWorld::new();
    /// let _ = world.key_combo(&[KEYSYM_CONTROL_L], b'z' as u32);
    /// ```
    pub fn key_combo(&mut self, modifiers: &[u32], keysym: u32) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        {
            crate::input::NativeOsInput::x11_key_combo(&mut self.provenance, modifiers, keysym)
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (modifiers, keysym);
            Err("key_combo: native OS key combo is only available on Linux".into())
        }
    }

    /// Query all accessible UI widgets exposed by the running `oblikovati` process via AT-SPI.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::BddWorld;
    /// let world = BddWorld::new();
    /// let _widgets = world.query_widgets();
    /// ```
    pub fn query_widgets(&self) -> Result<Vec<A11yNode>, String> {
        let pid = self.app()?.pid();
        query_atspi_widgets(pid)
    }

    /// Find the first accessible widget whose label matches `query` (exact first, then substring).
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::BddWorld;
    /// let world = BddWorld::new();
    /// let _node = world.find_widget("OK");
    /// ```
    pub fn find_widget(&self, query: &str) -> Result<A11yNode, String> {
        let nodes = self.query_widgets()?;
        find_widget_by_name(&nodes, query).cloned().ok_or_else(|| {
            format!(
                "accessible widget {query:?}: not found in {} node(s)",
                nodes.len()
            )
        })
    }

    /// Locate accessible widget `query` via AT-SPI and left-click its center via native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _node = world.click_widget("OK");
    /// ```
    pub fn click_widget(&mut self, query: &str) -> Result<A11yNode, String> {
        let node = self.find_widget(query)?;
        let center = widget_center(&node, query)?;
        self.click_at_platform(center)?;
        Ok(node)
    }

    /// Locate accessible widget `query` via AT-SPI and double-click its center via native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _node = world.double_click_widget("Sheet:1");
    /// ```
    pub fn double_click_widget(&mut self, query: &str) -> Result<A11yNode, String> {
        let node = self.find_widget(query)?;
        let center = widget_center(&node, query)?;
        self.double_click_at_platform(center)?;
        Ok(node)
    }

    /// Locate accessible widget `query` via AT-SPI and right-click its center via native OS input.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_bdd::BddWorld;
    /// let mut world = BddWorld::new();
    /// let _node = world.right_click_widget("Sheet:1");
    /// ```
    pub fn right_click_widget(&mut self, query: &str) -> Result<A11yNode, String> {
        let node = self.find_widget(query)?;
        let center = widget_center(&node, query)?;
        self.right_click_at_platform(center)?;
        Ok(node)
    }

    fn click_at_platform(&mut self, pos: [i16; 2]) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        {
            self.click_at(pos)
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = pos;
            Err("click_widget: native OS click is only available on Linux".into())
        }
    }

    fn double_click_at_platform(&mut self, pos: [i16; 2]) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        {
            self.double_click_at(pos)
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = pos;
            Err("double_click_widget: native OS double-click is only available on Linux".into())
        }
    }

    fn right_click_at_platform(&mut self, pos: [i16; 2]) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        {
            self.right_click_at(pos)
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = pos;
            Err("right_click_widget: native OS right-click is only available on Linux".into())
        }
    }
}

pub(crate) fn widget_center(node: &A11yNode, query: &str) -> Result<[i16; 2], String> {
    node.center().ok_or_else(|| {
        format!(
            "accessible widget {query:?} ({:?}): expected positive bounds, got {:?}",
            node.name, node.bounds
        )
    })
}
