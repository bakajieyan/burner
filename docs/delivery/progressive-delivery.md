# Progressive delivery

Lifecycle status: proposed future architecture

Not in use. Releases reach users through the marketplace branch and GitHub release assets (`docs/delivery/cd-policy.md`), not through staged rollouts.

Proposed if a hosted control plane is run for many users: roll out a new control-plane image to one instance, check the health endpoint and audit verification, then the rest.
