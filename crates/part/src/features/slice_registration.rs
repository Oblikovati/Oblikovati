// SPDX-License-Identifier: GPL-2.0-only
//! Registration of each Part slice in the catalog, the command line and the keyboard router.
use super::{PartFeatureKind, PartFeatureSlice, tool};
use oblikovati_command_core::{
    BindingError, CommandCatalog, CommandError, CommandRepl, KeyboardRouter,
};
use oblikovati_foundation::UnitsOfMeasure;
use oblikovati_parameters::ParameterSheet;

impl PartFeatureSlice {
    /// Register all 24 Part feature and Datum slices into one [`CommandCatalog`].
    pub fn register_slices(catalog: &mut CommandCatalog) -> Result<(), CommandError> {
        for &kind in PartFeatureKind::ALL {
            catalog.register_slice(&Self::new(kind))?;
        }
        Ok(())
    }

    /// Register interactive tool factories for all Part slices on [`CommandRepl`] using default
    /// units; prefer [`Self::register_tool_factories_with_parameters`] for live documents.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{CommandCatalog, CommandRepl};
    /// let mut repl = CommandRepl::new(CommandCatalog::new());
    /// oblikovati_part::PartFeatureSlice::register_tool_factories(&mut repl);
    /// ```
    pub fn register_tool_factories(repl: &mut CommandRepl) {
        let units = UnitsOfMeasure::default();
        Self::register_tool_factories_with_parameters(repl, move || {
            ParameterSheet::new(units.clone())
        });
    }

    /// Register interactive tool factories resolving live parameters from `parameters_provider`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{CommandCatalog, CommandRepl};
    /// use oblikovati_foundation::UnitsOfMeasure;
    /// use oblikovati_parameters::ParameterSheet;
    /// let mut repl = CommandRepl::new(CommandCatalog::new());
    /// oblikovati_part::PartFeatureSlice::register_tool_factories_with_parameters(&mut repl, || ParameterSheet::new(UnitsOfMeasure::default()));
    /// ```
    pub fn register_tool_factories_with_parameters<F>(
        repl: &mut CommandRepl,
        parameters_provider: F,
    ) where
        F: Fn() -> ParameterSheet + 'static,
    {
        let provider = std::rc::Rc::new(parameters_provider);
        for &kind in PartFeatureKind::ALL {
            tool::register_one_factory(repl, Self::new(kind), std::rc::Rc::clone(&provider));
        }
    }

    /// Register all Part slice bindable keyboard operations into [`KeyboardRouter`].
    pub fn register_bindings(router: &mut KeyboardRouter) -> Result<(), BindingError> {
        for &kind in PartFeatureKind::ALL {
            router.register_slice(&Self::new(kind))?;
        }
        Ok(())
    }
}
