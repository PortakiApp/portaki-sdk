# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [10.17.3](https://github.com/PortakiApp/portaki-sdk/compare/v10.17.2...v10.17.3) (2026-12-30)


### Performance

* **i18n:** parse embedded bundles once ([f6e4efd](https://github.com/PortakiApp/portaki-sdk/commit/f6e4efdfe73469fe4cdea2a147f6d47bd7dc0567))

## [10.17.2](https://github.com/PortakiApp/portaki-sdk/compare/v10.17.1...v10.17.2) (2026-12-29)


### Bug Fixes

* **cli:** read emissions in Cargo's new layout ([41b13f1](https://github.com/PortakiApp/portaki-sdk/commit/41b13f1a0993b71a7419ae82cba0dd70153804d3))

## [10.17.1](https://github.com/PortakiApp/portaki-sdk/compare/v10.17.0...v10.17.1) (2026-12-28)


### Bug Fixes

* **cli:** exceptions budget line in French ([65abfe4](https://github.com/PortakiApp/portaki-sdk/commit/65abfe43ed7034cb3aebb4e3a3bf3f5f8e793631))

## [10.17.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.16.0...v10.17.0) (2026-10-20)


### Features

* **cli:** enforce the budget in every build ([21d1723](https://github.com/PortakiApp/portaki-sdk/commit/21d172397934ebd6deef0069cc32f28ff1b26757))
* **cli:** enforce the module budget ([c366661](https://github.com/PortakiApp/portaki-sdk/commit/c366661b6b803b7b39d4fadf8d1b3dbb489d0db5))
* **cli:** one file per surface or responsibility ([e209c25](https://github.com/PortakiApp/portaki-sdk/commit/e209c25f72b8bae447026d4bd1989d3d7302b52b))
* **config:** derive the host form ([8c61aad](https://github.com/PortakiApp/portaki-sdk/commit/8c61aada81827473b594bf74d62cc6793c2e0eb3))
* **config:** publish visible_when in the manifest ([8365996](https://github.com/PortakiApp/portaki-sdk/commit/83659962f078817b03224e3e7701496b11fc61c8))
* **macros:** refuse a declaration outside its file ([af2d49e](https://github.com/PortakiApp/portaki-sdk/commit/af2d49ee61cf356910dce3bd457eacdca74bbc0c))
* **resource:** computed columns, bundle messages ([5c7e837](https://github.com/PortakiApp/portaki-sdk/commit/5c7e83778ad657d4075a398a12ade3f6c7441805))
* **resource:** declare collections, derive views ([1037f23](https://github.com/PortakiApp/portaki-sdk/commit/1037f237ef2e8398f120abc0c3f0c172f7b3f11b))
* **resource:** declare records ([c2bd685](https://github.com/PortakiApp/portaki-sdk/commit/c2bd6853c8298c98fc5b8c5d8fc96bdcaa2870fc))
* **resource:** help, examples, empty state ([6fd1d2a](https://github.com/PortakiApp/portaki-sdk/commit/6fd1d2a4de2976e9cf5ca3269afa558a9ad4d7a2))
* **resource:** inbox keys, email quote, module id ([b6c543c](https://github.com/PortakiApp/portaki-sdk/commit/b6c543c5fa3a55213cfa5155603c9e21db7ac7d8))
* **resource:** keyed per-stay records ([0ea6804](https://github.com/PortakiApp/portaki-sdk/commit/0ea6804c413618c22fabcde8adfb19a6e009070e))
* **resource:** multi-choice, defaults, visible_when ([ab55587](https://github.com/PortakiApp/portaki-sdk/commit/ab555878a52cb57f706f7bba5fae397d344fc18c))
* **resource:** nested rows, links, files, labels, checks ([95467c6](https://github.com/PortakiApp/portaki-sdk/commit/95467c62065f54bd747d267020aeeb1c3ce36414))
* **resource:** nested too-many from the bundles ([4df56bb](https://github.com/PortakiApp/portaki-sdk/commit/4df56bbfce1e08d68b50b6ab7b3b345606f95598))
* **resource:** read collection rows for the platform ([d0e5217](https://github.com/PortakiApp/portaki-sdk/commit/d0e5217b94f332ffdb0a6dcbb558f9474a1c2ce5))
* **resource:** record hooks for multi-deposit forms and tasks ([9bdd4c4](https://github.com/PortakiApp/portaki-sdk/commit/9bdd4c438174e921bd9f3a48d8980472032fc5f3))
* **resource:** rich text fields, settings-free collections ([a30f166](https://github.com/PortakiApp/portaki-sdk/commit/a30f166e7572a6e10d22d17dd8a45b38ba859df1))
* **resource:** take a module's earlier data over ([d945c1f](https://github.com/PortakiApp/portaki-sdk/commit/d945c1fd830250a5ecf45253ab4ad5964897540b))
* **resource:** visible_when relative to the row ([41cfc1d](https://github.com/PortakiApp/portaki-sdk/commit/41cfc1d70459119de870606d5b6c09c98e077eaf))
* **schema:** url, file, labels and nested resource fields ([d287914](https://github.com/PortakiApp/portaki-sdk/commit/d287914bb28af2b524bfad516f721480a161f2f3))


### Bug Fixes

* **cli:** owe tooMany only with a maximum ([97755d8](https://github.com/PortakiApp/portaki-sdk/commit/97755d8cd2ea61ec6a2cdad6d4b0cef58a4ae95a))
* **resource:** add label hangs from the label stem ([61dd183](https://github.com/PortakiApp/portaki-sdk/commit/61dd1833b644d7a99d06728a8442508a26f4eebf))
* **resource:** show the declared placeholder ([3b2c9b7](https://github.com/PortakiApp/portaki-sdk/commit/3b2c9b7a95836c0c0ac6b9ebf73bf2e970fe89a7))

## [10.16.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.15.0...v10.16.0) (2026-10-19)


### Features

* **config:** declare row field types ([f645ef0](https://github.com/PortakiApp/portaki-sdk/commit/f645ef07ffb27a71b45e01f22ff8531f0291e23d))
* **config:** declare structured row fields ([dc61f1c](https://github.com/PortakiApp/portaki-sdk/commit/dc61f1cf9449529a0342966b4c2bfcd9189799ec))

## [10.15.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.14.1...v10.15.0) (2026-10-19)


### Features

* **sdk:** property country, own locale ([87ba3b1](https://github.com/PortakiApp/portaki-sdk/commit/87ba3b12abb252b5f91510b29a841c8e220751f0))

## [10.14.1](https://github.com/PortakiApp/portaki-sdk/compare/v10.14.0...v10.14.1) (2026-10-15)


### Bug Fixes

* **cli:** retry cosign attest once ([e64c62a](https://github.com/PortakiApp/portaki-sdk/commit/e64c62a0dc2acbae444c91a77e6dc823e931b222))

## [10.14.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.13.1...v10.14.0) (2026-10-15)


### Features

* **sdk:** relative_day for guest date labels ([54f60c6](https://github.com/PortakiApp/portaki-sdk/commit/54f60c65abea988989da19767515d1ad311de5b4))
* **sdk:** relative_day knows yesterday ([ff51c12](https://github.com/PortakiApp/portaki-sdk/commit/ff51c127dbd1e74882a96aab22199e1a7a76d481))
* **sdk:** RelativeDay is non_exhaustive ([0516fc3](https://github.com/PortakiApp/portaki-sdk/commit/0516fc3c60d75da04b781235ec6484b14f26bb7e))

## [10.13.1](https://github.com/PortakiApp/portaki-sdk/compare/v10.13.0...v10.13.1) (2026-10-15)


### Bug Fixes

* **deps:** bump rustls and quinn-proto for RUSTSEC ([a2aeaf2](https://github.com/PortakiApp/portaki-sdk/commit/a2aeaf26f791db74a3c970cc3772593d06bf049c))

## [10.13.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.12.0...v10.13.0) (2026-10-15)


### Features

* **sdk:** module-declared capabilities ([0512583](https://github.com/PortakiApp/portaki-sdk/commit/0512583025fc7f673b4e7d6d1a9af640e4c9c04c))

## [10.12.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.11.0...v10.12.0) (2026-10-13)


### Features

* **cli:** add publish gates to ci check ([c8170b5](https://github.com/PortakiApp/portaki-sdk/commit/c8170b59db2d14c380e121b2d912376e51b1abfa))


### Bug Fixes

* **cli:** compare digests before already-published ([11dfbfd](https://github.com/PortakiApp/portaki-sdk/commit/11dfbfd6779f89b720911103e0dd313e82db93cb))

## [10.11.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.10.0...v10.11.0) (2026-10-13)


### Features

* **cli:** standard note for deps-only versions ([f8ac002](https://github.com/PortakiApp/portaki-sdk/commit/f8ac0024ecf67552b894955a5cd430888f37e552))
* **sdk:** declare module refusal codes ([0fa9e12](https://github.com/PortakiApp/portaki-sdk/commit/0fa9e12d57c8fbb8d2d101cac9bd8dfe4b8da51a))
* **sdk:** host:files permission for files.read ([17855c8](https://github.com/PortakiApp/portaki-sdk/commit/17855c815b4274eaa3980d0d7fc6766676cc9f57))

## [10.10.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.9.0...v10.10.0) (2026-10-13)


### Features

* **cli:** read permission reasons from a file ([21f0a8d](https://github.com/PortakiApp/portaki-sdk/commit/21f0a8d340d0b19d3960873df2d84edc1619eece))

## [10.9.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.8.0...v10.9.0) (2026-10-12)


### Features

* **host:** add per-stay secrets ([319a174](https://github.com/PortakiApp/portaki-sdk/commit/319a1744a22c7613bfbfde664fd775ff51dc22b4))
* **sdui:** add MonthCalendar primitive ([6ea6e18](https://github.com/PortakiApp/portaki-sdk/commit/6ea6e1860c6870cf072dbae6a081eafb61d491c8))
* **stats:** read guest views on stats surfaces ([539d05e](https://github.com/PortakiApp/portaki-sdk/commit/539d05e398b9eaf0c266abce119717dfe0733c10))

## [10.8.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.7.0...v10.8.0) (2026-10-12)


### Features

* **sdui:** sortable DataTable, divider and dialog panel ([5f3616c](https://github.com/PortakiApp/portaki-sdk/commit/5f3616c3ffe1ed049d4c1a0c81c3c1e6467364a8))

## [10.7.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.6.0...v10.7.0) (2026-10-12)


### Features

* **sdk:** add listing card placement, core flag ([6b182be](https://github.com/PortakiApp/portaki-sdk/commit/6b182be99369282d54cc21d69ea689771bdfb1ec))
* **sdui:** add FileUpload and a DataTable row panel ([0e835f5](https://github.com/PortakiApp/portaki-sdk/commit/0e835f5dd5c2198a71bd3c0e9d81d1f2495df582))

## [10.6.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.5.0...v10.6.0) (2026-10-12)


### Features

* **capability:** add access.reveal_schedule ([5a3f7c5](https://github.com/PortakiApp/portaki-sdk/commit/5a3f7c50947654e558ec766512ef2dfc6bdcf36e))
* **module:** share provider settings with peers ([906023a](https://github.com/PortakiApp/portaki-sdk/commit/906023ab6ef6943f5704782390377da2bdc781c4))

## [10.5.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.4.0...v10.5.0) (2026-10-09)


### Features

* **sdui:** add host form primitives and local fields ([bfe888c](https://github.com/PortakiApp/portaki-sdk/commit/bfe888ced32f0221c771d810503389544b30bcaf))

## [10.4.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.3.0...v10.4.0) (2026-10-09)


### Features

* **host:** draw randomness from host random.bytes ([4f18204](https://github.com/PortakiApp/portaki-sdk/commit/4f1820416940f59d543de2499cc791caaea1cd92))

## [10.3.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.2.0...v10.3.0) (2026-10-09)


### Features

* **sdk:** add the amenities.provide capability ([8171e53](https://github.com/PortakiApp/portaki-sdk/commit/8171e53e2b2ab3436b0708142671f134ef28c612))
* **sdk:** add the property.public surface rules ([1fe089d](https://github.com/PortakiApp/portaki-sdk/commit/1fe089da8fecd5bf666e5b3cc93e3fee0e5e93f3))

## [10.2.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.1.1...v10.2.0) (2026-10-09)


### Features

* **listing:** categories the booklet places by ([86268b9](https://github.com/PortakiApp/portaki-sdk/commit/86268b90d4646eb7347ca067177bc6297705a759))

## [10.1.1](https://github.com/PortakiApp/portaki-sdk/compare/v10.1.0...v10.1.1) (2026-10-09)


### Bug Fixes

* **sdk:** flag a row secret in its params shape ([4ae8b89](https://github.com/PortakiApp/portaki-sdk/commit/4ae8b89e386b1db34c5a8daa36f7224794961a54))

## [10.1.0](https://github.com/PortakiApp/portaki-sdk/compare/v10.0.0...v10.1.0) (2026-10-08)


### Features

* **sdk:** a command hands back its result ([042d58b](https://github.com/PortakiApp/portaki-sdk/commit/042d58bfcdc4831c23b6299f55e65701c1e04adb))
* **sdk:** show a field's error and check the common rules ([0d46806](https://github.com/PortakiApp/portaki-sdk/commit/0d4680686281f45a0d3a277f228e99c2883c6232))

## [10.0.0](https://github.com/PortakiApp/portaki-sdk/compare/v9.9.0...v10.0.0) (2026-10-07)


### ⚠ BREAKING CHANGES

* **test-utils:** `portaki_test_utils::previews` is gone. A module that called `previews::check_all` / `previews::check` renders its surfaces and compares `previews.json` itself, or copies the harness `portaki-modules` keeps under `support/`.

### Features

* **sdui:** let Button carry an icon ([5aef91f](https://github.com/PortakiApp/portaki-sdk/commit/5aef91fedeb8e866a095e20abe3d415da953113e))
* **test-utils:** refuser le HTML pré-rendu dans RichText ([952fa0a](https://github.com/PortakiApp/portaki-sdk/commit/952fa0ad04e4a09210a0ad2d6b90582d83f7d2d1))


### Miscellaneous

* **test-utils:** drop the previews harness ([38763f7](https://github.com/PortakiApp/portaki-sdk/commit/38763f714330d9aa0bc1f334182809229e134119))

## [9.9.0](https://github.com/PortakiApp/portaki-sdk/compare/v9.8.1...v9.9.0) (2026-10-07)


### Features

* **sdui:** let Icon carry an emoji ([746b35a](https://github.com/PortakiApp/portaki-sdk/commit/746b35a1ab8ce6a6bd6dcdf654683b5f8a9951d8))

## [9.8.1](https://github.com/PortakiApp/portaki-sdk/compare/v9.8.0...v9.8.1) (2026-10-04)


### Reverts

* **connectors:** the Viator gallery belongs to the module ([bbe3813](https://github.com/PortakiApp/portaki-sdk/commit/bbe3813e06f780bbaa54e86c2b42b58ad98e368d))

## [9.8.0](https://github.com/PortakiApp/portaki-sdk/compare/v9.7.0...v9.8.0) (2026-10-04)


### Features

* **sdui:** reveal a field on another's answer, and a Viator gallery ([2fdfeba](https://github.com/PortakiApp/portaki-sdk/commit/2fdfeba18d68ba350e035291cc4b8c22cb897c97))

## [9.7.0](https://github.com/PortakiApp/portaki-sdk/compare/v9.6.0...v9.7.0) (2026-10-03)


### Features

* **host:** un module peut lire un fichier qui lui est joint ([fd589fe](https://github.com/PortakiApp/portaki-sdk/commit/fd589fe55595c60e5a6410f1228bcaa84baca998))
* **sdui:** Map porte le tracé d'un itinéraire ([d5af1a8](https://github.com/PortakiApp/portaki-sdk/commit/d5af1a814762f092a1c2b08e5afc4a830ab354be))

## [9.6.0](https://github.com/PortakiApp/portaki-sdk/compare/v9.5.1...v9.6.0) (2026-10-02)


### Features

* **vocab:** add compass and arrow-up to IconName ([3f5d596](https://github.com/PortakiApp/portaki-sdk/commit/3f5d596f1bfe7ba980f60736ab91c7ab3c57a44f))
* **vocab:** add fire-extinguisher and alarm-smoke ([639dc83](https://github.com/PortakiApp/portaki-sdk/commit/639dc8398ba46f670179c923e671e86d44198e40))
* **vocab:** add shield to IconName ([ea46ab9](https://github.com/PortakiApp/portaki-sdk/commit/ea46ab9072695b75d41cef56bacaa817f16fde7e))

## [9.5.1](https://github.com/PortakiApp/portaki-sdk/compare/v9.5.0...v9.5.1) (2026-10-02)


### Bug Fixes

* **schema:** accept connectors, bind ops by connector ([72c72e5](https://github.com/PortakiApp/portaki-sdk/commit/72c72e55270d131f99267c0c5cc5459887165d19))

## [9.5.0](https://github.com/PortakiApp/portaki-sdk/compare/v9.4.0...v9.5.0) (2026-10-02)


### Features

* **vocab:** five glyphs the booklet needs ([50495c8](https://github.com/PortakiApp/portaki-sdk/commit/50495c8eacbf473d5906bcf0e26ef2211d3c97b5))


### Bug Fixes

* **macros:** a generated emailContext carries its examples ([024673b](https://github.com/PortakiApp/portaki-sdk/commit/024673b5700a6acdfceec644f3b02046a63c83a3))

## [9.4.0](https://github.com/PortakiApp/portaki-sdk/compare/v9.3.0...v9.4.0) (2026-10-02)


### Features

* **macros:** connector headers, key prefix, host_key ([c42145d](https://github.com/PortakiApp/portaki-sdk/commit/c42145d3db4ad72bd09023ed1c0809e9513fd27e))

## [9.3.0](https://github.com/PortakiApp/portaki-sdk/compare/v9.2.2...v9.3.0) (2026-10-02)


### Features

* **config:** draw the rows a host has, not a fixed six ([187110f](https://github.com/PortakiApp/portaki-sdk/commit/187110fc1db878bbe0c0a5aec0899d639b04c2c5))
* **connectors:** flag machine-translated viator products ([237c3a1](https://github.com/PortakiApp/portaki-sdk/commit/237c3a1eff3374287c3ce7a9a9b5459585ab02dd))
* **macros:** add monthly_quota to custom connectors ([c5d601a](https://github.com/PortakiApp/portaki-sdk/commit/c5d601ad647a2a7841c446cffa922346d3cf8210))
* **macros:** check module connector auth forms ([f686866](https://github.com/PortakiApp/portaki-sdk/commit/f6868664be4caa1eade3dad867613860769c8beb))
* **macros:** declare connector op fields and sends ([74b6492](https://github.com/PortakiApp/portaki-sdk/commit/74b6492e37220e9965ae5c0c1436466e1bf4903a))
* **macros:** oauth2 client credentials connectors ([6ec3fc1](https://github.com/PortakiApp/portaki-sdk/commit/6ec3fc11486c85ed3bcc8d39b21160b9cd12b51a))
* **sdk:** declare the blocks a module adds to stay emails ([6578e7e](https://github.com/PortakiApp/portaki-sdk/commit/6578e7e9d970f238f3d6ded2b55f0f81e93887d2))
* **sdui:** let an editable row carry a group and a line ([d5c0c09](https://github.com/PortakiApp/portaki-sdk/commit/d5c0c09cea073a32647b6c11e31b59df913ad582))


### Bug Fixes

* **cli:** carry connectors into publish manifest ([8dad74f](https://github.com/PortakiApp/portaki-sdk/commit/8dad74f0eae3b4edf9896da63099651c9c9355c3))
* **macros:** drop query auth, check connector ids ([6fd14c6](https://github.com/PortakiApp/portaki-sdk/commit/6fd14c672b5a26bce1a878c8d2e0b5e52b122b61))
* **sdk:** hold the block to every cap, not just one ([f5c1336](https://github.com/PortakiApp/portaki-sdk/commit/f5c133609b2ba91e68db0c0d96fe79763d683b30))

## [9.2.2](https://github.com/PortakiApp/portaki-sdk/compare/v9.2.1...v9.2.2) (2026-09-30)


### Bug Fixes

* **cli:** choose a module's default locale instead of sorting for it ([c04891a](https://github.com/PortakiApp/portaki-sdk/commit/c04891afb44b4fca5922b3c26a2a93015a302149))

## [9.2.1](https://github.com/PortakiApp/portaki-sdk/compare/v9.2.0...v9.2.1) (2026-09-30)


### Bug Fixes

* **test-utils:** carry the roles the schema gained ([766b646](https://github.com/PortakiApp/portaki-sdk/commit/766b6467e3c70cee0cecb03be2e86c74fa0861ba))

## [9.2.0](https://github.com/PortakiApp/portaki-sdk/compare/v9.1.0...v9.2.0) (2026-09-29)


### Features

* **connectors:** add viator freetext search ([a8344a4](https://github.com/PortakiApp/portaki-sdk/commit/a8344a4bd624d914ff8b95ec61e92485cb9216e7))
* **sdui:** revise the primitives the booklet draws ([1b4aaaa](https://github.com/PortakiApp/portaki-sdk/commit/1b4aaaa798a9afcc62ef7cffe8a8bfba5440f497))

## [9.1.0](https://github.com/PortakiApp/portaki-sdk/compare/v9.0.0...v9.1.0) (2026-09-29)


### Features

* **connectors:** carry mock responses per connector ([ef72f0d](https://github.com/PortakiApp/portaki-sdk/commit/ef72f0d549c763bbbf133ab42d3121e82643f757))

## [9.0.0](https://github.com/PortakiApp/portaki-sdk/compare/v8.12.0...v9.0.0) (2026-09-29)


### ⚠ BREAKING CHANGES

* **email:** ModuleEmailSdui has new fields; struct literals must add

### Features

* **email:** add blocks and hero to module emails ([e8f86ba](https://github.com/PortakiApp/portaki-sdk/commit/e8f86bacf0c55b430c22be2d7ba6e55d42cee1e2))

## [8.12.0](https://github.com/PortakiApp/portaki-sdk/compare/v8.11.1...v8.12.0) (2026-09-28)


### Features

* **cli:** add run, scenarios, preview, reports, release notes ([82581e1](https://github.com/PortakiApp/portaki-sdk/commit/82581e1da98fd479691fde65fb6d87379f9529da))
* **cli:** make check the release gate, add family ([87a210d](https://github.com/PortakiApp/portaki-sdk/commit/87a210d309f69fda48a624fb994a423bb46a0e88))


### Bug Fixes

* **release:** keep Cargo.lock in step with versions ([b4e184f](https://github.com/PortakiApp/portaki-sdk/commit/b4e184f90e8494fbc2c4988884ec36913e738134))

## [8.11.1](https://github.com/PortakiApp/portaki-sdk/compare/v8.11.0...v8.11.1) (2026-09-28)


### Bug Fixes

* **sdk:** refuse emailContext outside stay path ([d216172](https://github.com/PortakiApp/portaki-sdk/commit/d216172a453059d91ba01273a373d8acb23ad3fa))

## [8.11.0](https://github.com/PortakiApp/portaki-sdk/compare/v8.10.0...v8.11.0) (2026-09-28)


### Features

* **config:** declare where a secret is revealed ([c4109c6](https://github.com/PortakiApp/portaki-sdk/commit/c4109c68012d4bba5cafe6e441a59239d6db4f2b))

## [8.10.0](https://github.com/PortakiApp/portaki-sdk/compare/v8.9.0...v8.10.0) (2026-09-27)


### Features

* **cli:** release to Portaki's OCI registry ([03a7dde](https://github.com/PortakiApp/portaki-sdk/commit/03a7ddebfd8c888c01eba20f979320bf8279ff2a))

## [8.9.0](https://github.com/PortakiApp/portaki-sdk/compare/v8.8.1...v8.9.0) (2026-09-27)


### Features

* **cli:** add publish --sign author signature ([223c278](https://github.com/PortakiApp/portaki-sdk/commit/223c2789025af41a6cee7394f1035918c8f87500))
* **cli:** add status, doctor, profiles and --json ([dac0174](https://github.com/PortakiApp/portaki-sdk/commit/dac0174e3fc85be833cdf66ee2a464dcb549e762))
* **cli:** sign and audit in module template ([c76812b](https://github.com/PortakiApp/portaki-sdk/commit/c76812b97d5ac6f39d7050cf6c3b321af1fcaee7))


### Bug Fixes

* **cli:** correct help, warnings and release notes ([1f2df6c](https://github.com/PortakiApp/portaki-sdk/commit/1f2df6cc072b5626d140a814ae4408f55fadb595))
* **cli:** drop commit lines from changelog files ([db20788](https://github.com/PortakiApp/portaki-sdk/commit/db20788425b2d8f639fbcf47a715491979e2e2c0))
* **cli:** sign as a named author attestation ([7da954e](https://github.com/PortakiApp/portaki-sdk/commit/7da954e1dd418409d591ea7edd724c6d0f548e2b))

## [8.8.1](https://github.com/PortakiApp/portaki-sdk/compare/v8.8.0...v8.8.1) (2026-09-26)


### Bug Fixes

* **cli:** emit dispatch example label as title ([ce9af26](https://github.com/PortakiApp/portaki-sdk/commit/ce9af26468419c49bd70af14486efc8224d52e78))

## [8.8.0](https://github.com/PortakiApp/portaki-sdk/compare/v8.7.0...v8.8.0) (2026-09-26)


### Features

* **kv:** add stay_key, purged with the stay ([9e748ce](https://github.com/PortakiApp/portaki-sdk/commit/9e748ce805de52ed47e45c09b0f13bae0c9e66d3))
* **schema:** pin surface paths to url segments ([307aaea](https://github.com/PortakiApp/portaki-sdk/commit/307aaeaac0a736a1e6316e147c12d804991ceedb))


### Bug Fixes

* **cli:** bind tokens to origin, refuse symlinks ([f5a588d](https://github.com/PortakiApp/portaki-sdk/commit/f5a588db52df8b1c617083baaa79cce09a71a285))

## [8.7.0](https://github.com/PortakiApp/portaki-sdk/compare/v8.6.0...v8.7.0) (2026-09-25)


### Features

* **build:** no build.rs, core.storage implied ([13a7735](https://github.com/PortakiApp/portaki-sdk/commit/13a77353a4eeb1bf4223693857841553c66bb327))
* **config:** legacy mapping may return a Result ([4535188](https://github.com/PortakiApp/portaki-sdk/commit/4535188a35d6d319c0b5a2826bdb11a7bd7de95b))
* **config:** legacyConfigAdopted clears old keys ([a2172c7](https://github.com/PortakiApp/portaki-sdk/commit/a2172c774c944355f2c64b25cc01f714be2b699e))
* **config:** secret sub-keys in list rows ([727633a](https://github.com/PortakiApp/portaki-sdk/commit/727633a82f94919cbab2efc523c834a831596ab2))
* **context:** property language and for_ctx ([8d8b353](https://github.com/PortakiApp/portaki-sdk/commit/8d8b353bc0605f068c41e2551950010a79f6fb28))
* **i18n:** bundle_text! finds the module bundles ([606c287](https://github.com/PortakiApp/portaki-sdk/commit/606c287927f78b15fa905354821102d539ae0b7c))
* **macros:** declare id consts and stamp surfaces ([9aab1ef](https://github.com/PortakiApp/portaki-sdk/commit/9aab1ef2a752fed4ce19a3501c413084d424e793))
* **reveal:** timed secret reveal policy ([3b7fb9b](https://github.com/PortakiApp/portaki-sdk/commit/3b7fb9b256d2eb3241ad50dbd6649a31461c6e81))
* **sdui:** add image icon ([4871063](https://github.com/PortakiApp/portaki-sdk/commit/4871063191d4f54354c3840ffb292ab4592bdbee))
* **stats:** bounded Period for stats windows ([e5000e9](https://github.com/PortakiApp/portaki-sdk/commit/e5000e9a15024c9a7f40fc527c0d6c79fe02bd34))
* **test-utils:** catalogue previews harness ([cc5b7dd](https://github.com/PortakiApp/portaki-sdk/commit/cc5b7dde8849dd4094dd0eec3e4a16afe319d568))
* **time:** localized dates and property timezone ([8d316a6](https://github.com/PortakiApp/portaki-sdk/commit/8d316a619621d80deb5e1db95b7ca71a7b566019))


### Bug Fixes

* **build:** require build.rs, fail clearly without ([b076e3d](https://github.com/PortakiApp/portaki-sdk/commit/b076e3d002956ff3dab8d78a85a524344974b1f4))
* **cli:** drop unused prelude import in templates ([54cb74f](https://github.com/PortakiApp/portaki-sdk/commit/54cb74fb6cab083e54e2d9b8361170583026c060))
* **sdk:** drop unused Arc import on wasm32 ([d71c7c7](https://github.com/PortakiApp/portaki-sdk/commit/d71c7c7cae5626f231704a0a7cc64bc81c16211e))

## [8.6.0](https://github.com/PortakiApp/portaki-sdk/compare/v8.5.0...v8.6.0) (2026-09-25)


### Features

* **cli:** i18n check compares every bundle ([8d52d63](https://github.com/PortakiApp/portaki-sdk/commit/8d52d637608cb99f81958b7d79b618bf747f0cca))
* **cli:** link --all links every monorepo module ([7d36383](https://github.com/PortakiApp/portaki-sdk/commit/7d363833195c01d79db4201bc912d5129658bff5))
* **cli:** lint requires sdkVersion, &gt;= 8.0.0 stable ([da94397](https://github.com/PortakiApp/portaki-sdk/commit/da943978fcd8a5ec7fe5bd687059fbb055788ca0))
* **cli:** logs command, dev --watch runs scenarios ([da34b1b](https://github.com/PortakiApp/portaki-sdk/commit/da34b1ba9e51d3db7b1f8562747260cb57e98114))
* **cli:** permissions add turns on the sdk feature ([4f86773](https://github.com/PortakiApp/portaki-sdk/commit/4f86773af969845530c3798b246a5cb958bb8796))
* **sdk:** sdkVersion and dispatchExamples in manifest ([f84e2a6](https://github.com/PortakiApp/portaki-sdk/commit/f84e2a6d9f7b678c63050a7733a277fb651a2bc1))
* **test-utils:** pathological scenario fixtures ([3b7de3c](https://github.com/PortakiApp/portaki-sdk/commit/3b7de3ceb6c432c2c68d1dbfbc88c109930102a4))

## [8.5.0](https://github.com/PortakiApp/portaki-sdk/compare/v8.4.0...v8.5.0) (2026-09-25)


### Features

* **sdk:** map legacy KV config with a fn ([965292d](https://github.com/PortakiApp/portaki-sdk/commit/965292ddd6fcfbb5f774765ed0201921d382a467))
* **sdk:** translated text in declared config ([20d3aa9](https://github.com/PortakiApp/portaki-sdk/commit/20d3aa9dc2fe6ed213a5717754840bdd42cb876c))
* **sdui:** hidden row id field for list forms ([3e04bcb](https://github.com/PortakiApp/portaki-sdk/commit/3e04bcb44369545b12025858429765a754d492f3))

## [8.4.0](https://github.com/PortakiApp/portaki-sdk/compare/v8.3.0...v8.4.0) (2026-09-25)


### Features

* **sdui:** add Stat icon, deltaTone and empty ([8583c6c](https://github.com/PortakiApp/portaki-sdk/commit/8583c6c9ec21bf83901bc43861d1cc9d52c375cf))

## [8.3.0](https://github.com/PortakiApp/portaki-sdk/compare/v8.2.0...v8.3.0) (2026-09-25)


### Features

* **sdk:** declare email vars with #[email_vars] ([8199297](https://github.com/PortakiApp/portaki-sdk/commit/8199297b63702d33aa221e263c3aa4360c15bf49))

## [8.2.0](https://github.com/PortakiApp/portaki-sdk/compare/v8.1.0...v8.2.0) (2026-09-25)


### Features

* **sdk:** declare module config with #[config] ([87d93be](https://github.com/PortakiApp/portaki-sdk/commit/87d93beb1df9378c14c2b31b201ea90f2aabd9ea))
* **sdk:** render guest states in #[surface] ([715297d](https://github.com/PortakiApp/portaki-sdk/commit/715297dcb7fbc552aede0fbd7a87e4e2d632420e))


### Bug Fixes

* **sdk:** read KV config only when moduleConfig absent ([0e6689e](https://github.com/PortakiApp/portaki-sdk/commit/0e6689edc2527f6d514d5b9db3d926495dd94565))

## [8.1.0](https://github.com/PortakiApp/portaki-sdk/compare/v8.0.2...v8.1.0) (2026-09-25)


### Features

* **cli:** publish multilingual release notes ([6d7b8f0](https://github.com/PortakiApp/portaki-sdk/commit/6d7b8f02467e7df60191d474dcb6d4527dcf2d27))


### Bug Fixes

* an ignored listing (managed in the console) is now a visible ([6d7b8f0](https://github.com/PortakiApp/portaki-sdk/commit/6d7b8f02467e7df60191d474dcb6d4527dcf2d27))

## [8.0.2](https://github.com/PortakiApp/portaki-sdk/compare/v8.0.1...v8.0.2) (2026-09-25)


### Bug Fixes

* **cli:** upgrade every pinned module in a monorepo ([15c4de9](https://github.com/PortakiApp/portaki-sdk/commit/15c4de90237ad3fa91717fe17a62954043091f25))

## [8.0.1](https://github.com/PortakiApp/portaki-sdk/compare/v8.0.0...v8.0.1) (2026-09-24)


### Bug Fixes

* **cli:** ignore emissions left by earlier builds ([8210653](https://github.com/PortakiApp/portaki-sdk/commit/821065329a811065785640def9e8da7eeccc8036))

## [8.0.0](https://github.com/PortakiApp/portaki-sdk/compare/v7.0.0...v8.0.0) (2026-09-24)


### ⚠ BREAKING CHANGES

* **sdk:** string values for placement, design_id, icon, role, embeds, audience, trigger, skip_when, module_type and maturity no longer compile; offset becomes offset_days/hours/minutes; .icon() takes an IconName.

### Features

* **sdk:** type manifest values and SDUI icons ([4369048](https://github.com/PortakiApp/portaki-sdk/commit/436904811609dbe0fc1fe80865cbdd2599100307))


### Bug Fixes

* **sdk:** name the fragment vocabulary HostFragmentId ([cf49891](https://github.com/PortakiApp/portaki-sdk/commit/cf49891ed54a7d6c02a1c52f62cd8af14c2807f3))
* **sdk:** type the Icon primitive's name ([0fa494f](https://github.com/PortakiApp/portaki-sdk/commit/0fa494fbe0d5a1c7418d02b43d383c4af8720acf))

## [7.0.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.16.0...v7.0.0) (2026-09-24)


### ⚠ BREAKING CHANGES

* **cli:** portaki init writes no portaki.module.json, and the connector permission checks in lint/connectors are gone — the permission is derived from the declaration.
* **sdk:** kv, repo, email::send, events::emit, module status and files need the matching feature (kv, repo, email, events, platform, guest-files) on portaki-sdk.

### Features

* **cli:** derive catalog metadata from code ([e8895a1](https://github.com/PortakiApp/portaki-sdk/commit/e8895a1f359516966977a9e8986ac2d5a4b50a37))
* **cli:** derive surface navigation from code ([9a3c8bf](https://github.com/PortakiApp/portaki-sdk/commit/9a3c8bffcba44c2389bbf1e28163a7b441ed2584))
* **cli:** stop requiring portaki.module.json ([4c64acb](https://github.com/PortakiApp/portaki-sdk/commit/4c64acbc8a17248fc4002e20439a57d1d322c887))
* **macros:** declare module emails from code ([dd61005](https://github.com/PortakiApp/portaki-sdk/commit/dd610057c90f62bcf040190c9e812f866d558b94))
* **sdk:** cover the last hand-written manifest fields ([f094416](https://github.com/PortakiApp/portaki-sdk/commit/f094416729af93bd9041420d7a8462471010ca66))
* **sdk:** gate host APIs behind permission features ([88a0e77](https://github.com/PortakiApp/portaki-sdk/commit/88a0e77157c87160d0287a54dfeb9d030b666ee3))


### Bug Fixes

* **cli:** order guest routes by path ([bc55e13](https://github.com/PortakiApp/portaki-sdk/commit/bc55e137a7e34b5f00a0b6f2e82bb7d3f6cc8f16))
* **schema:** allow module config block ([639d7a0](https://github.com/PortakiApp/portaki-sdk/commit/639d7a0346b4db17d8375d69e5ce7b97333d39d9))
* **sdk:** keep FileRef outside guest-files ([204e574](https://github.com/PortakiApp/portaki-sdk/commit/204e574b56a6641342de6bd7dcd27c11f6058cf2))

## [6.16.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.15.1...v6.16.0) (2026-09-24)


### Features

* **cli:** warn on guest commands named like host ops ([d93ce2e](https://github.com/PortakiApp/portaki-sdk/commit/d93ce2ec9d0b73147a47935e4378e5aa954c18b9))
* **sdk:** opt-in guest flag on queries and commands ([c70bc27](https://github.com/PortakiApp/portaki-sdk/commit/c70bc272c99a90c1935393096a584dc783b6b385))

## [6.15.1](https://github.com/PortakiApp/portaki-sdk/compare/v6.15.0...v6.15.1) (2026-09-24)


### Bug Fixes

* **sdk:** derive ctx.guest from caller, not stay ([f362be5](https://github.com/PortakiApp/portaki-sdk/commit/f362be521ed18dd6e800a2552f485c250d86e884))

## [6.15.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.14.0...v6.15.0) (2026-09-24)


### Features

* **manifest:** publish a version changelog ([71b96c9](https://github.com/PortakiApp/portaki-sdk/commit/71b96c90cd1686a21fe27f21b89767bc3e1e1cb3))

## [6.14.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.13.0...v6.14.0) (2026-09-24)


### Features

* **manifest:** declare the modules a module feeds ([2eac50e](https://github.com/PortakiApp/portaki-sdk/commit/2eac50ea369c35642cdcf8ffa35123ad46b9e78f))

## [6.13.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.12.0...v6.13.0) (2026-09-24)


### Features

* **cli:** publish committed previews as a layer ([d7656a0](https://github.com/PortakiApp/portaki-sdk/commit/d7656a0cd35d929ec1881a47dbcc1253c9a864d0))
* **schema:** enumerate host surface types ([9c74e06](https://github.com/PortakiApp/portaki-sdk/commit/9c74e061fec18b6855880256ac503eef315b1714))
* **sdk:** add stats, timeline, publish contracts ([8e18549](https://github.com/PortakiApp/portaki-sdk/commit/8e18549f33b534d7309421f9960881dccc590cc3))
* **sdui:** add EditableList and FeedItem ([a672dcf](https://github.com/PortakiApp/portaki-sdk/commit/a672dcfd9132a98ff096c119988f2b8d3f41b964))
* **sdui:** add ToggleRow description ([16d60fb](https://github.com/PortakiApp/portaki-sdk/commit/16d60fb3d63752744bc28f6f20ba573249dbd10c))
* **test-utils:** check stats/timeline contracts ([e38acae](https://github.com/PortakiApp/portaki-sdk/commit/e38acae805a98c338bb706b47e88060752226408))

## [6.12.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.11.0...v6.12.0) (2026-09-24)


### Features

* **cli:** send migrations bundle on dev deploy ([4d60fd2](https://github.com/PortakiApp/portaki-sdk/commit/4d60fd2df273cc6c380245d161cd95df497c0541))


### Bug Fixes

* **cli:** make sdk upgrade cover a whole monorepo ([a9b6145](https://github.com/PortakiApp/portaki-sdk/commit/a9b614522dfe9e4825b8ff526cc8cd6fe9ab8b91))
* **cli:** treat an already-published version as done ([a4f80cf](https://github.com/PortakiApp/portaki-sdk/commit/a4f80cf023880e380fc9696d84854cac91406710))

## [6.11.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.10.0...v6.11.0) (2026-09-24)


### Features

* **cli:** scaffold listing.json and ask in init ([d4610e0](https://github.com/PortakiApp/portaki-sdk/commit/d4610e060ad7651ff80d5df246a399d987697f06))
* **schema:** add listing.json schema and check ([bbd4586](https://github.com/PortakiApp/portaki-sdk/commit/bbd458679c15d711a46383cf07ad1be1add43b20))

## [6.10.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.9.0...v6.10.0) (2026-09-23)


### Features

* **cli:** send listing.json on every publish ([6029999](https://github.com/PortakiApp/portaki-sdk/commit/602999936bd405a2388d500a3cdb6548d16e8fef))

## [6.9.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.8.1...v6.9.0) (2026-09-23)


### Features

* **cli:** support monorepos and portaki link ([6ed4110](https://github.com/PortakiApp/portaki-sdk/commit/6ed4110b59733a01e17b7a70df3c52662aa2ff41))

## [6.8.1](https://github.com/PortakiApp/portaki-sdk/compare/v6.8.0...v6.8.1) (2026-09-23)


### Bug Fixes

* **cli:** carry built entities to sandbox manifest ([35abb02](https://github.com/PortakiApp/portaki-sdk/commit/35abb025477687d93c73f7750adaf2b027825f62))

## [6.8.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.7.0...v6.8.0) (2026-09-23)


### Features

* **sdui:** add Image size with a thumb variant ([3e92df0](https://github.com/PortakiApp/portaki-sdk/commit/3e92df0b69d614decd82c59f2dada76375f22aca))

## [6.7.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.6.0...v6.7.0) (2026-09-23)


### Features

* **sdk:** add guest:files permission and FileRef ([ecb1a19](https://github.com/PortakiApp/portaki-sdk/commit/ecb1a196f055ba3170ac40b849b268d4e094a09d))

## [6.6.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.5.0...v6.6.0) (2026-09-23)


### Features

* **sdui:** add Chart primitive ([e3e6b88](https://github.com/PortakiApp/portaki-sdk/commit/e3e6b88e64eb71390e441db4aff025a53d2ca188))

## [6.5.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.4.0...v6.5.0) (2026-09-21)


### Features

* **cli:** add sdk upgrade --dry-run ([19c4eb1](https://github.com/PortakiApp/portaki-sdk/commit/19c4eb1feaaf6b5810f18ed951db77a757b634f4))


### Bug Fixes

* **cli:** correct dev session busy messages ([60df1cd](https://github.com/PortakiApp/portaki-sdk/commit/60df1cd1fbcb7f39c6ee313b4e86f992b6d2fcf3))
* **cli:** serialise token refresh across processes ([1720b91](https://github.com/PortakiApp/portaki-sdk/commit/1720b91a6794c450526ddc69d0a1b584e173fcd0))

## [6.4.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.3.1...v6.4.0) (2026-09-21)


### Features

* **connectors:** add Tiqets nearby products client ([4fdfddf](https://github.com/PortakiApp/portaki-sdk/commit/4fdfddf1af96d04907a6ce82c140259d070d6475))

## [6.3.1](https://github.com/PortakiApp/portaki-sdk/compare/v6.3.0...v6.3.1) (2026-09-17)


### Bug Fixes

* **cli:** give every HTTP call a deadline ([fa3aad6](https://github.com/PortakiApp/portaki-sdk/commit/fa3aad682d85b387221c1de2c7a7c4ec37b63d3d))

## [6.3.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.2.0...v6.3.0) (2026-09-17)


### Features

* **cli:** run tests before publish ([43b0f07](https://github.com/PortakiApp/portaki-sdk/commit/43b0f0705d1494f85e7d18aba70ad18ce12f3ab8))
* **test-utils:** add module conformance battery ([d205b00](https://github.com/PortakiApp/portaki-sdk/commit/d205b0091b539bdf5606b831207b230b898bb8f8))

## [6.2.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.1.0...v6.2.0) (2026-09-17)


### Features

* **test-utils:** cover every primitive in assertions ([b8a1aa3](https://github.com/PortakiApp/portaki-sdk/commit/b8a1aa34c66884a7769950c536cbd18037b13d8b))


### Bug Fixes

* **schema:** define the operation that queries reference ([82bf779](https://github.com/PortakiApp/portaki-sdk/commit/82bf7794ce19e274f6054d413cd05ce2b4b1b242))

## [6.1.0](https://github.com/PortakiApp/portaki-sdk/compare/v6.0.0...v6.1.0) (2026-09-16)


### Features

* **cli:** publish the built operations ([e9ec48e](https://github.com/PortakiApp/portaki-sdk/commit/e9ec48e88c6dfa03c29db157bb13c50ad93601ff))

## [6.0.0](https://github.com/PortakiApp/portaki-sdk/compare/v5.1.0...v6.0.0) (2026-09-15)


### ⚠ BREAKING CHANGES

* **context:** StayContext has new fields; struct literals must add ..StayContext::default().

### Features

* **context:** add stay details and guest contact permission ([ef090f2](https://github.com/PortakiApp/portaki-sdk/commit/ef090f29d78f387849c0a88be72b98057f9ff0e7))


### Bug Fixes

* **deps:** update rustls for RUSTSEC-2026-0285 ([f9b844c](https://github.com/PortakiApp/portaki-sdk/commit/f9b844c2e04da743d6f6ebb56adf5a407f9c28fb))

## [5.1.0](https://github.com/PortakiApp/portaki-sdk/compare/v5.0.0...v5.1.0) (2026-09-14)


### Features

* **email:** check platform limits before sending ([aaecd6d](https://github.com/PortakiApp/portaki-sdk/commit/aaecd6d0a619c4b310472b9bf69a759ca81600dd))
* **limits:** mirror the platform limits contract ([e9f5133](https://github.com/PortakiApp/portaki-sdk/commit/e9f5133f38957e2f994bd66b8599a047714f71f7))


### Bug Fixes

* **cli:** stop publish version tests racing on the env ([135e49e](https://github.com/PortakiApp/portaki-sdk/commit/135e49e0fe3c56c13007a8754225579e0176d017))


### Reverts

* mirror the platform limits contract ([6b41268](https://github.com/PortakiApp/portaki-sdk/commit/6b41268d03f761cd4666cacdfc41a0bcaa5704cb))

## [5.0.0](https://github.com/PortakiApp/portaki-sdk/compare/v4.1.0...v5.0.0) (2026-09-13)


### ⚠ BREAKING CHANGES

* **capability:** CapabilityId::IcalImport, CapabilityId::IcalExport and the core::ICAL_IMPORT / core::ICAL_EXPORT constants are gone. The enum mirrors the Java catalog, which drops them in the same release.

### Features

* **capability:** add core.modules.scheduled_sync ([ebe13d4](https://github.com/PortakiApp/portaki-sdk/commit/ebe13d4e9acd0b8d825b1abf246147b88a525916))
* **capability:** drop the iCal capability ids ([96d7ad7](https://github.com/PortakiApp/portaki-sdk/commit/96d7ad7d3c24019fa236faef68e99dd725fcdae7))

## [4.1.0](https://github.com/PortakiApp/portaki-sdk/compare/v4.0.0...v4.1.0) (2026-09-12)


### Features

* **cli:** add portaki dev --forget ([e462051](https://github.com/PortakiApp/portaki-sdk/commit/e4620511c293404e906a647b2e7502206c21faa9))
* **contracts:** describe the types the primitives only name ([f841209](https://github.com/PortakiApp/portaki-sdk/commit/f8412098e30f13931f87ad7eb73333d9036613b4))


### Bug Fixes

* **cli:** point both ways when the SDK versions disagree ([02b755c](https://github.com/PortakiApp/portaki-sdk/commit/02b755cdc35e65e61e1035a875b0ea3dcb8b73b2))

## [4.0.0](https://github.com/PortakiApp/portaki-sdk/compare/v3.2.0...v4.0.0) (2026-09-12)


### ⚠ BREAKING CHANGES

* **sdui:** BottomTabBar.tabs and Map.clustering go from serde_json::Value to Vec<TabBarItem> and MapClustering. A module building them by hand keeps working — the wire shape is unchanged.

### Features

* **cli:** add portaki check, the gate CI runs ([0f838d3](https://github.com/PortakiApp/portaki-sdk/commit/0f838d339104fe1522060a91d8b26a1f9efb157a)), closes [#120](https://github.com/PortakiApp/portaki-sdk/issues/120)
* **cli:** add portaki connectors, and make lint keep its word ([1340c62](https://github.com/PortakiApp/portaki-sdk/commit/1340c629cd9d295cd22619a21fb91722f3485648)), closes [#121](https://github.com/PortakiApp/portaki-sdk/issues/121)
* **cli:** give the scaffold a settings round trip ([7d8a33d](https://github.com/PortakiApp/portaki-sdk/commit/7d8a33da4277726cf3a0a7053f9c37eedcf67c75))
* **cli:** show a module's log lines in the trace ([e5b08e0](https://github.com/PortakiApp/portaki-sdk/commit/e5b08e07f5bd993731e80f47a3bac3332502ad3f))
* **sdui:** declare what the booklet actually renders ([3aafdb1](https://github.com/PortakiApp/portaki-sdk/commit/3aafdb1075d54751857f28e4e41a8c6b9c96a08d))
* **test-utils:** let a connector fail, and record what was sent ([035de27](https://github.com/PortakiApp/portaki-sdk/commit/035de2756a58782dc1744dc1ec5686f385a375e7)), closes [#119](https://github.com/PortakiApp/portaki-sdk/issues/119)


### Bug Fixes

* **cli:** embed the init templates in the binary ([9592d94](https://github.com/PortakiApp/portaki-sdk/commit/9592d94587a02cc77a371255c0d9973b6c2c2539)), closes [#113](https://github.com/PortakiApp/portaki-sdk/issues/113)
* **cli:** English help, and a registry the author owns ([b09b58f](https://github.com/PortakiApp/portaki-sdk/commit/b09b58fc4bfd11d6178ccee43c37531da188b766)), closes [#118](https://github.com/PortakiApp/portaki-sdk/issues/118)
* **cli:** look for the wasm of the profile just built ([c70a826](https://github.com/PortakiApp/portaki-sdk/commit/c70a826922d36accc16a15742c941b4b1d392969)), closes [#117](https://github.com/PortakiApp/portaki-sdk/issues/117)
* **cli:** make the dry run check what the push would send ([d9db0a6](https://github.com/PortakiApp/portaki-sdk/commit/d9db0a6161b6dc495031296575a92b5c45f398d0)), closes [#132](https://github.com/PortakiApp/portaki-sdk/issues/132)
* **cli:** make the scaffold build, test and deploy ([e3e99b6](https://github.com/PortakiApp/portaki-sdk/commit/e3e99b6992a3dfb53ede4a5567fea75782204045)), closes [#114](https://github.com/PortakiApp/portaki-sdk/issues/114)
* **cli:** print the catalogue of the linked SDK ([5307e1c](https://github.com/PortakiApp/portaki-sdk/commit/5307e1c03805b0e0355a1dd85e98e6353548c517))
* **cli:** scaffold into a directory that already exists ([4900e5f](https://github.com/PortakiApp/portaki-sdk/commit/4900e5f9fed929d88cb3f42478dc6c248a694933)), closes [#115](https://github.com/PortakiApp/portaki-sdk/issues/115)
* **macros:** emit the field type, not the whole field ([8286b48](https://github.com/PortakiApp/portaki-sdk/commit/8286b48ef26b4bd6db6e193fb61661f846d2542f)), closes [#116](https://github.com/PortakiApp/portaki-sdk/issues/116)

## [3.2.0](https://github.com/PortakiApp/portaki-sdk/compare/v3.1.1...v3.2.0) (2026-09-11)


### Features

* **sdk:** add a secondary tone ([6109362](https://github.com/PortakiApp/portaki-sdk/commit/61093622bbb31ef9de35ff825de13a4409ad78cc))
* **sdk:** add named swatches for content colors ([9d43196](https://github.com/PortakiApp/portaki-sdk/commit/9d431963362e2f6f265ed6d4e9b3d56ab117c2ed))

## [3.1.1](https://github.com/PortakiApp/portaki-sdk/compare/v3.1.0...v3.1.1) (2026-09-11)


### Bug Fixes

* **cli:** don't blame an upgrade for checks already failing ([7f232fc](https://github.com/PortakiApp/portaki-sdk/commit/7f232fc2105e590b858fc2d0fbcb342d5922881c))
* **cli:** report the resolved SDK after an upgrade ([361b3c7](https://github.com/PortakiApp/portaki-sdk/commit/361b3c7891effff098bcea53fdfcaf6ab205b1eb))

## [3.1.0](https://github.com/PortakiApp/portaki-sdk/compare/v3.0.1...v3.1.0) (2026-09-11)


### Features

* **cli:** add portaki sdk upgrade ([1f80687](https://github.com/PortakiApp/portaki-sdk/commit/1f80687e785d58bfa790237de6d99b8b67730804))
* **sdk:** describe operation arguments with #[params] ([c46d211](https://github.com/PortakiApp/portaki-sdk/commit/c46d2117058267075da513fa3f3f80aec85b94b8))


### Bug Fixes

* **cli:** build the manifest from the latest emissions ([6701a4a](https://github.com/PortakiApp/portaki-sdk/commit/6701a4a7e8f0ec13a82855b7289ea1313704b920))

## [3.0.1](https://github.com/PortakiApp/portaki-sdk/compare/v3.0.0...v3.0.1) (2026-09-11)


### Bug Fixes

* **cli:** send built operations to the sandbox ([f5f47b3](https://github.com/PortakiApp/portaki-sdk/commit/f5f47b317ee0582297489e3934295b84d3098749))

## [3.0.0](https://github.com/PortakiApp/portaki-sdk/compare/v2.6.0...v3.0.0) (2026-09-10)


### ⚠ BREAKING CHANGES

* **cli:** needs a platform serving /dev/v1/dev-watch. Against an older one the account-wide lease is unavailable and only the local lock applies.

### Bug Fixes

* **cli:** take the dev session lease from devapi ([5406a12](https://github.com/PortakiApp/portaki-sdk/commit/5406a12a9febff1d0b79a83e0944e1181ac02804))

## [2.6.0](https://github.com/PortakiApp/portaki-sdk/compare/v2.5.0...v2.6.0) (2026-09-10)


### Features

* **cli:** tenir la session --watch au nom du compte ([e343f80](https://github.com/PortakiApp/portaki-sdk/commit/e343f808cd8489d25f492a11d63dba8653efbb5e))
* **cli:** une seule session --watch a la fois ([70ba552](https://github.com/PortakiApp/portaki-sdk/commit/70ba552ad07a580f4304ed30ae14357e7beffee8))


### Bug Fixes

* **cli:** logout ferme la session sur la plateforme aussi ([1cb5e22](https://github.com/PortakiApp/portaki-sdk/commit/1cb5e22693c2401b8d60d3b9e59177de9d1c2990))
* **cli:** refuser de republier avant de pousser, pas apres ([4e75d27](https://github.com/PortakiApp/portaki-sdk/commit/4e75d2744ac5691e3feae9e2c6840cf6d95a7c58))
* **cli:** un dev ponctuel prend la place, lui aussi ([1cf1f7b](https://github.com/PortakiApp/portaki-sdk/commit/1cf1f7b27950f3220323f25fe654e969c7312744))
* **cli:** un refus qui dit ce qui manque, et ou le lire ([7845d8c](https://github.com/PortakiApp/portaki-sdk/commit/7845d8cd65e19d2be90a1f2319e9b60be6c2affd))

## [2.5.0](https://github.com/PortakiApp/portaki-sdk/compare/v2.4.0...v2.5.0) (2026-09-10)


### Features

* **cli:** dire qu'une version plus recente existe ([abd7688](https://github.com/PortakiApp/portaki-sdk/commit/abd7688e01ec51aad9bfc343b84867a616007691))


### Bug Fixes

* **cli:** une URL de plateforme vide vaut « non definie » ([3dcc12e](https://github.com/PortakiApp/portaki-sdk/commit/3dcc12e2c4613ad7b8960ea6cd11ffe6c0ce08c0))

## [2.4.0](https://github.com/PortakiApp/portaki-sdk/compare/v2.3.0...v2.4.0) (2026-09-10)


### Features

* **cli:** --plain, une sortie faite pour etre lue par un programme ([dc1aa9b](https://github.com/PortakiApp/portaki-sdk/commit/dc1aa9bb3b8f6f7334d6e04ca109130d7c1761b7))
* **cli:** le point en vert, et de l'air au-dessus du logo ([2146ad0](https://github.com/PortakiApp/portaki-sdk/commit/2146ad0ec0b5845424b26903d054f31837ae88b2))
* **cli:** portaki ci info, l'identite du module ([4019c44](https://github.com/PortakiApp/portaki-sdk/commit/4019c445640d8939fccf6449ab434370a0b91c24))
* **cli:** portaki ci, ce qu'un workflow faisait en bash ([b70990f](https://github.com/PortakiApp/portaki-sdk/commit/b70990f31992026a9387a9e0f924389e7c7ad35a))
* **sdk:** declarer ce que la plateforme retire ([cd1116e](https://github.com/PortakiApp/portaki-sdk/commit/cd1116e3f9c08a254a90328383e22da9b29c3478))


### Bug Fixes

* **cli:** lint refuse une crate et un manifeste qui divergent ([2de8657](https://github.com/PortakiApp/portaki-sdk/commit/2de8657feb7844a09f4210b5047296c3f20972d6))
* **template:** un module scaffolde qui compile hors du depot ([b5c3704](https://github.com/PortakiApp/portaki-sdk/commit/b5c3704c335bb269d04d6fca719c3ef1f723f503))

## [2.3.0](https://github.com/PortakiApp/portaki-sdk/compare/v2.2.0...v2.3.0) (2026-09-09)


### Features

* **cli:** le logo de la marque, en bas de casse ([c2ed131](https://github.com/PortakiApp/portaki-sdk/commit/c2ed13131e4b4665b2c432330c3ed2ac6bccebd8))


### Bug Fixes

* **cli:** transporter les surfaces emises par le build ([c17257a](https://github.com/PortakiApp/portaki-sdk/commit/c17257aaea0477f29ee3b89a84115d5232f984f0))

## [2.2.0](https://github.com/PortakiApp/portaki-sdk/compare/v2.1.1...v2.2.0) (2026-09-09)


### Features

* **cli:** `portaki login` annonce la machine qui demande ([b0d5cc0](https://github.com/PortakiApp/portaki-sdk/commit/b0d5cc09afc844e321ab759944af918ef8d30554))
* **cli:** annoncer la publication au registre ([a7715d8](https://github.com/PortakiApp/portaki-sdk/commit/a7715d80783b223aacef99bdd9f28621c2c6cb0b))
* **cli:** annoncer une version deja sur GHCR ([90cd7b8](https://github.com/PortakiApp/portaki-sdk/commit/90cd7b8d2598fee4f8750fd6be6511b9bff071d5))
* **cli:** demander un scope par geste, pas un fourre-tout ([6374b58](https://github.com/PortakiApp/portaki-sdk/commit/6374b58463e67cc78b022e4f3fcf4e2be709261f))
* **cli:** dire ce que fait chaque commande ([25dc59c](https://github.com/PortakiApp/portaki-sdk/commit/25dc59c1e01184166d8142f942f1d6d783d1adf6))
* **cli:** portaki dev builds, deploys and shows the run ([ec4cdce](https://github.com/PortakiApp/portaki-sdk/commit/ec4cdce2de0a71e1870ee9d44e2ebdd93c140eaa))
* **cli:** portaki login stores the token in the system keychain ([28c83aa](https://github.com/PortakiApp/portaki-sdk/commit/28c83aaeefa4f145bbdf599828ecf3d204062344))
* **cli:** publier depuis une CI sans secret ([23615f2](https://github.com/PortakiApp/portaki-sdk/commit/23615f26f133244853bf39c50e84093ab46cf406))
* **cli:** ranger les identifiants dans un fichier ([212d08a](https://github.com/PortakiApp/portaki-sdk/commit/212d08ad461c18ba133de73df25d1f2989bcb06b))
* **cli:** repondre « laquelle ? » au lieu de refuser ([78d3afa](https://github.com/PortakiApp/portaki-sdk/commit/78d3afa7557ca6028f98a347a5949b3039e3655e))
* **cli:** tamponner la version SDK liee au build ([08ec4bd](https://github.com/PortakiApp/portaki-sdk/commit/08ec4bd95ca8454ef6df99594a742b717fba2747))
* **cli:** un logo, et ce qui protege le projet ([51b3f43](https://github.com/PortakiApp/portaki-sdk/commit/51b3f43ac749698c23e7f16d7f4aa82d814a6ca5))
* **connectors:** add OpenAgenda nearby events client ([ab53d1f](https://github.com/PortakiApp/portaki-sdk/commit/ab53d1f9c2a1f66170905c86a012f1fd47fcd123))
* **context:** expose stay booking_channel to modules ([3ac7d48](https://github.com/PortakiApp/portaki-sdk/commit/3ac7d4816740a87da607eaec0dbcd38f42c3fc78))
* **contracts:** add booking channel vocabulary ([6e84543](https://github.com/PortakiApp/portaki-sdk/commit/6e845434dc761e912bb0ba747f05eaa245495da2))
* **contracts:** add shared StayImportRow shape ([c695a53](https://github.com/PortakiApp/portaki-sdk/commit/c695a539749830d7785e9328f6d7ac1bfe86c4f8))
* **host:** add host::notify + core.host.notifications capability ([a3b8715](https://github.com/PortakiApp/portaki-sdk/commit/a3b87157cc14acde7553892b2049589f9045743e))
* **schema:** add maturity and sortOrder fields ([411e626](https://github.com/PortakiApp/portaki-sdk/commit/411e62640a08cb2c6b2567ffed41b2bfbaa7eb87))
* **schema:** declare module permissions, rename SDK field ([f588b92](https://github.com/PortakiApp/portaki-sdk/commit/f588b92010e005dc2edf527ae8cc4c102cfee82b))
* **sdui:** add optional blurHash to Image ([5c4ce59](https://github.com/PortakiApp/portaki-sdk/commit/5c4ce598137e840390413ab710c95cec36717b0b))


### Bug Fixes

* **cli:** --watch surveille aussi le manifeste ([0d5aaaf](https://github.com/PortakiApp/portaki-sdk/commit/0d5aaaf3023e146bc6a314db09c2ac3e9db24743))
* **cli:** lire les reponses de devapi en camelCase ([54eba86](https://github.com/PortakiApp/portaki-sdk/commit/54eba86def30353ac87fd2d293ae9906eca9623a))
* **cli:** portaki dev ignorait PORTAKI_API_URL ([85fe671](https://github.com/PortakiApp/portaki-sdk/commit/85fe671a2575f402aa098f2afa2670c6eadbeb48))
* **cli:** portaki dev sur un module au nom composé ([c23f144](https://github.com/PortakiApp/portaki-sdk/commit/c23f144bdfae182dfeae728b417821bbfb91948b))
* **cli:** portaki dev tamponne la version du SDK ([505ab78](https://github.com/PortakiApp/portaki-sdk/commit/505ab7885329df7a7c3731b18b3574910cebbf66))
* **cli:** portaki nu ouvre l'aide, pas une croix ([b8f84cb](https://github.com/PortakiApp/portaki-sdk/commit/b8f84cb046e893d2a82922714cb8bc86b232048b))
* **cli:** read the platform envelope, renew on 401 ([f00bbcc](https://github.com/PortakiApp/portaki-sdk/commit/f00bbcc334c196cf58cc78a3dbb7cdc54ae8dd20))
* **cli:** une seule croix par echec ([f730c79](https://github.com/PortakiApp/portaki-sdk/commit/f730c79f48106837fa46b1f04c51303a9331b1ef))
* **deps:** update rust crate extism-pdk to 1.4.1 ([440ca31](https://github.com/PortakiApp/portaki-sdk/commit/440ca31322af04242dc0fe13e2bf290b7cb9004e))
* **deps:** update rust crate inventory to 0.3.24 ([706e9ec](https://github.com/PortakiApp/portaki-sdk/commit/706e9eccd83c705b4d2088d23bef17609e2f8c84))
* **deps:** update rust crate proc-macro2 to 1.0.107 ([8961164](https://github.com/PortakiApp/portaki-sdk/commit/896116410758a7c8e56f8bc7eeb3f65f7e3cb196))
* **deps:** update rust crate quote to 1.0.47 ([e07b7f8](https://github.com/PortakiApp/portaki-sdk/commit/e07b7f8637bc29f74433b01a443d27e98035b7f5))
* **deps:** update rust crate syn to 2.0.119 ([d0c2e85](https://github.com/PortakiApp/portaki-sdk/commit/d0c2e850747936619a48e46f885f50d230c25d0e))

## [Unreleased]

### Features

* **contracts:** add `booking_channel` — canonical `BookingChannel` /
  `ChannelSignal` vocabulary answering *who sold the stay* (vocabulary only, no
  decision table; behavioural attributes stay on the gateway)
* **contracts:** add `stay_import::StayImportRow` — canonical import row shape
  for `ModuleGatewayStayImportAdapter`, now carrying `bookingChannel` /
  `bookingChannelSignal` on every row
* **sdui:** add optional `icon` on `ToggleRow` (leading icon token)
* **sdui:** add `IndexedInput` (index + optional checkbox + text field tile)
* **sdui:** add `Grid.minColumnWidth` for auto-fit host grids

## [2.1.1] — 2026-07-25

### Features

* **email:** `LocalizedEmailText` multi-locale (`translations` map) + `resolve` /
  `from_i18n_key` helpers with guestLang → tag → en → fr fallback (wire-compatible
  with `{fr,en}`)

## [2.1.0](https://github.com/PortakiApp/portaki-sdk/compare/v2.0.1...v2.1.0) (2026-07-23)


### ⚠ BREAKING CHANGES

* **ids:** boundary builders no longer accept bare `&str` / `String` where a
  typed id exists. Use [`SurfaceId`], [`OperationName`], [`ModuleId`],
  [`EventType`], [`CapabilityId`], [`NavigateTarget`].
* **action:** `Action::command(module_id, name, args)` takes `&ModuleId` +
  [`OperationName`] (not `impl Into<String>`).
* **action:** `Action::open_overlay(..., surface_render, ...)` takes
  [`SurfaceId`] only.
* **action:** `Action::navigate(to, params)` takes
  [`NavigateTarget`] / [`SurfaceId`] (via `From`) — not free `String`.
  Dynamic shell routes use `NavigateTarget::path(...)`.
* **action:** `Action::emit(event, payload)` takes [`EventType`] only.
* **surface:** `Surface::with_id` takes [`SurfaceId`] only.
* **host:** `events::emit` takes [`EventType`] only.
* **host:** `module::list_by_capability` and `capabilities::has` take
  [`CapabilityId`] only.
* **context:** `Context::has_capability` takes [`CapabilityId`] only;
  `Context::module_id` is [`ModuleId`].
* **ids:** removed `From<&str>` / `From<String>` for [`ModuleId`]. Construct
  with `ModuleId::new` / `ModuleId::from_static` at declaration / test sites.

### Features

* **ids:** newtypes [`SurfaceId`], [`OperationName`], [`ModuleId`],
  [`EventType`] (serde string wire) plus
  `define_surface_ids!` / `define_operation_names!` / `define_event_types!`
* **ids:** shared booklet conventions under [`ids::convention`]
  (`HOME_CARD`, `EXPLORE_DETAIL`, `HOST_MAIN`)
* **action:** [`NavigateTarget`] (`Surface` | `Path`) for typed navigation
* **contracts:** SDK-owned cross-module catalogs —
  `contracts::smart_lock` (capability + `unlock` / `getGuestCredential`),
  `contracts::shell::SURFACE_INPUT`, `contracts::platform::BOOKING_CONFIRMED`
* **macros:** `#[surface]` / `#[command]` / `#[query]` / `#[event_handler]`
  accept `Type::new("…")` wire literals in addition to bare `"…"`

### Documentation

* **docs:** [typed-ids.md](docs/typed-ids.md) — declare once, typed consts at
  every use site
* **docs:** [module-layout.md](docs/module-layout.md) — SDK crate modules
  and Wasm module `guest/` / `host/` / `connectors` / `ids` conventions
* **templates:** empty-module ships `ids.rs` + layout notes aligned with
  guest/host/`ids` conventions

### Refactor

* **organization:** default module template splits guest / host surfaces and
  documents `ids.rs` catalogs (see module-layout)

## [2.0.1](https://github.com/PortakiApp/portaki-sdk/compare/v2.0.0...v2.0.1) (2026-07-23)


### Features

* **action:** `Action::command` takes `impl Serialize` (typed DTOs / [`EmptyArgs`])
* **action:** add [`EmptyArgs`] (`{}`) and [`json_value`] for navigate/emit payloads

## [2.0.0](https://github.com/PortakiApp/portaki-sdk/compare/v1.0.0...v2.0.0) (2026-07-23)


### ⚠ BREAKING CHANGES

* **sdui:** generated primitive props are typed (`String`, `bool`, `f64`/`u32`,
  `Action`, closed enums, nested structs). Scalar / action setters no longer
  accept `serde_json::Value` — drop `json!` on the common authoring path.
* **capability:** `capability::*` constants are now [`CapabilityId`] (serde
  string wire). `Context::with_capabilities` takes `&[CapabilityId]`. Manifest
  `capabilities.required` / `optional[].id` / `provided` deserialize as
  `CapabilityId`.
* **action:** `Action::OpenOverlay.presentation` is [`OverlayPresentation`]
  (not a raw string). Prefer `Action::open_overlay(...)`.
* **action:** `Action::OpenOverlay.args` is [`OverlayArgs`] (not
  `serde_json::Value`). Prefer `OverlayArgs::new().icon(...).title(...)`.
* **email:** guest-stay modules should filter on [`EmailTemplateKey`] instead of
  ad-hoc template strings.

### Features

* **capability:** add closed `CapabilityId` catalog with `as_str` / `FromStr`
* **email:** add `EmailTemplateKey`, `EmailContextArgs`, contribution docs
* **sdui:** typed codegen from `sdui_primitives.json` (`fields` map)
* **sdui:** nested types — `MapViewport`, `MapMarker`, `ChoiceOption`,
  `TemperatureUnit`, `RichTextDoc`, animation / visibility enums
* **action:** `OverlayPresentation`, `OverlayArgs`, `Action::open_overlay`

## [1.0.0](https://github.com/PortakiApp/portaki-sdk/compare/v0.2.1...v1.0.0) (2026-07-21)


### ⚠ BREAKING CHANGES

* **sdk:** host::credentials, images, notifications, repo::update,

### Features

* **capability:** add ai.guest.assistant ([2175387](https://github.com/PortakiApp/portaki-sdk/commit/2175387fc8f9123ff7565c400f28d37315b232f7))
* **cli:** emit operations.bundle v2 schema ([9b66db3](https://github.com/PortakiApp/portaki-sdk/commit/9b66db3bf96f4a7a85da47b6f96fd8db2bcfba5a))
* **connectors:** enrich OpenWeather current and forecast ([7b7f745](https://github.com/PortakiApp/portaki-sdk/commit/7b7f745c6645812bea9a05bef6b4043226ecb7e1))
* **connectors:** expose precip chance and wind speed ([78f7f85](https://github.com/PortakiApp/portaki-sdk/commit/78f7f85630cffdb4cf2f8257d75f14c7eb93031a))
* **sdk:** add provided caps and listByCapability ([c81a1b7](https://github.com/PortakiApp/portaki-sdk/commit/c81a1b75c9de9f84b72c08ddb70414a69ab25153))
* **sdk:** add StayContext for guest reveal ([c83d079](https://github.com/PortakiApp/portaki-sdk/commit/c83d07977c95f19d38ae496c1cb8f602d15f6f3a))
* **sdk:** pass host params as Context.input ([f8c8273](https://github.com/PortakiApp/portaki-sdk/commit/f8c82732933ebfb3ae8fc82af10c6fd5ca11777d))
* **sdk:** remove stub host APIs ([6f271f5](https://github.com/PortakiApp/portaki-sdk/commit/6f271f5fc95f6e47fe3e0751c38046e89f592aae))
* **sdui:** add Card.subtitle and ChoiceList.layout ([6bfed5e](https://github.com/PortakiApp/portaki-sdk/commit/6bfed5e953f981cce0e20dca1831d81dfb2a2674))
* **sdui:** add host form primitives ([da8e9fb](https://github.com/PortakiApp/portaki-sdk/commit/da8e9fbdb8f8b29e87844db4390a8afa5c1d06e2))
* **sdui:** add Stack/Grid/Card layout fields ([d757331](https://github.com/PortakiApp/portaki-sdk/commit/d757331e779cac137ece3cb48859b9aa51eb68e9))
* **sdui:** extend guest primitives for booklet redesign ([a80793f](https://github.com/PortakiApp/portaki-sdk/commit/a80793f1e3d72aeae6e903c1263ae39fe9242043))


### Bug Fixes

* **connectors:** use checked_div for humidity avg ([8ee2291](https://github.com/PortakiApp/portaki-sdk/commit/8ee2291f10f58cf3c617544436749f63109644f6))
* **wasm:** read property lat/lng from configJson ([c93479d](https://github.com/PortakiApp/portaki-sdk/commit/c93479d7ad22f71c047ac5c6d12b5b895228d14d))

## [0.2.1](https://github.com/PortakiApp/portaki-sdk/compare/v0.2.0...v0.2.1) (2026-07-15)


### Bug Fixes

* **publish:** drop sdk↔test-utils publish cycle ([0eb8e16](https://github.com/PortakiApp/portaki-sdk/commit/0eb8e1634600e6ccb905ecd4ce6feffcbed740d2))

## [0.2.0](https://github.com/PortakiApp/portaki-sdk/compare/v0.1.0...v0.2.0) (2026-07-15)


### Features

* **host:** add module.status readiness snapshot ([4ca2e6b](https://github.com/PortakiApp/portaki-sdk/commit/4ca2e6b56a50b2286f710bc780b47f54e4969faa))


### Bug Fixes

* **ci:** rustfmt auth + add quality and release-please ([5b0038a](https://github.com/PortakiApp/portaki-sdk/commit/5b0038af6624514d86b9b61999cf3a7a6987c6f3))
* **deps:** drop invalid Renovate rustMonorepo preset ([65b6357](https://github.com/PortakiApp/portaki-sdk/commit/65b63573bd2474c56a4a6a3a63bf323e9a1d2f25))
* **docs:** indent rustdoc list continuation for clippy ([bb88ee5](https://github.com/PortakiApp/portaki-sdk/commit/bb88ee571e6ed7616df5f4372767a8aff5125a73))

## [0.1.0]

### Features

- Initial open-source SDK workspace (host functions, SDUI, connectors, CLI)
- `host::module::status` readiness snapshot for Wasm modules
