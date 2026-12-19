# Changelog

## [0.0.5](https://github.com/bakajieyan/burner/compare/v0.0.4...v0.0.5) (2026-12-19)


### Performance

* **core:** use HashSet for invalidated gates on rollback ([7a4f520](https://github.com/bakajieyan/burner/commit/7a4f52006811e8298dc9d7a783949f23dbe7d935))

## [0.0.4](https://github.com/bakajieyan/burner/compare/v0.0.3...v0.0.4) (2026-12-10)


### Features

* **control-plane:** add self-hosted control plane ([59d6e6c](https://github.com/bakajieyan/burner/commit/59d6e6c0b5ad6570ac599f8b2c37adb3de18f789))
* **core:** add burner-core engine and domain model ([e71f2d5](https://github.com/bakajieyan/burner/commit/e71f2d5b95b1cfe11b825df285c5096fcce0f6f2))
* **mcp:** add burner-mcp lifecycle gatekeeper server ([9d6d434](https://github.com/bakajieyan/burner/commit/9d6d434f58c4a5b8d33bd6937440ff0755299a2e))
* **plugin:** add agent definitions and core rules ([961bfb6](https://github.com/bakajieyan/burner/commit/961bfb6c52484a05d2ee9b86992c4be0888bc892))
* **plugin:** add burner command, stop hook and plugin manifest ([9d6b942](https://github.com/bakajieyan/burner/commit/9d6b94210125ec52e04e1b68a0192244987dd5d8))
* **plugin:** add MCP launcher and local install scripts ([b7f843e](https://github.com/bakajieyan/burner/commit/b7f843e7d054cb71ded92bce4c2d6a5c949c227f))
* **plugin:** add model definitions and fold-back evaluation ([67cbc8e](https://github.com/bakajieyan/burner/commit/67cbc8e915137e82de180e6f5f374aa8758e4bee))
* **skills:** add burner phase, review and policy skills ([d2ca5d1](https://github.com/bakajieyan/burner/commit/d2ca5d18f73f39f9c0079d6e8f1f166ee85c0eb7))


### Bug Fixes

* **mcp:** drain stdin before state check in hook stop ([682b236](https://github.com/bakajieyan/burner/commit/682b2369793411f9be05d5b9d4b6f27df0e61128))
* **release:** accept draft release target and wait for CI in verify ([5895e6b](https://github.com/bakajieyan/burner/commit/5895e6bb3c238f51e3c289f0233436ce59816c18))
* **release:** advance manifest past immutable v0.0.1-v0.0.3 tags ([a027d17](https://github.com/bakajieyan/burner/commit/a027d17011f081e8c3d02347bcd3def208829b28))
* **scripts:** fall back to ~/.cargo/bin when cargo is not on PATH ([18c446c](https://github.com/bakajieyan/burner/commit/18c446c7e756e5443d45ac09b15c10bfcc54e169))
* **scripts:** stop patching stop hook on Windows install ([8015385](https://github.com/bakajieyan/burner/commit/8015385eacb52f0581f57d8ebb69c0f4ef466d6c))


### Refactoring

* **mcp:** remove hook stop subcommand ([4468021](https://github.com/bakajieyan/burner/commit/4468021d3149bca95849b53c9a03cd646ab822f0))


### Documentation

* add readme and contributor, security and conduct policies ([9a2bf8a](https://github.com/bakajieyan/burner/commit/9a2bf8a18c14b67f666c0d8facc785f89076a902))
* **readme:** drop stop hook description ([dcf9bad](https://github.com/bakajieyan/burner/commit/dcf9bad2a9d4319e35b10dec2f6053c97507982b))

## 0.0.1 (2026-12-10)


### Features

* **control-plane:** add self-hosted control plane ([59d6e6c](https://github.com/bakajieyan/burner/commit/59d6e6c0b5ad6570ac599f8b2c37adb3de18f789))
* **core:** add burner-core engine and domain model ([e71f2d5](https://github.com/bakajieyan/burner/commit/e71f2d5b95b1cfe11b825df285c5096fcce0f6f2))
* **mcp:** add burner-mcp lifecycle gatekeeper server ([9d6d434](https://github.com/bakajieyan/burner/commit/9d6d434f58c4a5b8d33bd6937440ff0755299a2e))
* **plugin:** add agent definitions and core rules ([961bfb6](https://github.com/bakajieyan/burner/commit/961bfb6c52484a05d2ee9b86992c4be0888bc892))
* **plugin:** add burner command, stop hook and plugin manifest ([9d6b942](https://github.com/bakajieyan/burner/commit/9d6b94210125ec52e04e1b68a0192244987dd5d8))
* **plugin:** add MCP launcher and local install scripts ([b7f843e](https://github.com/bakajieyan/burner/commit/b7f843e7d054cb71ded92bce4c2d6a5c949c227f))
* **plugin:** add model definitions and fold-back evaluation ([67cbc8e](https://github.com/bakajieyan/burner/commit/67cbc8e915137e82de180e6f5f374aa8758e4bee))
* **skills:** add burner phase, review and policy skills ([d2ca5d1](https://github.com/bakajieyan/burner/commit/d2ca5d18f73f39f9c0079d6e8f1f166ee85c0eb7))


### Bug Fixes

* **mcp:** drain stdin before state check in hook stop ([682b236](https://github.com/bakajieyan/burner/commit/682b2369793411f9be05d5b9d4b6f27df0e61128))
* **release:** accept draft release target and wait for CI in verify ([5895e6b](https://github.com/bakajieyan/burner/commit/5895e6bb3c238f51e3c289f0233436ce59816c18))
* **scripts:** fall back to ~/.cargo/bin when cargo is not on PATH ([18c446c](https://github.com/bakajieyan/burner/commit/18c446c7e756e5443d45ac09b15c10bfcc54e169))
* **scripts:** stop patching stop hook on Windows install ([8015385](https://github.com/bakajieyan/burner/commit/8015385eacb52f0581f57d8ebb69c0f4ef466d6c))


### Refactoring

* **mcp:** remove hook stop subcommand ([4468021](https://github.com/bakajieyan/burner/commit/4468021d3149bca95849b53c9a03cd646ab822f0))


### Documentation

* add readme and contributor, security and conduct policies ([9a2bf8a](https://github.com/bakajieyan/burner/commit/9a2bf8a18c14b67f666c0d8facc785f89076a902))
* **readme:** drop stop hook description ([dcf9bad](https://github.com/bakajieyan/burner/commit/dcf9bad2a9d4319e35b10dec2f6053c97507982b))

## Changelog
