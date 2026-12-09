# Changelog

## [0.0.3](https://github.com/bakajieyan/burner/compare/v0.0.2...v0.0.3) (2026-12-09)


### Features

* **hooks:** register burner stop hook ([2f9f92e](https://github.com/bakajieyan/burner/commit/2f9f92e46656fd7083668bf539454fdbfc68a28f))
* **mcp:** add hook stop subcommand for babysitting ([c803c97](https://github.com/bakajieyan/burner/commit/c803c9748c5ae1cd808c26cf565bd91ef9250d81))
* **mcp:** add tool annotations and structured results ([6efb44e](https://github.com/bakajieyan/burner/commit/6efb44e6785814de1a84d211d2728c36186df35a))
* **scripts:** add POSIX local installer ([78723a6](https://github.com/bakajieyan/burner/commit/78723a6457dd4c3ec1b5d320870aeee5035ffc5d))


### Bug Fixes

* **docker:** use rust 1.88 base image for control plane build ([5107de8](https://github.com/bakajieyan/burner/commit/5107de87be7e6d23c5067c012c82dc2c0d138183))
* **review:** resolve G4 round-1 review findings ([cb2cee4](https://github.com/bakajieyan/burner/commit/cb2cee4b3251947646a07c79e965aa7f2bdda3a0))


### Performance

* **concurrency:** add control-plane worker pool, lock backoff, and doc sync ([6058b8e](https://github.com/bakajieyan/burner/commit/6058b8e2aa5c344890e8e03b617554a23dd989ea))
* **mcp:** parallelize stdio RPC dispatch and harden state locking ([1ae9e22](https://github.com/bakajieyan/burner/commit/1ae9e2245fc40db7d4ed7f66da246c1efbb2a95e))


### Documentation

* add the required docs tree and phase artifacts ([e1a44fa](https://github.com/bakajieyan/burner/commit/e1a44fae62b844a8ce9458141ee42f177841f49d))
* **architecture:** document ContractStatus states and transitions ([4ff4908](https://github.com/bakajieyan/burner/commit/4ff49080dd53c7d38b3803a94bf9bbc7cefd6249))
* **architecture:** include hooks in plugin asset inventory ([96026f3](https://github.com/bakajieyan/burner/commit/96026f364317e2496e2cd5c927da2f297a791a1a))
* **command:** clarify continuous phase loop and G4 staged-PR hold ([6d18878](https://github.com/bakajieyan/burner/commit/6d1887804ca741c55f72fdb04492e4f5956367bb))
* **contributing:** list hooks directory in repository layout ([3fb3ab0](https://github.com/bakajieyan/burner/commit/3fb3ab060444b24b7121f56d7d7e8dbc3707f0be))
* **contributing:** require rust 1.88 or newer ([016545f](https://github.com/bakajieyan/burner/commit/016545fda67739f5277cd5e1302376ac31b84a51))
* **delivery:** correct macOS signing claims to match release workflow ([eb7a1cb](https://github.com/bakajieyan/burner/commit/eb7a1cb221e493695c02cb297b7eae2a8fd26ff3))
* **environments:** reference rust 1.88 base image ([ff79727](https://github.com/bakajieyan/burner/commit/ff79727a12a2ad87bf43333cadc6154be7d2af11))
* **evidence:** correct G3 documentation-changes record ([3da60eb](https://github.com/bakajieyan/burner/commit/3da60eb48c56e5d6ee0bf12293364c1b79b0dc35))
* **evidence:** record G5 targeted mutation report ([4f25756](https://github.com/bakajieyan/burner/commit/4f25756508a1a00a896dfcb90a68678a26fb4067))
* **evidence:** record G5 workspace test report ([826a789](https://github.com/bakajieyan/burner/commit/826a7892b073b6aa87e4b4d19bdde74d14fd24c3))
* **evidence:** record G6 formal validation report ([e90c60b](https://github.com/bakajieyan/burner/commit/e90c60b91913974afd174820c2366a6a23d4b731))
* **evidence:** record G6 security and CodeQL report ([922c33c](https://github.com/bakajieyan/burner/commit/922c33c18a7ac6878d4b1229133825dd430328bc))
* **evidence:** record G6 validation evidence ([1fe9863](https://github.com/bakajieyan/burner/commit/1fe9863499f370d7c93f426ec83acc0f621e290c))
* **evidence:** record G7 main regression report ([bd8173b](https://github.com/bakajieyan/burner/commit/bd8173bdf4a53019d5f0ae92bcabe3fa19bef09d))
* **evidence:** record G7 release build record ([9f1b9c8](https://github.com/bakajieyan/burner/commit/9f1b9c8f35b0ff50320513f07468acea2f788afc))
* **evidence:** record POSIX shell syntax check in G3 source-and-tests ([ee0368c](https://github.com/bakajieyan/burner/commit/ee0368c7e4fc3f52f52c15ef2451c3939d8c7f88))
* **evidence:** record PR [#19](https://github.com/bakajieyan/burner/issues/19) metadata for G4 ([6c3520a](https://github.com/bakajieyan/burner/commit/6c3520a5ad35f966ad2b222332b1d61896da781a))
* **evidence:** record PR [#19](https://github.com/bakajieyan/burner/issues/19) passing CI report for G4 ([5e6cfa8](https://github.com/bakajieyan/burner/commit/5e6cfa8fc218d5e46fc711dd57194d59eac5ba26))
* **evidence:** track G3 and G4 evidence records ([512de6e](https://github.com/bakajieyan/burner/commit/512de6e00b2f7162d0cf247c58aad89fe1c684b8))
* **evidence:** update G3 commits list to post-rebase hashes ([99d34ac](https://github.com/bakajieyan/burner/commit/99d34acb23e05cbca52a6977407af6cba698e344))
* **operations:** note rust 1.88 requirement for sha2 ([8d468ac](https://github.com/bakajieyan/burner/commit/8d468ac6c1f305c6b12fc842a85fe91b47f4aa9c))
* **product:** record rust 1.88 base image in RISK-001 ([15cc6f0](https://github.com/bakajieyan/burner/commit/15cc6f0885c86d93435d01b0923714c094fd3d83))
* **quality:** update protocol test count and stop-hook coverage ([831ef7c](https://github.com/bakajieyan/burner/commit/831ef7cae7a3205b06e2b37496067eb9c4780f18))
* **readme:** describe the stop hook that continues active changes ([2b0743b](https://github.com/bakajieyan/burner/commit/2b0743b22845ebb76c2d23d6cbf9b06fa7b4d02c))
* **readme:** document rust 1.88 minimum toolchain ([b699c59](https://github.com/bakajieyan/burner/commit/b699c59a27aa82c8a157f9c0ce622818698bfaa9))
* **rules:** clarify external publication excludes branch push and PR ([f7e814d](https://github.com/bakajieyan/burner/commit/f7e814d50359c79f0bad1beb9b3aabfd6d92ef86))
* **security:** align external publication scope with burner-core rule ([f775681](https://github.com/bakajieyan/burner/commit/f77568146f8e0ec62337dae28e0aa3c18219f72f))
* **skills:** restore direct push and PR in Phase 4 ([9420428](https://github.com/bakajieyan/burner/commit/942042871f6c91819c563db97674278f4281bd56))

## [0.0.2](https://github.com/bakajieyan/burner/compare/v0.0.1...v0.0.2) (2026-12-09)


### Bug Fixes

* **release:** leave workflow files out of the marketplace branch ([e651e8e](https://github.com/bakajieyan/burner/commit/e651e8ee1ec7f50b005e899f08c5999a68c1fd1a))
* **release:** publish releases only after their assets are attached ([553e400](https://github.com/bakajieyan/burner/commit/553e40082b671a06ab789e9f6ae32d94592b421b))

## 0.0.1 (2026-12-09)


### Features

* **agents:** add six subagents with sample model pins ([24fbf0f](https://github.com/bakajieyan/burner/commit/24fbf0ff5643988bf2495c6cedb8dc16252afb95))
* **control-plane:** add self-hosted policy, kill switch and audit server ([988899c](https://github.com/bakajieyan/burner/commit/988899c31bfeb431ab1d06c195e45eed31c8ab6e))
* **control-plane:** log one structured wide event per request ([d84db11](https://github.com/bakajieyan/burner/commit/d84db111946191c936e47ba67b10c6b836d2b2b7))
* **core:** add environment catalog and environment practice ([f0ae8b1](https://github.com/bakajieyan/burner/commit/f0ae8b1292cc2d3cf243dc6ad298a0a0ab24b6f4))
* **core:** add lifecycle engine with gates, evidence register and audit chain ([171f803](https://github.com/bakajieyan/burner/commit/171f803a97f5bacd6d66f5f139a3a75658f5a0a7))
* **core:** check branch names against Conventional Branch in burner_commit_lint ([0723980](https://github.com/bakajieyan/burner/commit/072398064b0f3eddb8f4718142f123f4f85813d4))
* **core:** gate each promotion on an environment record for the tested artifact ([585eac2](https://github.com/bakajieyan/burner/commit/585eac223e27f8efd848f5fd027b547daa0088bf))
* **core:** name the matching burner skill in scaffolded documents ([0880650](https://github.com/bakajieyan/burner/commit/088065019d318cadcf71ceab218ec4b516cff5b9))
* **mcp:** add lint subcommand for commit headers and branch names ([84f7c0c](https://github.com/bakajieyan/burner/commit/84f7c0c40a9176adafa949ec9fe7293958c7ab1d))
* **mcp:** add MCP stdio server with response budgets and approval CLI ([cf23209](https://github.com/bakajieyan/burner/commit/cf23209c1552b4736b8400f4f8a2b881e5507bc8))
* **plugin:** add /burner command and lifecycle rules ([36b685d](https://github.com/bakajieyan/burner/commit/36b685dd6a70a6c9cd1ea5fc7db35b1ae1e3b3d0))
* **plugin:** add plugin manifest, MCP configuration and launcher ([72626d9](https://github.com/bakajieyan/burner/commit/72626d926821405ddf12dab135681da7fc6289f0))
* **skills:** add container-backed integration test skill ([eb76870](https://github.com/bakajieyan/burner/commit/eb7687039ef428b342b706f78133055fcd5a2781))
* **skills:** add conventional branch skill ([72f259a](https://github.com/bakajieyan/burner/commit/72f259a70ae706d01e95aec8c4142d37a1ebe271))
* **skills:** add conventional commits skill ([6306b60](https://github.com/bakajieyan/burner/commit/6306b606bb42e234baf72e0b72a868b78e15c3ab))
* **skills:** add environment strategy skill ([aab858b](https://github.com/bakajieyan/burner/commit/aab858bf57247068e838745e0800e97e907abed8))
* **skills:** add internal communications skill ([3d9b3b5](https://github.com/bakajieyan/burner/commit/3d9b3b547b7dc3edc282730d868564b29d527bb2))
* **skills:** add phase, review, verify, audit and completeness skills ([d479618](https://github.com/bakajieyan/burner/commit/d479618c9079687e8958351113fbb7b7d8d6f102))
* **skills:** add wide-event logging skill ([3a98dba](https://github.com/bakajieyan/burner/commit/3a98dba7af3bda66ea91135b673dcd2d4b5da2d7))


### Bug Fixes

* **core:** treat backslashes as path separators on every OS ([ca1d97b](https://github.com/bakajieyan/burner/commit/ca1d97b5c1e572896cd859ce8c6c8d11a48a4e9c))
* **install:** replace the burner-mcp binary while Grok Build is running it ([3adab79](https://github.com/bakajieyan/burner/commit/3adab79f0ec16e6e0c52fb445c410a2466413f79))
* **install:** retire each running binary under a unique name ([e7b5eda](https://github.com/bakajieyan/burner/commit/e7b5eda2aabd4f156b05009956437bc948d5e677))
* **release:** accept the first-release changelog heading ([00dc743](https://github.com/bakajieyan/burner/commit/00dc743c6ff32d573f8f697ce563a319a1e95cbe))
* **release:** make the first release 0.0.1 ([6f5984d](https://github.com/bakajieyan/burner/commit/6f5984d2468f3da1764e602edd4c0a1db44ef058))
* **release:** require only the required CI jobs before publishing ([d552896](https://github.com/bakajieyan/burner/commit/d5528960e90a25f21e0f3f7643f4e18a39a14e4d))


### Documentation

* add environments, delegation, git, approvals and control-plane diagrams ([50912c7](https://github.com/bakajieyan/burner/commit/50912c7ff32e5be9f54d5d0147f57933984f93a2))
* add README, contributing guide, security policy and changelog ([be690c3](https://github.com/bakajieyan/burner/commit/be690c396327e476dd48538e999b37a3244b334f))
* **brand:** add animated README art ([4283004](https://github.com/bakajieyan/burner/commit/42830044ab1b4affad56287704817274e6bd3e8c))
* **brand:** count fourteen skills in the architecture diagram ([3e7423f](https://github.com/bakajieyan/burner/commit/3e7423f7331bb7709b85ba9c8041ef412a764083))
* describe named conventions, environment strategy and supporting skills ([7dde8c1](https://github.com/bakajieyan/burner/commit/7dde8c1b3da44d6e2ba0658c40276dfa95708027))
* document branch, commit and release policy ([ebecb9b](https://github.com/bakajieyan/burner/commit/ebecb9bfccab09532f633f4eb07ceb1c911eef02))
* **readme:** add donation section ([d8ddbe7](https://github.com/bakajieyan/burner/commit/d8ddbe7cdfbd335aa4103f17b3bf3a68faab1738))
* **readme:** describe the computer in the header alt text ([3f58e03](https://github.com/bakajieyan/burner/commit/3f58e038e39c9f2b78399cf76517cabc84244383))
* **skills:** point development and CI phases to branch, commit and test skills ([16d5abc](https://github.com/bakajieyan/burner/commit/16d5abc6b3953fea710f465d286bb7018bf5ba5e))
* **skills:** point maintenance phase to internal communications skill ([48187d7](https://github.com/bakajieyan/burner/commit/48187d7542676db735d372f87eaa331b569a025a))
* **skills:** record environments during promotion and release phases ([cf1e964](https://github.com/bakajieyan/burner/commit/cf1e964674ceaa2e37024e5c8e0e2f62f0fe61f8))

## Changelog

All notable changes are documented here. Release Please generates the entries from Conventional Commits, and versions follow Semantic Versioning.
