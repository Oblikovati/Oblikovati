# Dimension owner import draft

The synthetic Go fixture is a schema-2 part with explicit `parameterName`
fields on two sketch dimensions. The names are assigned as test inputs; the
legacy file alone does not establish those identities.

The isolated Rust importer preflights all named dimensions against the original
parameter table. Each must identify a distinct model parameter with the same
expression and a resolved length. It refuses mixed named and unnamed rows and
invalid names. An absent name retains the existing legacy behavior. Tests also
check native recipe save and reopen with the named owners.

This is not a production migration or a verified BDD receipt. Go's writer is
still disabled. Go supports dimension kinds and unresolved states that the
current Rust legacy importer does not. Both hosts need a shared compatibility
policy and cross-host save/reopen tests before enabling the field. The legacy
unnamed case still cannot establish which existing parameter belongs to a
dimension; its existing allocation behavior remains unchanged.
