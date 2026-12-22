# Changelog

## [1.0.0](https://github.com/eiri/flabild-rs/compare/0.1.0...1.0.0) (2026-12-22)


### ⚠ BREAKING CHANGES

* Replace Chooser::try_new() with Chooser::new(), which panics if the embedded weights cannot be decoded.

### Features

* **cli:** add JSON output ([c771cdf](https://github.com/eiri/flabild-rs/commit/c771cdfd44e0a616b7b777aada5113f3ba807b31))
* implement Iterator for Chooser ([8fe0fd3](https://github.com/eiri/flabild-rs/commit/8fe0fd3bef96e3399a840ced0d95375e79e73431))
* share embedded weights across choosers ([0cf4fb6](https://github.com/eiri/flabild-rs/commit/0cf4fb6f4e5e287806e3304a9aaed38cac622ec8))


### Bug Fixes

* gate generator behind cli feature ([c1e3caf](https://github.com/eiri/flabild-rs/commit/c1e3cafe801e6731338b39fb456b1f7e854edb8f))
* reject unsupported dictionary characters ([9a934a9](https://github.com/eiri/flabild-rs/commit/9a934a9b22e0be9a5544056fe2233aaf201a256b))
* replace serde_cbor with ciborium ([b2f2024](https://github.com/eiri/flabild-rs/commit/b2f2024133ca762241df6b4c7378a3c84de224b3))
