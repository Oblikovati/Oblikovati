// SPDX-License-Identifier: GPL-2.0-only

use super::*;

impl<Id: Copy + Ord + Debug> ParameterCollection<Id> {
    /// Restore observed link failure without treating saved values as current source values.
    /// Example: `parameters.restore_derived_failure(table, None)?` for an unavailable source.
    pub fn restore_derived_failure(
        &mut self,
        id: i64,
        missing: Option<&[String]>,
    ) -> Result<(), ParameterError<Id>> {
        let table = self.require_derived_table(id)?.clone();
        let selected = missing.unwrap_or(&table.linked);
        let unique = validate_failure_selection(id, &table, missing, selected)?;
        let mut candidate = self.clone();
        for name in selected {
            candidate.refresh_derived_link(&table, name, None)?;
        }
        candidate.set_derived_failure_health(id, &table, missing, &unique);
        *self = candidate;
        Ok(())
    }

    fn set_derived_failure_health(
        &mut self,
        id: i64,
        table: &DerivedTable<Id>,
        missing: Option<&[String]>,
        unique: &BTreeSet<&String>,
    ) {
        let health = if missing.is_none() {
            DerivedTableHealth::Unavailable
        } else {
            let names = table.linked.iter().filter(|n| unique.contains(n));
            DerivedTableHealth::Missing(names.cloned().collect())
        };
        let entry = self.derived_tables.iter_mut().find(|t| t.id == id);
        entry.expect("validated table").health = health;
    }
}

fn validate_failure_selection<'a, Id>(
    id: i64,
    table: &DerivedTable<Id>,
    missing: Option<&[String]>,
    selected: &'a [String],
) -> Result<BTreeSet<&'a String>, ParameterError<Id>> {
    let unique: BTreeSet<_> = selected.iter().collect();
    if (missing.is_some() && selected.is_empty())
        || unique.len() != selected.len()
        || selected.iter().any(|name| !table.linked.contains(name))
    {
        return Err(table_error(
            id,
            format!("{selected:?}"),
            "unique selected source names for a nonempty missing subset",
        ));
    }
    Ok(unique)
}
