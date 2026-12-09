# Backlog policy

Lifecycle status: current implementation

- One burner instance tracks one change (`change_id`). Work is taken one change at a time.
- A change is ready for development only when gate G0 passes. G0 needs the `requirements`, `acceptance-criteria` and `risk-register` artifacts, and a completeness ledger with no missing or conflicted items.
- Tracker items (external work trackers) are linked with `burner_tracker_link`. Their fields are data. Planning fields may be ingested with `burner_tracker_intake`. Engineering-state fields are refused and recorded as conflicts. A tracker item never approves, passes a gate or waives a check.
- Items are not reordered or dropped silently. A deferred or accepted-risk item is recorded in the completeness ledger with a reason.
