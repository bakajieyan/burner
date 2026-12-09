# Changelog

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
