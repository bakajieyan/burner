# G3 evidence: commits on feature/repo-gap-closure

Lifecycle status: current implementation

Base: `origin/main` at the time the branch was rebased. The branch was rebased onto `origin/main` before it was pushed, so commit hashes below are the hashes on the pushed branch.

Commits on the branch, oldest first:

| Commit | Header |
| --- | --- |
| `6efb44e` | feat(mcp): add tool annotations and structured results |
| `78723a6` | feat(scripts): add POSIX local installer |
| `e8f51ed` | chore(repo): add issue forms, code of conduct and container packaging |
| `e1a44fa` | docs: add the required docs tree and phase artifacts |
| `cb2cee4` | fix(review): resolve G4 round-1 review findings |
| `6058b8e` | perf(concurrency): add control-plane worker pool, lock backoff, and doc sync |
| `1ae9e22` | perf(mcp): parallelize stdio RPC dispatch and harden state locking |
| `eb7a1cb` | docs(delivery): correct macOS signing claims to match release workflow |
| `3da60eb` | docs(evidence): correct G3 documentation-changes record |
| `6d18878` | docs(command): clarify continuous phase loop and G4 staged-PR hold |
| `512de6e` | docs(evidence): track G3 and G4 evidence records |
| `c803c97` | feat(mcp): add hook stop subcommand for babysitting |
| `f8bed4a` | test(mcp): cover stop hook continuation and holds |
| `2f9f92e` | feat(hooks): register burner stop hook |
| `3dd7408` | build(scripts): install hooks directory on windows |
| `5bce096` | build(scripts): install hooks directory on posix |
| `5107de8` | fix(docker): use rust 1.88 base image for control plane build |
| `ccf2b53` | build(cargo): raise rust-version to 1.88 |
| `b699c59` | docs(readme): document rust 1.88 minimum toolchain |
| `016545f` | docs(contributing): require rust 1.88 or newer |
| `8d468ac` | docs(operations): note rust 1.88 requirement for sha2 |
| `ff79727` | docs(environments): reference rust 1.88 base image |
| `15cc6f0` | docs(product): record rust 1.88 base image in RISK-001 |
| `4ff4908` | docs(architecture): document ContractStatus states and transitions |
| `2b0743b` | docs(readme): describe the stop hook that continues active changes |
| `3fb3ab0` | docs(contributing): list hooks directory in repository layout |
| `96026f3` | docs(architecture): include hooks in plugin asset inventory |
| `831ef7c` | docs(quality): update protocol test count and stop-hook coverage |
| `f7e814d` | docs(rules): clarify external publication excludes branch push and PR |
| `9420428` | docs(skills): restore direct push and PR in Phase 4 |

Every header passes `burner-mcp lint --commit` (`chk-0004`, over `origin/main..HEAD`, 0 nonconforming). The branch name passes `burner-mcp lint --branch`.

Note: the earlier hashes `59db0bd`, `0b1e803`, `cf63d7e` and `91e6e26` were replaced by the rebase onto `origin/main`. The commit headers are unchanged for those four commits.
