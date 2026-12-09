# Infrastructure as code

Lifecycle status: current implementation

The only infrastructure definitions in this repository are:

- `Dockerfile`: builds `burner-control-plane` from a Rust 1.88 base image and runs it as a non-root user.
- `docker-compose.yml`: runs the image, publishes port 8787 on `127.0.0.1` only, and takes secrets from the host environment.

No Terraform, Kubernetes or cloud templates are in use. Image build and compose config are not yet verified (`docs/quality/verification-plan.md`, VP-006).
