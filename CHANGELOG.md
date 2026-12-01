# Changelog

## Unreleased

### Features

* **epic-orchestrator:** read Jira epics through built-in REST and give workers an issue command. Jira credentials now come only from environment variables; jira-cli config and keyring fallbacks were dropped.

## [10.7.0](https://github.com/Falconiere/toolu/compare/v10.6.1...v10.7.0) (2026-12-01)


### Features

* **git-better:** prefer Worktrunk for parallel task worktrees ([#945](https://github.com/Falconiere/toolu/issues/945)) ([38cfc82](https://github.com/Falconiere/toolu/commit/38cfc820f557ec360f1a03f81679d325e4be9860))

## [10.6.1](https://github.com/Falconiere/toolu/compare/v10.6.0...v10.6.1) (2026-12-01)


### Bug Fixes

* **ci:** retry stale Minisign asset downloads in release workflows ([#943](https://github.com/Falconiere/toolu/issues/943)) ([3b8b717](https://github.com/Falconiere/toolu/commit/3b8b71790cda29ec0108e541b3498a753f542a73))
* **epic:** unblock job admission and cleanup retries ([#942](https://github.com/Falconiere/toolu/issues/942)) ([1c10b70](https://github.com/Falconiere/toolu/commit/1c10b705f715cf3c0d944dd6a0c1af473edec24e)), closes [#936](https://github.com/Falconiere/toolu/issues/936) [#896](https://github.com/Falconiere/toolu/issues/896) [#887](https://github.com/Falconiere/toolu/issues/887)

## [10.6.0](https://github.com/Falconiere/toolu/compare/v10.5.0...v10.6.0) (2026-11-30)


### Features

* make Git checks advisory and preserve worker identity ([#937](https://github.com/Falconiere/toolu/issues/937)) ([ab30ab2](https://github.com/Falconiere/toolu/commit/ab30ab2a7ae468c97af949b1b29a803954e53081)), closes [#932](https://github.com/Falconiere/toolu/issues/932) [#933](https://github.com/Falconiere/toolu/issues/933) [#934](https://github.com/Falconiere/toolu/issues/934) [#935](https://github.com/Falconiere/toolu/issues/935) [#938](https://github.com/Falconiere/toolu/issues/938)


### Bug Fixes

* **installer:** refresh expired release asset downloads ([#941](https://github.com/Falconiere/toolu/issues/941)) ([7cdd79e](https://github.com/Falconiere/toolu/commit/7cdd79e5363bec9dc22b95e9e85ecf40ef1396f6))

## [10.5.0](https://github.com/Falconiere/toolu/compare/v10.4.0...v10.5.0) (2026-11-29)


### Features

* **mux:** add Rex as a pinned pane manager ([#929](https://github.com/Falconiere/toolu/issues/929)) ([43e7243](https://github.com/Falconiere/toolu/commit/43e7243078ca4fc1c5619777a3c3772e02a3bea4))

## [10.4.0](https://github.com/Falconiere/toolu/compare/v10.3.0...v10.4.0) (2026-11-25)


### Features

* **workflows:** defer quality gates to delivery ([#927](https://github.com/Falconiere/toolu/issues/927)) ([f47e079](https://github.com/Falconiere/toolu/commit/f47e079622679b614478570c94cde8dcead2067f))

## [10.3.0](https://github.com/Falconiere/toolu/compare/v10.2.0...v10.3.0) (2026-11-23)


### Features

* **settings:** keep edited settings across versions ([#924](https://github.com/Falconiere/toolu/issues/924)) ([0ecfa0c](https://github.com/Falconiere/toolu/commit/0ecfa0c966a6625bc4f7513a96d905d8fa380e7e))


### Bug Fixes

* **runtime:** repair the settings migration release gate ([#926](https://github.com/Falconiere/toolu/issues/926)) ([99e3c73](https://github.com/Falconiere/toolu/commit/99e3c738affce290d9a20f434c14b7acf636642e))

## [10.2.0](https://github.com/Falconiere/toolu/compare/v10.1.1...v10.2.0) (2026-11-21)


### Features

* **git-better:** read stacked PRs against their parent ([#922](https://github.com/Falconiere/toolu/issues/922)) ([e1901b5](https://github.com/Falconiere/toolu/commit/e1901b541dad14024168c5997e1a9e8c7e6ebb6a))

## [10.1.1](https://github.com/Falconiere/toolu/compare/v10.1.0...v10.1.1) (2026-11-18)


### Bug Fixes

* **plugins:** offer Grok when grok is on PATH ([#916](https://github.com/Falconiere/toolu/issues/916)) ([3f37745](https://github.com/Falconiere/toolu/commit/3f37745f9dadbd2d304f23b9ba977e54a9dd9333))

## [10.1.0](https://github.com/Falconiere/toolu/compare/v10.0.0...v10.1.0) (2026-11-18)


### Features

* **epic:** activate toolu hooks for Grok workers ([#914](https://github.com/Falconiere/toolu/issues/914)) ([85bffa5](https://github.com/Falconiere/toolu/commit/85bffa55202e2d78124707bff91e7b2c64cd043d))
* **qwen:** add Qwen Code plugin host support ([#913](https://github.com/Falconiere/toolu/issues/913)) ([14ea2e3](https://github.com/Falconiere/toolu/commit/14ea2e3c6a9a19754b8b1b9f3ea714c5afbf7ca7))

## [10.0.0](https://github.com/Falconiere/toolu/compare/v9.1.0...v10.0.0) (2026-11-16)


### ⚠ BREAKING CHANGES

* **sandbox:** remove the sandbox plugin ([#904](https://github.com/Falconiere/toolu/issues/904))

### Features

* **epic:** add a dashboard sidebar, views and worker page ([#901](https://github.com/Falconiere/toolu/issues/901)) ([baf5db4](https://github.com/Falconiere/toolu/commit/baf5db4a7488dd34ce5a25c4eded1086f692a8c8))
* **epic:** apply a scope-preserving size split without a person ([#911](https://github.com/Falconiere/toolu/issues/911)) ([b58e4e4](https://github.com/Falconiere/toolu/commit/b58e4e494917a937d8d54960a0792155d088bc54))
* **epic:** preserve agent usage across attempts ([#902](https://github.com/Falconiere/toolu/issues/902)) ([ffe57d0](https://github.com/Falconiere/toolu/commit/ffe57d0f7229fb2c4cbb955b10105b36b5033107))
* **epic:** refuse to merge a pull request over its size budget ([#910](https://github.com/Falconiere/toolu/issues/910)) ([53f9d05](https://github.com/Falconiere/toolu/commit/53f9d051b73d7742600d214d723b595f97c5316d))
* **gates:** hold pushed branches to a PR size budget ([#909](https://github.com/Falconiere/toolu/issues/909)) ([a93e0c8](https://github.com/Falconiere/toolu/commit/a93e0c81efe0e41f82e54fe4056d49a893f6fb33))
* **sandbox:** remove the sandbox plugin ([#904](https://github.com/Falconiere/toolu/issues/904)) ([5840715](https://github.com/Falconiere/toolu/commit/58407151709e2af6f48d54f9ca324ca4163009fd))

## [9.1.0](https://github.com/Falconiere/toolu/compare/v9.0.0...v9.1.0) (2026-11-15)


### Features

* **ast-grep:** cache outlines by content hash and map repositories ([#884](https://github.com/Falconiere/toolu/issues/884)) ([f96c5c6](https://github.com/Falconiere/toolu/commit/f96c5c66a426843f64023cf18741cd3e7db86fb5))
* **ast-grep:** look up a symbol's definitions and references ([#868](https://github.com/Falconiere/toolu/issues/868)) ([3540501](https://github.com/Falconiere/toolu/commit/3540501b0e38532d34ca89276f8acc693a81b393))
* **ast-grep:** outline files and map directories ([#866](https://github.com/Falconiere/toolu/issues/866)) ([c533961](https://github.com/Falconiere/toolu/commit/c533961b286b9fdaf7908c553dc410c05545ed40))
* **ast-grep:** point agents at outline, symbol and digest ([#886](https://github.com/Falconiere/toolu/issues/886)) ([a4148df](https://github.com/Falconiere/toolu/commit/a4148dfbb53957280ae8393de32399a256b7ddde))
* **code-review:** digest branch and local changes by file and item ([#883](https://github.com/Falconiere/toolu/issues/883)) ([e724138](https://github.com/Falconiere/toolu/commit/e724138babcef681e257f3a9acfa70ffee9a2204))
* **epic:** prompt idle workers for finished jobs ([#895](https://github.com/Falconiere/toolu/issues/895)) ([8a33c93](https://github.com/Falconiere/toolu/commit/8a33c93d5f67ae0ade1cb075b9cf9b1906efe54f))
* **epic:** run toolu epic job detached ([#890](https://github.com/Falconiere/toolu/issues/890)) ([6fc0a65](https://github.com/Falconiere/toolu/commit/6fc0a653ed7e8046a4740d92d861851aeea60f5e))
* **epic:** wait for detached jobs in one blocking call ([#893](https://github.com/Falconiere/toolu/issues/893)) ([cc8ceea](https://github.com/Falconiere/toolu/commit/cc8ceea9c4cea93be024d66d10b2308870c88aa3))
* **jev:** send images, accept Box answers and long context ([#885](https://github.com/Falconiere/toolu/issues/885)) ([f91dca2](https://github.com/Falconiere/toolu/commit/f91dca2775f621aed85c58b582497338e8924a25))
* **ledger:** run plan checks detached ([#894](https://github.com/Falconiere/toolu/issues/894)) ([d73b15d](https://github.com/Falconiere/toolu/commit/d73b15da11cf660fad7ff89ff1edc12b2a1183e5))
* **quality:** check shell-changed source files ([#882](https://github.com/Falconiere/toolu/issues/882)) ([c439d12](https://github.com/Falconiere/toolu/commit/c439d1291868d96b85ce4fb5f3419173edc369b1))
* **state:** hash the working tree without touching the index ([#888](https://github.com/Falconiere/toolu/issues/888)) ([d2078c6](https://github.com/Falconiere/toolu/commit/d2078c6c3a74cd1878b6040c068321fe6918ecaa))
* **toolu:** report finished detached jobs in hooks ([#897](https://github.com/Falconiere/toolu/issues/897)) ([6023a8f](https://github.com/Falconiere/toolu/commit/6023a8f803cce87ad6398b10b68c74cd708ed022))
* **toolu:** stop once for each unread detached job ([#899](https://github.com/Falconiere/toolu/issues/899)) ([eb4127b](https://github.com/Falconiere/toolu/commit/eb4127b6b9cba2ff8b6243b2ace28e55d1eea6c8))
* **xtask:** add check-changed scoped pre-check ([#867](https://github.com/Falconiere/toolu/issues/867)) ([6077a93](https://github.com/Falconiere/toolu/commit/6077a935c53fd986904e8f440c0c828ebf13f50e))


### Bug Fixes

* **ledger:** carry forward unchanged scoped steps in --verify ([#864](https://github.com/Falconiere/toolu/issues/864)) ([582be1a](https://github.com/Falconiere/toolu/commit/582be1a498d5d0c232f88da6db142f36fc2b55ab))


### Performance Improvements

* **epic:** flush macOS journal with plain fsync ([#898](https://github.com/Falconiere/toolu/issues/898)) ([3571eb2](https://github.com/Falconiere/toolu/commit/3571eb2a7a0f834e83ca1b2d024f84dcd7a95e6a))
* **epic:** flush once per batch of journal rows ([#891](https://github.com/Falconiere/toolu/issues/891)) ([1df4910](https://github.com/Falconiere/toolu/commit/1df4910068060aed5bcb52494ba237fb8e283e4c))
* **epic:** flush only the journal record ([#889](https://github.com/Falconiere/toolu/issues/889)) ([fae7514](https://github.com/Falconiere/toolu/commit/fae75144e17336b4d87b1e52e3a4ea8c4548591c))
* **epic:** read journal rows without JSON trees ([#892](https://github.com/Falconiere/toolu/issues/892)) ([a4d7fa6](https://github.com/Falconiere/toolu/commit/a4d7fa6d6dbc6e659249f87aa7936a5a9162f291))

## [9.0.0](https://github.com/Falconiere/toolu/compare/v8.13.1...v9.0.0) (2026-11-10)


### ⚠ BREAKING CHANGES

* **toolu:** remove relay and hc worker support ([#851](https://github.com/Falconiere/toolu/issues/851))

### Code Refactoring

* **toolu:** remove relay and hc worker support ([#851](https://github.com/Falconiere/toolu/issues/851)) ([672fee4](https://github.com/Falconiere/toolu/commit/672fee42859c8d315467c3cd7744bdb0638e8293))

## [8.13.1](https://github.com/Falconiere/toolu/compare/v8.13.0...v8.13.1) (2026-11-10)


### Bug Fixes

* **release:** measure the shipped musl binary in the release verify gate ([#849](https://github.com/Falconiere/toolu/issues/849)) ([69034d1](https://github.com/Falconiere/toolu/commit/69034d1f7bc9e0ac5c1af1cdd219f86ff239502f))

## [8.13.0](https://github.com/Falconiere/toolu/compare/v8.12.0...v8.13.0) (2026-11-09)


### Features

* **code-review:** tighten native review bar and precision eval ([#841](https://github.com/Falconiere/toolu/issues/841)) ([9e6fedf](https://github.com/Falconiere/toolu/commit/9e6fedfad6e611f8981bf68c6feca97a9820a626))
* **epic:** run workers on Grok Build ([#847](https://github.com/Falconiere/toolu/issues/847)) ([d1bfe8b](https://github.com/Falconiere/toolu/commit/d1bfe8b0ee03aea41ded6f8348a5304a8987696d))


### Bug Fixes

* **babysit:** preserve durable relay routing across ticks ([#840](https://github.com/Falconiere/toolu/issues/840)) ([251e419](https://github.com/Falconiere/toolu/commit/251e4198904639f4c2d43572e63367e5c2dd42c7))
* **engine:** quote push gate changed paths like review state ([#842](https://github.com/Falconiere/toolu/issues/842)) ([70084e6](https://github.com/Falconiere/toolu/commit/70084e6c53cf6f1531453b0fe2d39cca3dda8345))
* **xtask:** bench statusline RSS on a freshly written binary copy ([#844](https://github.com/Falconiere/toolu/issues/844)) ([a22b67b](https://github.com/Falconiere/toolu/commit/a22b67b29d2d140b42e996a9248f81f667679d4f))


### Performance Improvements

* **skills:** run the gate once as a ledger step and stamp after commit ([#848](https://github.com/Falconiere/toolu/issues/848)) ([1b3d360](https://github.com/Falconiere/toolu/commit/1b3d36036a1ee96f9966b938b8b9177185114f0e))

## [8.12.0](https://github.com/Falconiere/toolu/compare/v8.11.0...v8.12.0) (2026-11-03)


### Features

* **epic:** add a no-CI merge policy with --no-babysit ([#834](https://github.com/Falconiere/toolu/issues/834)) ([39d822f](https://github.com/Falconiere/toolu/commit/39d822fef3c34c928ff91374434615cfc2fe8593))
* **workflows:** add epic updater and local review ([cdef402](https://github.com/Falconiere/toolu/commit/cdef4027d4cfc61e11e813b5b3f5e0fe6908205e))


### Bug Fixes

* **delegation:** unattended relay workers, relay only with --relay ([#836](https://github.com/Falconiere/toolu/issues/836)) ([678efbe](https://github.com/Falconiere/toolu/commit/678efbec3ef9d7775c8e0e82c5a2a29ab060c8ad))
* **plugins:** enforce docs coverage and use native code review ([#835](https://github.com/Falconiere/toolu/issues/835)) ([3cf4154](https://github.com/Falconiere/toolu/commit/3cf41546ca586a0586a96acaa35cbbb4f29c1c32))

## [8.11.0](https://github.com/Falconiere/toolu/compare/v8.10.0...v8.11.0) (2026-11-02)


### Features

* **code-review:** review through host CLI sub-agents selected by Jev ([#830](https://github.com/Falconiere/toolu/issues/830)) ([d383eaa](https://github.com/Falconiere/toolu/commit/d383eaa70ff93e98a9649bed25109be6cce680c4))
* **delegation:** add durable multi-machine relay ([13ffd04](https://github.com/Falconiere/toolu/commit/13ffd0423a08afcb829df7f98f82c3357ac44da4))
* **peers:** add durable cross-machine agent conversations ([3d0f5f4](https://github.com/Falconiere/toolu/commit/3d0f5f4d568047ec962c12cd42df3e605ec7cbcc))

## [8.10.0](https://github.com/Falconiere/toolu/compare/v8.9.0...v8.10.0) (2026-11-02)


### Features

* **epic:** wait for job admission and print a bounded log tail ([#826](https://github.com/Falconiere/toolu/issues/826)) ([2600f55](https://github.com/Falconiere/toolu/commit/2600f5595c6792e024238623549bd7a93b8126b4))
* **gc:** reclaim what finished epics, gates and sandboxes leave behind ([#825](https://github.com/Falconiere/toolu/issues/825)) ([e42d6ce](https://github.com/Falconiere/toolu/commit/e42d6ceaff5bc26ca4b0d5914c378c9bc9ac00b7))

## [8.9.0](https://github.com/Falconiere/toolu/compare/v8.8.0...v8.9.0) (2026-11-01)


### Features

* **epic-creator:** turn an idea into a GitHub epic the engine can run ([#823](https://github.com/Falconiere/toolu/issues/823)) ([768a03f](https://github.com/Falconiere/toolu/commit/768a03f15069fed08c927db57b1e03d9aa4494c4))

## [8.8.0](https://github.com/Falconiere/toolu/compare/v8.7.0...v8.8.0) (2026-10-31)


### Features

* add plain-tmux support as a herdr-fallback pane manager ([#781](https://github.com/Falconiere/toolu/issues/781)) ([08e63ef](https://github.com/Falconiere/toolu/commit/08e63ef7b6cdbc528770b3f891d01ba15ac642a1))
* **cli:** install bash, zsh, and fish completions ([2b9e699](https://github.com/Falconiere/toolu/commit/2b9e6993ef51b8b1381646c89634eb5f313f09cd))
* **herdr-app:** support local and remote workers ([#809](https://github.com/Falconiere/toolu/issues/809)) ([d5af034](https://github.com/Falconiere/toolu/commit/d5af034ef32822994decb5be384402d8e56495cf))
* **toolu:** add test-writer skill, test-author agent, command and evals ([#803](https://github.com/Falconiere/toolu/issues/803)) ([9a2dc97](https://github.com/Falconiere/toolu/commit/9a2dc97c8ae13c11e0e1ade5152e2052a20f6a11))


### Bug Fixes

* **ast-grep:** bound completed byte-savings ledger retention ([#782](https://github.com/Falconiere/toolu/issues/782)) ([3fa4255](https://github.com/Falconiere/toolu/commit/3fa42559e4e5b9115e1c9e01b838f05b7a534079))
* **code-review:** bound review usage log retention ([#807](https://github.com/Falconiere/toolu/issues/807)) ([f411881](https://github.com/Falconiere/toolu/commit/f411881ef0303a808ac23aed734dd6a09c64b9f2))
* **epic:** bound idle control socket request sessions ([#780](https://github.com/Falconiere/toolu/issues/780)) ([f696d62](https://github.com/Falconiere/toolu/commit/f696d62e1973fa14dba9bc98ab424df9855e61a2))
* **epic:** bound retained worker screen samples ([#777](https://github.com/Falconiere/toolu/issues/777)) ([f16b345](https://github.com/Falconiere/toolu/commit/f16b345eab178ac69b3d1bcb663e069fef73e1f7))
* **epic:** cancel timed-out herdr socket connects ([#779](https://github.com/Falconiere/toolu/issues/779)) ([5abc923](https://github.com/Falconiere/toolu/commit/5abc923924363082be7ced8ce8fbd6ff7f2614ac))
* **epic:** deduplicate admitted dashboard answers by submission id ([#772](https://github.com/Falconiere/toolu/issues/772)) ([916b53e](https://github.com/Falconiere/toolu/commit/916b53e1225d0d2297d1dc08f2b1fb50ab456966))
* **epic:** never launch a sub-issue the tracker already closed ([#819](https://github.com/Falconiere/toolu/issues/819)) ([b07f1bc](https://github.com/Falconiere/toolu/commit/b07f1bcd7c0242aec440d06bb63fadb5d0a6b3b7))
* **epic:** preserve uncertain merge outcomes without resending ([#773](https://github.com/Falconiere/toolu/issues/773)) ([1741d9f](https://github.com/Falconiere/toolu/commit/1741d9f57abf0f812404d4f8d4fda03fe3a5384b))
* **epic:** reconcile tracker close comments on retry ([#774](https://github.com/Falconiere/toolu/issues/774)) ([68fc52f](https://github.com/Falconiere/toolu/commit/68fc52f34be8fa0376b24bea450169d12cd738c2))
* **epic:** reconcile uncertain force-with-lease pushes ([#776](https://github.com/Falconiere/toolu/issues/776)) ([611f0d0](https://github.com/Falconiere/toolu/commit/611f0d0d2f9e60c9997ebd3899a8e60433f62cbb))
* **epic:** suppress duplicate worker notify relays after replay ([#775](https://github.com/Falconiere/toolu/issues/775)) ([7dd9757](https://github.com/Falconiere/toolu/commit/7dd97577929e3af4709fd51c5f8634b76d1ee200))
* **mux:** stop the tmux test servers when a test world drops ([#820](https://github.com/Falconiere/toolu/issues/820)) ([c70c734](https://github.com/Falconiere/toolu/commit/c70c73430fd57f538778c2e9c8aa732ea3878883))
* **pr-babysit:** reconcile uncertain comment creation ([#771](https://github.com/Falconiere/toolu/issues/771)) ([45bd86f](https://github.com/Falconiere/toolu/commit/45bd86f4eac2b803e0b37d1e84e8548cc5aa39ba))
* **runtime:** cancel escaped subprocess pipe workers ([#778](https://github.com/Falconiere/toolu/issues/778)) ([483dbdb](https://github.com/Falconiere/toolu/commit/483dbdbc580fd2af43497e92c0d39e8aa6c1d52f))


### Performance Improvements

* **code-review:** cache caller reference searches for one review ([#816](https://github.com/Falconiere/toolu/issues/816)) ([10b1f62](https://github.com/Falconiere/toolu/commit/10b1f62f6088c1b5dbaa61cca143c050919b4d1a))
* **engine:** batch multi-path quality dispatch ([#810](https://github.com/Falconiere/toolu/issues/810)) ([d00182e](https://github.com/Falconiere/toolu/commit/d00182ee532ea3197adfb91aa4f7115e9db2ad2e))
* **engine:** memoize shell analysis and gate config per hook walk ([#814](https://github.com/Falconiere/toolu/issues/814)) ([8f729d0](https://github.com/Falconiere/toolu/commit/8f729d07cb9a6cea6875d711bba6e46e7c23d48e))
* **epic:** index journal sequences and stream retained tails ([#815](https://github.com/Falconiere/toolu/issues/815)) ([5021bb8](https://github.com/Falconiere/toolu/commit/5021bb85f69bbcd1729c524ef5dbcf92494bf9af))
* **epic:** publish World and status JSON once per generation ([#812](https://github.com/Falconiere/toolu/issues/812)) ([2556d4c](https://github.com/Falconiere/toolu/commit/2556d4c1432c044b8c21d0088212115947883c93))
* **epic:** reuse fetched GitHub child details ([#813](https://github.com/Falconiere/toolu/issues/813)) ([ddee8d7](https://github.com/Falconiere/toolu/commit/ddee8d73bf06c3e43df53fc6099917966777effe))
* **epic:** skip redundant babysit collections with a safe freshness contract ([#817](https://github.com/Falconiere/toolu/issues/817)) ([ec4ff2f](https://github.com/Falconiere/toolu/commit/ec4ff2f3581e1a1fbeef01d5d55cad4b3eb6b3a0))
* **hooks:** avoid extra search and scan work ([#806](https://github.com/Falconiere/toolu/issues/806)) ([b4c76ad](https://github.com/Falconiere/toolu/commit/b4c76ad671c7003ae5bfc302c672f85db5fcf41e))
* **http:** retain agents and OpenRouter clients for reuse ([#799](https://github.com/Falconiere/toolu/issues/799)) ([ddba85f](https://github.com/Falconiere/toolu/commit/ddba85f82fe6560bc438a0a650e39b2f44f4dd0a))
* **quality:** partition structural hits once per scan ([#769](https://github.com/Falconiere/toolu/issues/769)) ([da4f098](https://github.com/Falconiere/toolu/commit/da4f098e4ca26dae34fff00f8039c3544945ee20))
* **quality:** preserve last-record ordering with linear edit deduplication ([#768](https://github.com/Falconiere/toolu/issues/768)) ([929f702](https://github.com/Falconiere/toolu/commit/929f70255cef8909e57028db9f09179d825d6979))
* **quality:** reuse per-file facts within one event ([#770](https://github.com/Falconiere/toolu/issues/770)) ([2e8f937](https://github.com/Falconiere/toolu/commit/2e8f937916ef60727f64acce0b58487bea4dcd83))
* **runtime:** derive subprocess stdout views from one byte snapshot ([#805](https://github.com/Falconiere/toolu/issues/805)) ([890bdc1](https://github.com/Falconiere/toolu/commit/890bdc148b3b5080207e5c8b92b71610f2cea455))

## [8.7.0](https://github.com/Falconiere/toolu/compare/v8.6.0...v8.7.0) (2026-10-29)


### Features

* **code-review:** deterministic evidence for more reliable reviews ([#738](https://github.com/Falconiere/toolu/issues/738)) ([6047c50](https://github.com/Falconiere/toolu/commit/6047c50edd68860b775aa1e87d52d1303c70eb93))
* **code-review:** enable native review by default with fallback ([#734](https://github.com/Falconiere/toolu/issues/734)) ([3e21913](https://github.com/Falconiere/toolu/commit/3e21913ce30f9c6b5ad8b6105c2556118f3d48b3))
* **epic:** add cleanup for stale epic registrations ([#735](https://github.com/Falconiere/toolu/issues/735)) ([4c0cbf0](https://github.com/Falconiere/toolu/commit/4c0cbf0446f90630109391e3c093986ec822f5f0))
* **git-better:** semantic branches and commits agents can read ([#764](https://github.com/Falconiere/toolu/issues/764)) ([691011e](https://github.com/Falconiere/toolu/commit/691011e86550ca4fa4cab68d1292c784c596da32))
* **opencode:** support OpenCode V2 and deprecate @toolu/opencode ([#733](https://github.com/Falconiere/toolu/issues/733)) ([a238412](https://github.com/Falconiere/toolu/commit/a2384120444af574145550c123ef234ab090712e))
* **plugins:** add plugins doctor ([#736](https://github.com/Falconiere/toolu/issues/736)) ([e829add](https://github.com/Falconiere/toolu/commit/e829adda0b889830e49d13fe86ff7934f2501ecc))

## [8.6.0](https://github.com/Falconiere/toolu/compare/v8.5.0...v8.6.0) (2026-10-28)


### Features

* **code-review:** add structured OpenRouter client ([#723](https://github.com/Falconiere/toolu/issues/723)) ([a170497](https://github.com/Falconiere/toolu/commit/a17049705649354abf78443a4eb96f67d44cf9c4))
* **code-review:** deterministic pre-pass for trusted scanners ([#722](https://github.com/Falconiere/toolu/issues/722)) ([268b22a](https://github.com/Falconiere/toolu/commit/268b22a61f24f4cdd030dd60d280385156f4c1d0))
* **code-review:** gather base-ref conventions with caps and excludes ([#721](https://github.com/Falconiere/toolu/issues/721)) ([c1e1b49](https://github.com/Falconiere/toolu/commit/c1e1b49be1411dc48adc9c047d0c685c888f7b93))
* **code-review:** paired-comparison eval harness with expectations ([#728](https://github.com/Falconiere/toolu/issues/728)) ([fca153e](https://github.com/Falconiere/toolu/commit/fca153e94bc556380ae518692be74d8445ab0689))
* **code-review:** prompt build, review call and Jev judge ([#724](https://github.com/Falconiere/toolu/issues/724)) ([c8bd61d](https://github.com/Falconiere/toolu/commit/c8bd61dc873570f82a77c03a4fd1aa8694bc52dd))
* **code-review:** publish verdict and push-review state ([#727](https://github.com/Falconiere/toolu/issues/727)) ([ecb730d](https://github.com/Falconiere/toolu/commit/ecb730d1d94900af005194ff9b27b4ea4d4c44ff))
* **code-review:** scaffold the native code-review plugin ([#691](https://github.com/Falconiere/toolu/issues/691)) ([1e22cdd](https://github.com/Falconiere/toolu/commit/1e22cdd47c523207d0215a2d6237db70ba51d1ff))
* **code-review:** shape merge-base diff and anchors ([#720](https://github.com/Falconiere/toolu/issues/720)) ([48278f5](https://github.com/Falconiere/toolu/commit/48278f5663e7454891708fe7d7f13cbcecb85f8d))
* **code-review:** validate and anchor findings in the diff ([#725](https://github.com/Falconiere/toolu/issues/725)) ([398300e](https://github.com/Falconiere/toolu/commit/398300e5fe7a200383c3f4d0e897f3e8356ba60e))
* **documentation-gate:** review docs with Jev-routed workers ([#692](https://github.com/Falconiere/toolu/issues/692)) ([e201e50](https://github.com/Falconiere/toolu/commit/e201e50169407a37b10be2e54879aba49ee1836f))
* **epic:** add worker screen endpoint ([#693](https://github.com/Falconiere/toolu/issues/693)) ([ef6e946](https://github.com/Falconiere/toolu/commit/ef6e9460857391f05543d4320d4859a7f401e8fe))
* **epic:** dashboard control UI with unlock, actions and host controls ([#719](https://github.com/Falconiere/toolu/issues/719)) ([e7f4a3f](https://github.com/Falconiere/toolu/commit/e7f4a3f9aa8f714a05fe3f7f9fc572ec3b2a5912))
* **epic:** dashboard worker drawer with plan, live status and screen ([#717](https://github.com/Falconiere/toolu/issues/717)) ([19c51f4](https://github.com/Falconiere/toolu/commit/19c51f432d97c539b1222c1ae000f306b95364d0))
* **epic:** follow worker background logs ([#718](https://github.com/Falconiere/toolu/issues/718)) ([7ce3e80](https://github.com/Falconiere/toolu/commit/7ce3e80a68f5fe1151c1b2700283c3e9e4b11add))
* **epic:** live agent status in the status API and /api/v1/agents/live ([#667](https://github.com/Falconiere/toolu/issues/667)) ([858afaf](https://github.com/Falconiere/toolu/commit/858afaf151a6ea3c990a860188710798f55ec221))
* **epic:** pause and resume an agent host from the CLI and the dashboard ([#697](https://github.com/Falconiere/toolu/issues/697)) ([c9099d3](https://github.com/Falconiere/toolu/commit/c9099d35da076b222724d991980724b8f4f6cb30))
* **epic:** redesign dashboard shell and boards ([#694](https://github.com/Falconiere/toolu/issues/694)) ([47fc7aa](https://github.com/Falconiere/toolu/commit/47fc7aa24ada53b49a837577b1e3723c603b0364))
* **epic:** status API fields for the redesigned dashboard ([#688](https://github.com/Falconiere/toolu/issues/688)) ([c1bed5f](https://github.com/Falconiere/toolu/commit/c1bed5f14cecaba1d33a08b1b0bd658201865da9))
* **epic:** token-gated dashboard control actions on the status listener ([#671](https://github.com/Falconiere/toolu/issues/671)) ([31b16c4](https://github.com/Falconiere/toolu/commit/31b16c4a868b498566c721e602468061503f0326))
* **epic:** worker plan ledger in the status API ([#687](https://github.com/Falconiere/toolu/issues/687)) ([170acb2](https://github.com/Falconiere/toolu/commit/170acb22e274e54478c13c9ef30679ab3b681feb))
* **plugins:** clack-style installer UI, progress, and prompt-free update of toolu plugins only ([#690](https://github.com/Falconiere/toolu/issues/690)) ([c08510f](https://github.com/Falconiere/toolu/commit/c08510fa446c9dc5eb5d2700c8a2c8a5cc5f8132))
* **sandbox:** add the sandbox plugin for Linux builds and agent CLIs ([#726](https://github.com/Falconiere/toolu/issues/726)) ([b3f5d82](https://github.com/Falconiere/toolu/commit/b3f5d82ad17dc965fedcdd1bdaeb4cc76b39b367))

## [8.5.0](https://github.com/Falconiere/toolu/compare/v8.4.1...v8.5.0) (2026-10-27)


### Features

* **epic:** bidirectional proactive worker notifications via epic notify ([#645](https://github.com/Falconiere/toolu/issues/645)) ([5d8e2d2](https://github.com/Falconiere/toolu/commit/5d8e2d2dc14ebe51f4d21d02dd4fa696efc76dab))
* **release:** gate /deploy in a clean container and block publishing without a pass ([#643](https://github.com/Falconiere/toolu/issues/643)) ([43f8d31](https://github.com/Falconiere/toolu/commit/43f8d3137a40a37f65d1f0353aa73a1995607342))


### Bug Fixes

* **hooks:** name the hook and event when a toolu hook fails ([#644](https://github.com/Falconiere/toolu/issues/644)) ([a122364](https://github.com/Falconiere/toolu/commit/a1223645a3f21797f68e253b5bb8cb37666cd1ef))

## [8.4.1](https://github.com/Falconiere/toolu/compare/v8.4.0...v8.4.1) (2026-10-25)


### Bug Fixes

* **epic:** finish teardown when the worker agent and pane are gone ([#638](https://github.com/Falconiere/toolu/issues/638)) ([240e3db](https://github.com/Falconiere/toolu/commit/240e3db46867d472553854d893166f97ab601a89))

## [8.4.0](https://github.com/Falconiere/toolu/compare/v8.3.0...v8.4.0) (2026-10-24)


### Features

* deprecate the @toolu/plugins npm installer ([#634](https://github.com/Falconiere/toolu/issues/634)) ([9fdb328](https://github.com/Falconiere/toolu/commit/9fdb32893301fc642319d15573d1c68f13496d6b))


### Bug Fixes

* **epic:** a worker the launch never confirmed gets a loadable record, a running lease, and its session ([#631](https://github.com/Falconiere/toolu/issues/631)) ([788e1e7](https://github.com/Falconiere/toolu/commit/788e1e70a0b46c32c1143a6b4b340207fb9ac73b))

## [8.3.0](https://github.com/Falconiere/toolu/compare/v8.2.0...v8.3.0) (2026-10-24)


### Features

* **epic:** answer redirects any live worker without an open attention item ([#624](https://github.com/Falconiere/toolu/issues/624)) ([85a896a](https://github.com/Falconiere/toolu/commit/85a896a11e0edebc025a921e3258b528b8225590))
* **epic:** skill preflight and waiting cover all four hosts ([#621](https://github.com/Falconiere/toolu/issues/621)) ([62dfd02](https://github.com/Falconiere/toolu/commit/62dfd02cfe8858125a7717d465c49f6cb0f2ce71))


### Bug Fixes

* **doctor:** warn on retired marketplace plugins and let plugins remove uninstall them ([#627](https://github.com/Falconiere/toolu/issues/627)) ([53d24b8](https://github.com/Falconiere/toolu/commit/53d24b8048dba3c66e7a060b32fd7be36ef06705))
* **epic:** find Codex sessions filed under the local date ([#629](https://github.com/Falconiere/toolu/issues/629)) ([daf1f55](https://github.com/Falconiere/toolu/commit/daf1f55ad0da57677acbbcb24ca3fcb0271e41a2))
* **epic:** finish goes through the engine, which never relaunches an abandoned issue ([#628](https://github.com/Falconiere/toolu/issues/628)) ([0e09eeb](https://github.com/Falconiere/toolu/commit/0e09eeb75c25618d49af52f531a80c77bd0c7311))
* **epic:** retry a busy pane on agent start instead of leaving the launch uncertain ([#622](https://github.com/Falconiere/toolu/issues/622)) ([136898b](https://github.com/Falconiere/toolu/commit/136898b97ce797a73be7a3b89d3a8262179345fc))
* **epic:** retry a post-merge teardown while the agent is still exiting ([#623](https://github.com/Falconiere/toolu/issues/623)) ([9e264f4](https://github.com/Falconiere/toolu/commit/9e264f4626eb66a2d0b482e1e7263faf7eb773fb))
* **epic:** stop babysitting merged pull requests ([#611](https://github.com/Falconiere/toolu/issues/611)) ([2b464d3](https://github.com/Falconiere/toolu/commit/2b464d367ddfcbd13d0f4bca61210692dadb9221))
* **epic:** wait instead of failing a launch refused by a resource hold ([#617](https://github.com/Falconiere/toolu/issues/617)) ([0794c0d](https://github.com/Falconiere/toolu/commit/0794c0d894e3628e2e1345871a43299e6bc1c199))
* **plugins:** pin Codex's toolu marketplace to the release tag; a launch over Codex's hook review is needs-human ([#630](https://github.com/Falconiere/toolu/issues/630)) ([40cca50](https://github.com/Falconiere/toolu/commit/40cca502074f765ed48b1c8a128287898e707264))

## [8.2.0](https://github.com/Falconiere/toolu/compare/v8.1.4...v8.2.0) (2026-10-24)


### Features

* **epic:** run workers on Muse Code ([#607](https://github.com/Falconiere/toolu/issues/607)) ([2d9e985](https://github.com/Falconiere/toolu/commit/2d9e985245a14061b1bc266f90bca4a77024f48e))
* **plugins:** ship the native binaries inside @toolu/plugins ([#610](https://github.com/Falconiere/toolu/issues/610)) ([d7d8cf0](https://github.com/Falconiere/toolu/commit/d7d8cf0f4054a5f04eb5e909877eac06d2e7e832))
* **plugins:** support Cursor as an epic worker host ([#600](https://github.com/Falconiere/toolu/issues/600)) ([bd91ef5](https://github.com/Falconiere/toolu/commit/bd91ef512155091102c19a307ce980670ce248dc))
* **pr-babysit:** run fixers on Muse Code ([#609](https://github.com/Falconiere/toolu/issues/609)) ([acf3211](https://github.com/Falconiere/toolu/commit/acf321104f731ce3439f1287c015be0b27737367))


### Bug Fixes

* **epic:** abandon a launch that died before its worktree existed ([#596](https://github.com/Falconiere/toolu/issues/596)) ([43d1f08](https://github.com/Falconiere/toolu/commit/43d1f08ef84fde0e2343e38b96013bdfc0bd6078))
* **epic:** install a runnable user service unit ([#598](https://github.com/Falconiere/toolu/issues/598)) ([6f9b914](https://github.com/Falconiere/toolu/commit/6f9b91452b1ba80f4b3dd900aa0d2a77616db949))
* **epic:** resolve clone_root from known roots and clone a shared repo once ([#595](https://github.com/Falconiere/toolu/issues/595)) ([e5373f1](https://github.com/Falconiere/toolu/commit/e5373f1197403fed45575ff72a7448de9dcc0bf9))
* **epic:** scope epic wait to one epic and keep delivered items across restarts ([#602](https://github.com/Falconiere/toolu/issues/602)) ([52d2812](https://github.com/Falconiere/toolu/commit/52d2812db57373bce13343973d99268cd72fb8d8))
* **resources:** explain regular lock files ([#608](https://github.com/Falconiere/toolu/issues/608)) ([86a1fab](https://github.com/Falconiere/toolu/commit/86a1fabe01133391a3c00241c2efef1a2c112e2e))

## [8.1.4](https://github.com/Falconiere/toolu/compare/v8.1.3...v8.1.4) (2026-10-23)


### Bug Fixes

* **epic:** wait for herdr to name a started agent before prompting ([#593](https://github.com/Falconiere/toolu/issues/593)) ([a427fa3](https://github.com/Falconiere/toolu/commit/a427fa3f8c9b565a76375b01eab63991499c10c5))
* **resources:** reclaim agent leases whose owner and agent are gone ([#592](https://github.com/Falconiere/toolu/issues/592)) ([84b3603](https://github.com/Falconiere/toolu/commit/84b36034a640c8c1aca7000c2c17d49fbba5d283))

## [8.1.3](https://github.com/Falconiere/toolu/compare/v8.1.2...v8.1.3) (2026-10-23)


### Bug Fixes

* **epic:** open a new herdr connection for each request ([#580](https://github.com/Falconiere/toolu/issues/580)) ([368de8d](https://github.com/Falconiere/toolu/commit/368de8dfc0681fb4e1777438436596bcf9e89c7e))

## [8.1.2](https://github.com/Falconiere/toolu/compare/v8.1.1...v8.1.2) (2026-10-22)


### Bug Fixes

* **muse:** keep project state outside protected config directories ([#577](https://github.com/Falconiere/toolu/issues/577)) ([bf86f6b](https://github.com/Falconiere/toolu/commit/bf86f6bbfa80e0630c8b86b325bcec9e22f735a5)), closes [#571](https://github.com/Falconiere/toolu/issues/571)
* **release:** run the native release beside npm, never after it ([#578](https://github.com/Falconiere/toolu/issues/578)) ([a1ca452](https://github.com/Falconiere/toolu/commit/a1ca452bb9cf57ad6d3888f3c51c9eb228fb12ba))

## [8.1.1](https://github.com/Falconiere/toolu/compare/v8.1.0...v8.1.1) (2026-10-22)


### Bug Fixes

* **toolu:** report unknown trust and secrets inside Muse sandbox ([#575](https://github.com/Falconiere/toolu/issues/575)) ([5e6d913](https://github.com/Falconiere/toolu/commit/5e6d913ab7902376febf53572b59a3ddab89488e))

## [8.1.0](https://github.com/Falconiere/toolu/compare/v8.0.4...v8.1.0) (2026-10-20)


### Features

* **engine:** gate canonicalized Muse tool calls ([#564](https://github.com/Falconiere/toolu/issues/564)) ([2d7a1eb](https://github.com/Falconiere/toolu/commit/2d7a1eb78a907a782b9bd8b6d4c00650e13aa53c))
* **host:** detect Muse and resolve native roots ([#558](https://github.com/Falconiere/toolu/issues/558)) ([dd72cd6](https://github.com/Falconiere/toolu/commit/dd72cd629fc83c47844b31af25a82e1ccc67f643))
* **muse:** complete doctor and startup integration ([#569](https://github.com/Falconiere/toolu/issues/569)) ([e8ac359](https://github.com/Falconiere/toolu/commit/e8ac359f40696402362aa55e2c86184f299679ca))
* **muse:** ship .muse-plugin/plugin.json for all 12 plugins ([#565](https://github.com/Falconiere/toolu/issues/565)) ([04f29e9](https://github.com/Falconiere/toolu/commit/04f29e955c115718dc67da725d0c4034a7e16d2d))
* **plugins:** toolu plugins targets Muse (--host muse) ([#567](https://github.com/Falconiere/toolu/issues/567)) ([5cf20ed](https://github.com/Falconiere/toolu/commit/5cf20edb34116d2d0db4911621db3b034fbe9a8f))
* **protocol:** Muse hook-output encoder and fail-closed mapping ([#561](https://github.com/Falconiere/toolu/issues/561)) ([bf886b4](https://github.com/Falconiere/toolu/commit/bf886b4976fcef5c471ea4287c78bde48f86098b))
* **protocol:** parse Muse payloads and canonicalize Muse tool names ([#560](https://github.com/Falconiere/toolu/issues/560)) ([33e0808](https://github.com/Falconiere/toolu/commit/33e080869d32ec6ce27d6051daec2b0ed9bafa44))
* **toolu:** enforce standalone hooks on Muse ([#570](https://github.com/Falconiere/toolu/issues/570)) ([bad79d8](https://github.com/Falconiere/toolu/commit/bad79d8a20db2e95f023003b707de2847f0c6ef5))
* **toolu:** ship the five agents to Muse as commands naming their source ([#566](https://github.com/Falconiere/toolu/issues/566)) ([3772425](https://github.com/Falconiere/toolu/commit/3772425cc1e4c0ceedab659c539209c7feaae3ed))
* **xtask:** bench, host-smoke and launcher e2e cover Muse ([#552](https://github.com/Falconiere/toolu/issues/552)) ([#574](https://github.com/Falconiere/toolu/issues/574)) ([d3767bc](https://github.com/Falconiere/toolu/commit/d3767bc9781da572e0406e0a9e433843d4251a3a))
* **xtask:** generate and gate Muse hook-manifest entries ([#562](https://github.com/Falconiere/toolu/issues/562)) ([57ef7f2](https://github.com/Falconiere/toolu/commit/57ef7f21cf8e0d0ff66c06f416704a963e0b2427))

## [8.0.4](https://github.com/Falconiere/toolu/compare/v8.0.3...v8.0.4) (2026-10-19)


### Bug Fixes

* **cli:** join the SessionStart skew advisory to the hook's own JSON ([#538](https://github.com/Falconiere/toolu/issues/538)) ([af8a5ba](https://github.com/Falconiere/toolu/commit/af8a5babfb62502a35284f3574309df59ac09fd8))

## [8.0.3](https://github.com/Falconiere/toolu/compare/v8.0.2...v8.0.3) (2026-10-15)


### Bug Fixes

* **release:** smoke-test the run's artifact, not the draft a read-only token cannot see ([#531](https://github.com/Falconiere/toolu/issues/531)) ([15e4e37](https://github.com/Falconiere/toolu/commit/15e4e37c6d60c0325a51ce1c1c37297fcd400dd1))

## [8.0.2](https://github.com/Falconiere/toolu/compare/v8.0.1...v8.0.2) (2026-10-15)


### Bug Fixes

* **ci:** pin @ast-grep/cli so a mid-publish release cannot fail the gate ([#529](https://github.com/Falconiere/toolu/issues/529)) ([674807f](https://github.com/Falconiere/toolu/commit/674807fb38c8975377110f45e2d0554fed4bf316))

## [8.0.1](https://github.com/Falconiere/toolu/compare/v8.0.0...v8.0.1) (2026-10-15)


### Bug Fixes

* **cli:** make version-dependent tests survive a release bump ([#527](https://github.com/Falconiere/toolu/issues/527)) ([de3ff30](https://github.com/Falconiere/toolu/commit/de3ff30431d3b7b2cbf3a18610e2763ff2528e2a))

## [8.0.0](https://github.com/Falconiere/toolu/compare/v7.11.0...v8.0.0) (2026-10-15)


### ⚠ BREAKING CHANGES

* Bun is no longer used or needed on Claude Code and Codex. Hooks run only the native `toolu` binary and fail closed without it, and the #425 Bun fallback is gone. `TOOLU_RUNTIME=bun` is ignored. `.js` (ESM) registry modules are no longer loaded. Third-party modules must be executable `<spec>__<name>.sh` modules. `@toolu/core` is deprecated and no longer published. the `jev.sh`, `statusline.sh` and `write-state.sh` stable paths are no longer published. Use `toolu jev`, `toolu statusline render` and `toolu review write-state`. on Windows, hooks report that no native `toolu` exists instead of running Bun.
* drop OpenCode support ([#524](https://github.com/Falconiere/toolu/issues/524))
* **plugins:** toolu plugins, the installer in Rust ([#438](https://github.com/Falconiere/toolu/issues/438)) (#520)
* remove deprecated standalone plugins ([#474](https://github.com/Falconiere/toolu/issues/474))

### Features

* **ast-grep:** port rules and CLI to Rust ([#508](https://github.com/Falconiere/toolu/issues/508)) ([e483c03](https://github.com/Falconiere/toolu/commit/e483c03d0920ee6535fb681725925fd8fe63f9e7))
* **benchmarks:** hook resource benchmark and budget gate ([#475](https://github.com/Falconiere/toolu/issues/475)) ([bd47c5d](https://github.com/Falconiere/toolu/commit/bd47c5d40e795527242f61891dbaf4de9e15433a))
* **ci:** add Rust workspace and native release workflows ([#485](https://github.com/Falconiere/toolu/issues/485)) ([20bea32](https://github.com/Falconiere/toolu/commit/20bea32ec6f1b598923bdae53a0aa206f891ac2f))
* **cli:** make native toolu reachable in agent shells ([#483](https://github.com/Falconiere/toolu/issues/483)) ([34541e7](https://github.com/Falconiere/toolu/commit/34541e785fe0838deae0477ec7898adb6d453cd2))
* **cli:** the toolu CLI contract, one binary with a namespace per plugin ([#442](https://github.com/Falconiere/toolu/issues/442)) ([#478](https://github.com/Falconiere/toolu/issues/478)) ([ae61ce5](https://github.com/Falconiere/toolu/commit/ae61ce5de171db5d1111d138389208985137542e))
* **core:** shared GitHub and Jev clients; cross-plugin traits wired by crates/cli ([#460](https://github.com/Falconiere/toolu/issues/460)) ([#493](https://github.com/Falconiere/toolu/issues/493)) ([b333b9f](https://github.com/Falconiere/toolu/commit/b333b9f7a92f25ece66fd7a6a19786cb44388ff7))
* drop OpenCode support ([#524](https://github.com/Falconiere/toolu/issues/524)) ([2df3252](https://github.com/Falconiere/toolu/commit/2df32528242e6501adb1dc1a7cb7a2a83d28a839))
* **engine:** plan ledger, verdict and push waivers in Rust ([#495](https://github.com/Falconiere/toolu/issues/495)) ([893de9c](https://github.com/Falconiere/toolu/commit/893de9c790fbed7e7296dc41f33be4ea99d55022))
* **engine:** port pre-tool gates A to Rust ([#496](https://github.com/Falconiere/toolu/issues/496)) ([6a0113b](https://github.com/Falconiere/toolu/commit/6a0113b3b93a09cd481f6104e4e981d4e4b675c2))
* **engine:** port pre-tool gates B to Rust ([#420](https://github.com/Falconiere/toolu/issues/420)) ([#498](https://github.com/Falconiere/toolu/issues/498)) ([d7347f3](https://github.com/Falconiere/toolu/commit/d7347f390989a4402d36677d15f82c3b5778d312))
* **engine:** port pre-tool gates C to Rust ([#422](https://github.com/Falconiere/toolu/issues/422)) ([#501](https://github.com/Falconiere/toolu/issues/501)) ([219dd3e](https://github.com/Falconiere/toolu/commit/219dd3e3f059d8de8a5f893b333c02606b57658b))
* **engine:** post-tool gates gate-status and push-waiver in Rust ([#423](https://github.com/Falconiere/toolu/issues/423)) ([#494](https://github.com/Falconiere/toolu/issues/494)) ([9879e7a](https://github.com/Falconiere/toolu/commit/9879e7a4fd91867816399f11ca4be883ccb645bc))
* **engine:** registry runner and dispatch in Rust ([#418](https://github.com/Falconiere/toolu/issues/418)) ([#492](https://github.com/Falconiere/toolu/issues/492)) ([35a9f06](https://github.com/Falconiere/toolu/commit/35a9f06edd04fd9aacab775ec8f26176364bbb64))
* **engine:** share post-edit quality runner ([#506](https://github.com/Falconiere/toolu/issues/506)) ([7f2153f](https://github.com/Falconiere/toolu/commit/7f2153ff2d8fbe297862f4623f2f695f918c905a))
* **epic-orchestrator:** skill, worker brief and /epic for the engine ([#452](https://github.com/Falconiere/toolu/issues/452)) ([#522](https://github.com/Falconiere/toolu/issues/522)) ([34debaa](https://github.com/Falconiere/toolu/commit/34debaa61a92a90deb5f08068a0346578abb190b))
* **epic:** add engine config and secret storage ([#488](https://github.com/Falconiere/toolu/issues/488)) ([d24ee44](https://github.com/Falconiere/toolu/commit/d24ee44c491a1a32f84d156f8bcec9c00269c6cb))
* **epic:** add HTTP status server and dashboard ([#511](https://github.com/Falconiere/toolu/issues/511)) ([e68f752](https://github.com/Falconiere/toolu/commit/e68f75289a7add10ae786e6e42098a1d2306b71f))
* **epic:** attention queue and notifications for judgment events ([#513](https://github.com/Falconiere/toolu/issues/513)) ([03b56aa](https://github.com/Falconiere/toolu/commit/03b56aa90088ea730fb5f52b1b25e06aa7968124))
* **epic:** check GitHub on a fixed three-minute interval ([#447](https://github.com/Falconiere/toolu/issues/447)) ([#503](https://github.com/Falconiere/toolu/issues/503)) ([9ea02cf](https://github.com/Falconiere/toolu/commit/9ea02cf3d470f600f610154ada2748582db5edb4))
* **epic:** epic metrics, baseline and efficiency budgets ([#451](https://github.com/Falconiere/toolu/issues/451)) ([#521](https://github.com/Falconiere/toolu/issues/521)) ([0611fa8](https://github.com/Falconiere/toolu/commit/0611fa86f7c8480202cc892a9e0854691cffd940))
* **epic:** fleet view, one status page for engines on several machines ([#525](https://github.com/Falconiere/toolu/issues/525)) ([4836dd5](https://github.com/Falconiere/toolu/commit/4836dd56f333cf23447c3dc1899d738600934859))
* **epic:** follow herdr events instead of polling ([#502](https://github.com/Falconiere/toolu/issues/502)) ([96629e7](https://github.com/Falconiere/toolu/commit/96629e77067e5eeb19c64114f28b2d0be5e4b0a5))
* **epic:** merge queue with mechanical rebase ([#448](https://github.com/Falconiere/toolu/issues/448)) ([#517](https://github.com/Falconiere/toolu/issues/517)) ([fa6aa11](https://github.com/Falconiere/toolu/commit/fa6aa1173bde5bbe7559c5238c166e94221d5862))
* **epic:** port the epic engine actions to native toolu epic verbs ([#516](https://github.com/Falconiere/toolu/issues/516)) ([63dcf1b](https://github.com/Falconiere/toolu/commit/63dcf1b4f56830956f016bc3c49d9e8b2e3d40a2))
* **epic:** resident engine, journal and crash recovery ([#500](https://github.com/Falconiere/toolu/issues/500)) ([edc0cab](https://github.com/Falconiere/toolu/commit/edc0cab474cde94835fc32fabe0bf5a410bdd084))
* **fixtures:** share language-neutral parity cases for Rust ports ([#479](https://github.com/Falconiere/toolu/issues/479)) ([0f9776d](https://github.com/Falconiere/toolu/commit/0f9776d04b1fc2a4c715752404b01d7dc79cb6db))
* **http:** add small HTTPS client ([#489](https://github.com/Falconiere/toolu/issues/489)) ([0e1cd41](https://github.com/Falconiere/toolu/commit/0e1cd415f831737c54b8cc3b0b371778592c05d9))
* **install:** verified curl installer and Homebrew tap for the native toolu binary ([#491](https://github.com/Falconiere/toolu/issues/491)) ([62db8c4](https://github.com/Falconiere/toolu/commit/62db8c4346fc3ee567dc82647ba7d5603b4c3119))
* **jev:** native toolu jev namespace and hooks ([#504](https://github.com/Falconiere/toolu/issues/504)) ([a7a4d05](https://github.com/Falconiere/toolu/commit/a7a4d05312ac9474a022885114cca6db52741cd4))
* **launcher:** native hook launcher finds the installed toolu ([#412](https://github.com/Falconiere/toolu/issues/412)) ([#476](https://github.com/Falconiere/toolu/issues/476)) ([1822d65](https://github.com/Falconiere/toolu/commit/1822d65605c8fc697232d5be45d44845b028a36d))
* **opencode:** accept native lifecycle launchers ([#481](https://github.com/Falconiere/toolu/issues/481)) ([4d735a5](https://github.com/Falconiere/toolu/commit/4d735a59315fc3f4478d3cd27be7f60d44e3dbca))
* **plugins:** toolu plugins, the installer in Rust ([#438](https://github.com/Falconiere/toolu/issues/438)) ([#520](https://github.com/Falconiere/toolu/issues/520)) ([84d840f](https://github.com/Falconiere/toolu/commit/84d840fbc97dd8450c378f0adde3959494934dc1))
* **pr-babysit:** port pr-babysit to toolu babysit ([#512](https://github.com/Falconiere/toolu/issues/512)) ([c787731](https://github.com/Falconiere/toolu/commit/c787731ddd7248f9f43255e68724945e7fca4fe8))
* **protocol:** host payloads, events, decisions and output encoders ([#413](https://github.com/Falconiere/toolu/issues/413)) ([#482](https://github.com/Falconiere/toolu/issues/482)) ([21a01a8](https://github.com/Falconiere/toolu/commit/21a01a841935df2f3fe209a1551d63737af971d1))
* **python-quality:** port the Python quality rules to Rust ([#519](https://github.com/Falconiere/toolu/issues/519)) ([9d593b0](https://github.com/Falconiere/toolu/commit/9d593b010478029a7f41fbe3ced853c4c6c688bb))
* remove deprecated standalone plugins ([#474](https://github.com/Falconiere/toolu/issues/474)) ([e7bc646](https://github.com/Falconiere/toolu/commit/e7bc646fe0e7850cdf8ac09ff2d3e2ff45d51c8e))
* remove the TypeScript implementation and the Bun prerequisite ([#440](https://github.com/Falconiere/toolu/issues/440)) ([#526](https://github.com/Falconiere/toolu/issues/526)) ([2f7d513](https://github.com/Falconiere/toolu/commit/2f7d513306e7c80176015b11463fbc7507c63053))
* **review:** port toolu-review to Rust ([#507](https://github.com/Falconiere/toolu/issues/507)) ([316300c](https://github.com/Falconiere/toolu/commit/316300ca3badc524be65918ade297f3c5da1841f))
* **runtime:** host roots, config, settings, process, startup publish, registry types ([#414](https://github.com/Falconiere/toolu/issues/414)) ([#484](https://github.com/Falconiere/toolu/issues/484)) ([78a059c](https://github.com/Falconiere/toolu/commit/78a059c90a1777047773412ecd169f8950d28aba))
* **rust-quality:** port the Rust quality rules to Rust ([#428](https://github.com/Falconiere/toolu/issues/428)) ([#518](https://github.com/Falconiere/toolu/issues/518)) ([eed9dd9](https://github.com/Falconiere/toolu/commit/eed9dd9018ad7cca1d49e966ddfc7e4c48e5ad8e))
* **shell:** Bash/Shell command analysis in Rust ([#416](https://github.com/Falconiere/toolu/issues/416)) ([#490](https://github.com/Falconiere/toolu/issues/490)) ([eda82dc](https://github.com/Falconiere/toolu/commit/eda82dcfe4789aa301dfb343a0c702f86b91009a))
* **state:** gate file, telemetry, edit records and git facts without spawning git ([#415](https://github.com/Falconiere/toolu/issues/415)) ([#486](https://github.com/Falconiere/toolu/issues/486)) ([c1aa2d5](https://github.com/Falconiere/toolu/commit/c1aa2d511b02edac12130cc8e47376d75027c4ab))
* **statusline:** port statusline to Rust ([#510](https://github.com/Falconiere/toolu/issues/510)) ([a27992c](https://github.com/Falconiere/toolu/commit/a27992ce933fcbc4eeba63bc192bc5805ead68f6))
* **toolu:** doctor, config, status and setup agents ([#445](https://github.com/Falconiere/toolu/issues/445)) ([#497](https://github.com/Falconiere/toolu/issues/497)) ([6728ac9](https://github.com/Falconiere/toolu/commit/6728ac92329d595d4c557674230b2a724023f358))
* **toolu:** native session lifecycle hooks ([#499](https://github.com/Falconiere/toolu/issues/499)) ([93adb43](https://github.com/Falconiere/toolu/commit/93adb4351ea51fb31fc44e1cbfc8863848297f58))
* **toolu:** switch plugin to native binary ([#425](https://github.com/Falconiere/toolu/issues/425)) ([#514](https://github.com/Falconiere/toolu/issues/514)) ([f09ddd7](https://github.com/Falconiere/toolu/commit/f09ddd7a3d4fce52e996c06e1a26d0effb3d4a31))
* **ts-quality:** port the TypeScript quality rules to Rust ([#515](https://github.com/Falconiere/toolu/issues/515)) ([7445f26](https://github.com/Falconiere/toolu/commit/7445f261caced60ec3a8134218e72dd3b916235c))
* **xtask:** Markdown–CLI drift gate, cargo xtask check-markdown-cli ([#444](https://github.com/Falconiere/toolu/issues/444)) ([#480](https://github.com/Falconiere/toolu/issues/480)) ([0755be2](https://github.com/Falconiere/toolu/commit/0755be25f12c2269a42aa493cad126c4a31671aa))
* **xtask:** replace the TypeScript gate with cargo xtask ([#505](https://github.com/Falconiere/toolu/issues/505)) ([88f5d7c](https://github.com/Falconiere/toolu/commit/88f5d7c704d67fcd1da6b6363f639142acb275ed))

## [7.11.0](https://github.com/Falconiere/toolu/compare/v7.10.0...v7.11.0) (2026-10-05)


### Features

* **deprecation:** warn that exa-search, context7, jira and agent-browser are removed in v8.0.0 ([#465](https://github.com/Falconiere/toolu/issues/465)) ([3a0bee0](https://github.com/Falconiere/toolu/commit/3a0bee0473862e94153333117415aa7bd60a894e))
* **epic-orchestrator:** use built-in Jira REST tracker ([#471](https://github.com/Falconiere/toolu/issues/471)) ([68869d2](https://github.com/Falconiere/toolu/commit/68869d29a65256d7fbb94f5a79bb801abaf48421))
* **rust:** Cargo workspace skeleton, check-layers and gated Rust CI ([#469](https://github.com/Falconiere/toolu/issues/469)) ([2998051](https://github.com/Falconiere/toolu/commit/29980512fc995bb394fbe2c16e0395460c2cc0af))
* **rust:** quality bar — cargo xtask gate, guardrails and gate-change check ([#472](https://github.com/Falconiere/toolu/issues/472)) ([2ae2952](https://github.com/Falconiere/toolu/commit/2ae295263d8138056ba205bf9e3da05074a42642))
* **toolu:** route research to native web tools ([#470](https://github.com/Falconiere/toolu/issues/470)) ([8dfaf65](https://github.com/Falconiere/toolu/commit/8dfaf6568e2752375969942abb1e856fd87ffa66))

## [7.10.0](https://github.com/Falconiere/toolu/compare/v7.9.0...v7.10.0) (2026-10-05)


### Features

* **opencode:** enforce Rust post-edit quality ([#397](https://github.com/Falconiere/toolu/issues/397)) ([a025237](https://github.com/Falconiere/toolu/commit/a025237a3c46394686449733239f1a4db8f35419))
* **opencode:** port pr-babysit native fixer dispatch and lifecycle ([#387](https://github.com/Falconiere/toolu/issues/387)) ([54c039e](https://github.com/Falconiere/toolu/commit/54c039e2baf44330137efac2b86bf200accd972f))
* **opencode:** port statusline to supported native diagnostics ([#398](https://github.com/Falconiere/toolu/issues/398)) ([2fa5c05](https://github.com/Falconiere/toolu/commit/2fa5c052875264d463c45bc87df25fcfb96ceb2c))
* **opencode:** require real OpenCode acceptance in CI ([#400](https://github.com/Falconiere/toolu/issues/400)) ([7a87267](https://github.com/Falconiere/toolu/commit/7a87267716a3bcbd3b3b9fc368bcc40986a8ccea))
* **toolu-cli:** manage OpenCode through its documented config files ([#396](https://github.com/Falconiere/toolu/issues/396)) ([e4856a8](https://github.com/Falconiere/toolu/commit/e4856a8aa4a5130e468cf34e204fec3cedafa681))


### Bug Fixes

* **epic-orchestrator:** capture Cursor Agent session IDs from chat metadata ([#441](https://github.com/Falconiere/toolu/issues/441)) ([c9243bd](https://github.com/Falconiere/toolu/commit/c9243bd4f6ee5e33ebb9baf0ad1214dd8c940f81))
* **opencode:** install the checkout's @toolu/core in npm-route acceptance ([#464](https://github.com/Falconiere/toolu/issues/464)) ([f6fd995](https://github.com/Falconiere/toolu/commit/f6fd995d63162b201ab6fd47f8b36b2d76086742))
* **opencode:** ship a closed, independently loadable npm package ([#399](https://github.com/Falconiere/toolu/issues/399)) ([24e6518](https://github.com/Falconiere/toolu/commit/24e6518956e6c539efb319f54a18e81455aec25f))

## [7.9.0](https://github.com/Falconiere/toolu/compare/v7.8.0...v7.9.0) (2026-10-04)


### Features

* **epic-orchestrator:** run OpenCode workers with native skill routing and isolated worktrees ([#388](https://github.com/Falconiere/toolu/issues/388)) ([b7638a0](https://github.com/Falconiere/toolu/commit/b7638a01c76a0090d6341975e6b949533c67c538))
* **opencode:** enforce Python post-edit quality ([#389](https://github.com/Falconiere/toolu/issues/389)) ([7b0aab7](https://github.com/Falconiere/toolu/commit/7b0aab778f63fb6e49a75810f0f6b1ae99e20c1e))


### Bug Fixes

* **epic-orchestrator:** count reclaimable macOS memory in resource admission ([#393](https://github.com/Falconiere/toolu/issues/393)) ([3116fc2](https://github.com/Falconiere/toolu/commit/3116fc23f0b73134dd62e80e15855b4699c1269a))

## [7.8.0](https://github.com/Falconiere/toolu/compare/v7.7.2...v7.8.0) (2026-10-03)


### Features

* **opencode:** deliver session, prompt and compaction context ([#372](https://github.com/Falconiere/toolu/issues/372)) ([3e24532](https://github.com/Falconiere/toolu/commit/3e245327ad55d0a080c985ed67bfea98b3aeee03))
* **opencode:** dispatch post-tool checks ([#375](https://github.com/Falconiere/toolu/issues/375)) ([dcc6f1d](https://github.com/Falconiere/toolu/commit/dcc6f1d527b44215db946ba6f54e779c35bc1bdd))
* **opencode:** enforce core pre-tool policies ([#370](https://github.com/Falconiere/toolu/issues/370)) ([19c1c1d](https://github.com/Falconiere/toolu/commit/19c1c1d804164b7d00e7a055439af905341282d7))
* **opencode:** enforce TypeScript post-edit quality ([#386](https://github.com/Falconiere/toolu/issues/386)) ([3b82ce6](https://github.com/Falconiere/toolu/commit/3b82ce6a1bd2b7e62cad43bdde109ea3b5332310))
* **opencode:** generate valid full catalog surfaces ([#367](https://github.com/Falconiere/toolu/issues/367)) ([0e45c79](https://github.com/Falconiere/toolu/commit/0e45c79b8b183f75ecd6e358c1a5d8cfec511bd8))
* **opencode:** install and discover generated surfaces with safe ownership ([#374](https://github.com/Falconiere/toolu/issues/374)) ([abd42df](https://github.com/Falconiere/toolu/commit/abd42df75b7554de816fc24bab8f90bdaffe31bd))
* **opencode:** normalize pinned tool calls into core pre-tool requests ([#368](https://github.com/Falconiere/toolu/issues/368)) ([0beec17](https://github.com/Falconiere/toolu/commit/0beec17bcb408ec3d6366f83a5bc3b23d4a69a31))
* **opencode:** port agent-browser startup and workflow ([#379](https://github.com/Falconiere/toolu/issues/379)) ([d60045d](https://github.com/Falconiere/toolu/commit/d60045d5482658b18c076e6d70db4b6ed83019bd))
* **opencode:** port ast-grep search enforcement and savings reporting ([#377](https://github.com/Falconiere/toolu/issues/377)) ([ac9eb45](https://github.com/Falconiere/toolu/commit/ac9eb45ebd4e5c04f60aaf1918150a36a694a5e5))
* **opencode:** port brainstorm and delivery-flow workflow semantics ([#385](https://github.com/Falconiere/toolu/issues/385)) ([f98f013](https://github.com/Falconiere/toolu/commit/f98f013baed0e80891b528183a2f039c317ac9d3))
* **opencode:** port context7 helper publication and documentation workflow ([#381](https://github.com/Falconiere/toolu/issues/381)) ([6533a20](https://github.com/Falconiere/toolu/commit/6533a2054214401a8ad18b329f926317ff1db596))
* **opencode:** port exa-search helper and research workflow ([#383](https://github.com/Falconiere/toolu/issues/383)) ([37b717d](https://github.com/Falconiere/toolu/commit/37b717dd051867d31d918621d0753c54f46f1f46))
* **opencode:** port Jev startup, prompt reminders and typed judgments ([#378](https://github.com/Falconiere/toolu/issues/378)) ([641394b](https://github.com/Falconiere/toolu/commit/641394b4f4da46892d81769b28c3dc1ac9bedead))
* **opencode:** port Jira startup and issue workflow ([#384](https://github.com/Falconiere/toolu/issues/384)) ([63ae77f](https://github.com/Falconiere/toolu/commit/63ae77fdfc7a466d38b9ae26883da16803e2d380))
* **opencode:** port review and core workflow skills to native tools ([#380](https://github.com/Falconiere/toolu/issues/380)) ([525652f](https://github.com/Falconiere/toolu/commit/525652f52eada56eb96eb11f834ec54d810d1e50))
* **opencode:** preserve native permission decisions and deliver gate advice ([#373](https://github.com/Falconiere/toolu/issues/373)) ([cd99006](https://github.com/Falconiere/toolu/commit/cd990066172637363789ca512896fe07aada55d8))
* **opencode:** replace the V2 entrypoint with the documented plugin function ([#366](https://github.com/Falconiere/toolu/issues/366)) ([8d6dc0f](https://github.com/Falconiere/toolu/commit/8d6dc0ff6da045f08a351e46d06d83d76244a64b))
* **opencode:** resolve OpenCode paths, helper environment and concurrent state ([#371](https://github.com/Falconiere/toolu/issues/371)) ([eb7e72e](https://github.com/Falconiere/toolu/commit/eb7e72e669554635b8a5ee8ff58e16a8e0184b2d))
* **opencode:** run complete plugin startup and verify fresh readiness ([#369](https://github.com/Falconiere/toolu/issues/369)) ([b5008d2](https://github.com/Falconiere/toolu/commit/b5008d2db2fff5d2591dea18f549f4731292ff49))
* **opencode:** verify the documented host contract and inventory all 16 plugins ([#364](https://github.com/Falconiere/toolu/issues/364)) ([ffb3931](https://github.com/Falconiere/toolu/commit/ffb39313d57e29becbaea7a8f403b5c874b7c280))


### Bug Fixes

* **epic-orchestrator:** enforce shared workload ownership and bounded lifecycle ([#382](https://github.com/Falconiere/toolu/issues/382)) ([33bd879](https://github.com/Falconiere/toolu/commit/33bd8798cb3574ade35dc173b87c001add293d74))

## [7.7.2](https://github.com/Falconiere/toolu/compare/v7.7.1...v7.7.2) (2026-10-01)


### Bug Fixes

* **epic-orchestrator:** run jev.sh with Bun, not bash ([#332](https://github.com/Falconiere/toolu/issues/332)) ([0d4b912](https://github.com/Falconiere/toolu/commit/0d4b912316e06513b7f0e44a6e03c08e63d9d132))

## [7.7.1](https://github.com/Falconiere/toolu/compare/v7.7.0...v7.7.1) (2026-10-01)


### Bug Fixes

* **release:** give each npm package a full propagation window ([#330](https://github.com/Falconiere/toolu/issues/330)) ([89ecc1a](https://github.com/Falconiere/toolu/commit/89ecc1a1038f3ab9bc95a3349eaa1199e588c749))

## [7.7.0](https://github.com/Falconiere/toolu/compare/v7.6.0...v7.7.0) (2026-10-01)


### Features

* **ast-grep:** port the plugin to TypeScript on Bun ([#321](https://github.com/Falconiere/toolu/issues/321)) ([3e45d06](https://github.com/Falconiere/toolu/commit/3e45d06ad750e55d0b4f4c7340c9e814c2fe87e7))
* **conformance:** real-subprocess test harness for bun test; port tooling bats ([#299](https://github.com/Falconiere/toolu/issues/299)) ([5797342](https://github.com/Falconiere/toolu/commit/579734223f584ae945c93879781155bf04b7ddd4))
* **core,toolu:** native protected-files, mcp-blocker and code-edit-rules gates ([#316](https://github.com/Falconiere/toolu/issues/316)) ([2912cd9](https://github.com/Falconiere/toolu/commit/2912cd9d05fa43097e0fcbd0681fd9986638417b))
* **core:** config layer: loader, resolvers, gate modes, permissions and settings loaders ([#303](https://github.com/Falconiere/toolu/issues/303)) ([a3d4076](https://github.com/Falconiere/toolu/commit/a3d407687e8a373b5c663f9cce468a97c7ee351e))
* **core:** detect layer, port detect.sh to @toolu/core/detect ([#313](https://github.com/Falconiere/toolu/issues/313)) ([c5d8e42](https://github.com/Falconiere/toolu/commit/c5d8e42bea9dae272fd64e3a49419f158e402c93))
* **core:** hook launcher contract with fail-closed missing-runtime behaviour and hooks.json gate ([#298](https://github.com/Falconiere/toolu/issues/298)) ([9223f13](https://github.com/Falconiere/toolu/commit/9223f13b230e6e53bdece8cc352fda66f905300e))
* **core:** host layer in TypeScript: detection, roots and per-host encoders ([#301](https://github.com/Falconiere/toolu/issues/301)) ([33013b6](https://github.com/Falconiere/toolu/commit/33013b62dc9a404c7bfcbcf22940374616721e29))
* **core:** plan ledger, verdict and push-waiver layer in TypeScript ([#308](https://github.com/Falconiere/toolu/issues/308)) ([55cf1d8](https://github.com/Falconiere/toolu/commit/55cf1d8e467c14a01057afca1167253046f04e44))
* **core:** registry v2 with bundled ESM hook modules ([#306](https://github.com/Falconiere/toolu/issues/306)) ([d452212](https://github.com/Falconiere/toolu/commit/d452212c7af628a9351ebf8d8c5b8fc8891341c3))
* **core:** shell command analysis in @toolu/core with unbash ([#307](https://github.com/Falconiere/toolu/issues/307)) ([108e9d2](https://github.com/Falconiere/toolu/commit/108e9d27540471b786ebd27b82747a5dee64c9a2))
* **core:** state layer: gate file, sweeper, diff sha, telemetry and edit records ([#305](https://github.com/Falconiere/toolu/issues/305)) ([1d5b113](https://github.com/Falconiere/toolu/commit/1d5b1134913619853ef3faa50ba07fb52cf7e4d3))
* **epic-orchestrator,delivery-flow:** port report, finish-issue and bats suites to Bun ([#312](https://github.com/Falconiere/toolu/issues/312)) ([83ea0c8](https://github.com/Falconiere/toolu/commit/83ea0c8230d425c3fdef1e0062ff6476cb6397a8))
* **exa-search,context7,agent-browser:** TypeScript skill CLIs on Bun ([#300](https://github.com/Falconiere/toolu/issues/300)) ([62c4deb](https://github.com/Falconiere/toolu/commit/62c4deb9653747ac22b1a5edf4ba3d9116ca462b))
* **jev:** port CLI and prompt hook to Bun ([#325](https://github.com/Falconiere/toolu/issues/325)) ([d3f70ac](https://github.com/Falconiere/toolu/commit/d3f70accc9cd842d38df6b1a5859b2b987fff25e))
* **jira:** TypeScript CLI on Bun for the Jira skill and plan store ([#302](https://github.com/Falconiere/toolu/issues/302)) ([30e67a8](https://github.com/Falconiere/toolu/commit/30e67a8932a2de4dc6859bfbcb19e40ac4592cde))
* **opencode:** dispatch permissions through native core ([#326](https://github.com/Falconiere/toolu/issues/326)) ([d5d5cbe](https://github.com/Falconiere/toolu/commit/d5d5cbe1d51b72c2c59aad81570af0a54800ee53))
* **plugins:** startup-context and dependency-check hooks on Bun ([#309](https://github.com/Falconiere/toolu/issues/309)) ([107e566](https://github.com/Falconiere/toolu/commit/107e566f607162c21e8d76d2e5ba1c65ce2de20d))
* **pr-babysit:** port tick and GitHub helpers to Bun ([#324](https://github.com/Falconiere/toolu/issues/324)) ([29ef89a](https://github.com/Falconiere/toolu/commit/29ef89a07282411705a8a4c398583c6dda2c6e74))
* **python-quality:** port concerns to one TypeScript registry module ([#322](https://github.com/Falconiere/toolu/issues/322)) ([01b8bd6](https://github.com/Falconiere/toolu/commit/01b8bd6b7379f4f995fe870eed1b529dfea99362))
* **rust-quality:** port concerns to one TypeScript registry module ([#323](https://github.com/Falconiere/toolu/issues/323)) ([70c446a](https://github.com/Falconiere/toolu/commit/70c446a29be00e70a4f5abdacaa058fd0688fc5f))
* **statusline:** port statusline, collect-status, setup and status to Bun ([#319](https://github.com/Falconiere/toolu/issues/319)) ([f876c14](https://github.com/Falconiere/toolu/commit/f876c1435bf7a3eacb3942ab48b536a5d315a52a))
* **tooling:** plugin bundle pipeline with committed hooks/dist and drift check ([#296](https://github.com/Falconiere/toolu/issues/296)) ([f8b1779](https://github.com/Falconiere/toolu/commit/f8b1779c9c845c799c3b16f55bd778e6c8bdc57d))
* **tooling:** port guardrails, tooling scripts and benchmarks to TypeScript ([#304](https://github.com/Falconiere/toolu/issues/304)) ([fcda8ea](https://github.com/Falconiere/toolu/commit/fcda8ea46e6160cce32e26c7d30dcfee035bec6c))
* **toolu:** complete Bun-only hook migration ([#328](https://github.com/Falconiere/toolu/issues/328)) ([845c61d](https://github.com/Falconiere/toolu/commit/845c61d7ad884c6fe39bf6cf76a62464d4f5b6d6))
* **toolu:** native bash-commands, commit-gate and quality-gate PreToolUse gates ([#315](https://github.com/Falconiere/toolu/issues/315)) ([1ca4dcc](https://github.com/Falconiere/toolu/commit/1ca4dcc3fd05280f8441e0d6df346dcb7cd8d7ef))
* **toolu:** port context-budget, debug helpers and setup script to Bun ([#317](https://github.com/Falconiere/toolu/issues/317)) ([bda81dd](https://github.com/Falconiere/toolu/commit/bda81dd268b5e90e9a7edefcb447ceb2dfe7bf53))
* **toolu:** port pre-tool workflow gates to TypeScript ([#320](https://github.com/Falconiere/toolu/issues/320)) ([d135c04](https://github.com/Falconiere/toolu/commit/d135c0445ac32ec3ea2adf9a96375855dc490b2c))
* **toolu:** PostToolUse dispatcher in TypeScript with native gate-status and push-waiver ([#314](https://github.com/Falconiere/toolu/issues/314)) ([a8b0c9c](https://github.com/Falconiere/toolu/commit/a8b0c9c9680d6d54cde867c042a96cf2776c1b94))
* **toolu:** PreToolUse dispatcher in TypeScript with per-module bash fallback ([#310](https://github.com/Falconiere/toolu/issues/310)) ([12148ab](https://github.com/Falconiere/toolu/commit/12148ab66aabe5ab3c6ae6c0a2fd4be05efe4351))
* **toolu:** session lifecycle hooks on Bun ([#311](https://github.com/Falconiere/toolu/issues/311)) ([2386d4f](https://github.com/Falconiere/toolu/commit/2386d4f362066f7042f9e11bc1c9d1fc705108eb))
* **ts-quality:** port concerns to registry module ([#318](https://github.com/Falconiere/toolu/issues/318)) ([c50c6bd](https://github.com/Falconiere/toolu/commit/c50c6bd9bd2d132192e86638c65bef9c3065e18a))


### Bug Fixes

* **jev:** avoid false Codex availability reports ([#329](https://github.com/Falconiere/toolu/issues/329)) ([a6d5c5a](https://github.com/Falconiere/toolu/commit/a6d5c5a98f53f1dc54346bdd7077731623573d5b))

## [7.6.0](https://github.com/Falconiere/toolu/compare/v7.5.0...v7.6.0) (2026-09-28)


### Features

* **pr-babysit:** Jev-routed claude/codex/cursor fixers in herdr worktrees ([#292](https://github.com/Falconiere/toolu/issues/292)) ([1176519](https://github.com/Falconiere/toolu/commit/1176519f40e4abda48b47becb4e3e641c997569a))

## [7.5.0](https://github.com/Falconiere/toolu/compare/v7.4.1...v7.5.0) (2026-09-27)


### Features

* **cli:** show live plugin installation progress ([#290](https://github.com/Falconiere/toolu/issues/290)) ([712bcea](https://github.com/Falconiere/toolu/commit/712bcead216678beef0bc4f650b55c09fbd95d05))

## [7.4.1](https://github.com/Falconiere/toolu/compare/v7.4.0...v7.4.1) (2026-09-27)


### Bug Fixes

* **opencode:** repair npm publish, bootstrap lockout, and default entry ([#288](https://github.com/Falconiere/toolu/issues/288)) ([ee8aa41](https://github.com/Falconiere/toolu/commit/ee8aa41f790d8ede95e1d9c95ce65fcf52d7748a)), closes [#287](https://github.com/Falconiere/toolu/issues/287)

## [7.4.0](https://github.com/Falconiere/toolu/compare/v7.3.0...v7.4.0) (2026-09-27)


### Features

* **epic-orchestrator:** multi-tracker, multi-host workers with guardrails ([#282](https://github.com/Falconiere/toolu/issues/282)) ([2cec3c9](https://github.com/Falconiere/toolu/commit/2cec3c9991906b0196ac25876a9fcdde9a7830fa))

## [7.3.0](https://github.com/Falconiere/toolu/compare/v7.2.0...v7.3.0) (2026-09-26)


### Features

* **brainstorm:** extract brainstorm into its own plugin ([#280](https://github.com/Falconiere/toolu/issues/280)) ([edc96d8](https://github.com/Falconiere/toolu/commit/edc96d8692c56974a644d5c1fbcfe67a727dedca))

## [7.2.0](https://github.com/Falconiere/toolu/compare/v7.1.0...v7.2.0) (2026-09-25)


### Features

* **delivery-flow:** unify delivery workflow ([#245](https://github.com/Falconiere/toolu/issues/245)) ([63a4340](https://github.com/Falconiere/toolu/commit/63a4340d3a3c2fe764bdb1409138e09a2a961db0))

## [7.1.0](https://github.com/Falconiere/toolu/compare/v7.0.0...v7.1.0) (2026-09-24)


### Features

* **epic-orchestrator:** marketplace plugin with Bun CLIs ([#243](https://github.com/Falconiere/toolu/issues/243)) ([3389675](https://github.com/Falconiere/toolu/commit/33896753b15443e4f3a41e559a1ad5c184e7749b))

## [7.0.0](https://github.com/Falconiere/toolu/compare/v6.8.2...v7.0.0) (2026-09-24)


### ⚠ BREAKING CHANGES

* **cli:** the install command is `npx @toolu/plugins <verb>`. `@toolu/cli` and its `toolu plugins <verb>` grammar are no longer published, and the unbuilt `agents` noun is gone.

### Features

* **cli:** interactive host and plugin prompts ([#242](https://github.com/Falconiere/toolu/issues/242)) ([9ca8ef9](https://github.com/Falconiere/toolu/commit/9ca8ef917e69358146e11c016a3b0ff736ada28f))
* **cli:** publish the CLI as @toolu/plugins so `npx @toolu/plugins install` works everywhere ([#240](https://github.com/Falconiere/toolu/issues/240)) ([2137060](https://github.com/Falconiere/toolu/commit/21370607ccdcdeffa2b33c1f8bc4492e3bd143f3))

## [6.8.2](https://github.com/Falconiere/toolu/compare/v6.8.1...v6.8.2) (2026-09-23)


### Bug Fixes

* **release:** wait for npm propagation before the publish job goes green ([#237](https://github.com/Falconiere/toolu/issues/237)) ([5d9f060](https://github.com/Falconiere/toolu/commit/5d9f0601a7cd5cc9c531383243eff7f5e657e59f))

## [6.8.1](https://github.com/Falconiere/toolu/compare/v6.8.0...v6.8.1) (2026-09-22)


### Bug Fixes

* **npm:** scope the CLI as @toolu/cli and ship a README and LICENSE ([#235](https://github.com/Falconiere/toolu/issues/235)) ([cd6306b](https://github.com/Falconiere/toolu/commit/cd6306bcddec35f1c5bacf14e4ba7a656d877666))

## [6.8.0](https://github.com/Falconiere/toolu/compare/v6.7.0...v6.8.0) (2026-09-22)


### Features

* **opencode:** publish @toolu/core and @toolu/opencode with the bash gates bundled ([#233](https://github.com/Falconiere/toolu/issues/233)) ([b852630](https://github.com/Falconiere/toolu/commit/b852630ba53e6dbf02c9f10a69cb4df82716cf34))

## [6.7.0](https://github.com/Falconiere/toolu/compare/v6.6.0...v6.7.0) (2026-09-22)


### Features

* **release:** publish the toolu CLI to npm and fix its version drift ([#231](https://github.com/Falconiere/toolu/issues/231)) ([9dc7f7b](https://github.com/Falconiere/toolu/commit/9dc7f7b9b147a749fd641e71ad602471db32b2fe))

## [6.6.0](https://github.com/Falconiere/toolu/compare/v6.5.0...v6.6.0) (2026-09-22)


### Features

* **cli:** toolu CLI — catalog, host adapters, and the plugins verbs ([#229](https://github.com/Falconiere/toolu/issues/229)) ([9250549](https://github.com/Falconiere/toolu/commit/9250549d3efbb903b2ec8c89701275678d69dd5a))

## [6.5.0](https://github.com/Falconiere/toolu/compare/v6.4.0...v6.5.0) (2026-09-22)


### Features

* **conformance:** fixture matrix for bridge bootstrap and gates ([#212](https://github.com/Falconiere/toolu/issues/212)) ([#224](https://github.com/Falconiere/toolu/issues/224)) ([1fd7e32](https://github.com/Falconiere/toolu/commit/1fd7e322d687218c8c9570872fff4f567401944e))
* **core:** Zod contracts and argv bash bridge ([#210](https://github.com/Falconiere/toolu/issues/210)) ([#220](https://github.com/Falconiere/toolu/issues/220)) ([7c4c925](https://github.com/Falconiere/toolu/commit/7c4c925b9346c545683674c0f56395d78de07a42))
* **opencode:** generate portable skills/agents/commands surface ([#206](https://github.com/Falconiere/toolu/issues/206)) ([#223](https://github.com/Falconiere/toolu/issues/223)) ([bf999bf](https://github.com/Falconiere/toolu/commit/bf999bfb8531fb7cd47eb16ddd8f254b1af99ddd))
* **opencode:** host bootstrap, inventory, and registry readiness ([#211](https://github.com/Falconiere/toolu/issues/211)) ([#221](https://github.com/Falconiere/toolu/issues/221)) ([88eb746](https://github.com/Falconiere/toolu/commit/88eb7469d9b063ab60b4e68fc567f0c57d824142))
* **opencode:** wire permission.evaluate to core bridge ([#204](https://github.com/Falconiere/toolu/issues/204)) ([#222](https://github.com/Falconiere/toolu/issues/222)) ([bff27d6](https://github.com/Falconiere/toolu/commit/bff27d6a080990fba56b3f010c0b22a7ac8e36f2))
* **tooling:** adopt toolu-conventions TS guardrails ([#213](https://github.com/Falconiere/toolu/issues/213)) ([#218](https://github.com/Falconiere/toolu/issues/218)) ([002ff63](https://github.com/Falconiere/toolu/commit/002ff6396ba7f19ef8dfaf21d96c5aa2673fabec))
* **tooling:** gate coverage inventory and matrix ([#209](https://github.com/Falconiere/toolu/issues/209)) ([#217](https://github.com/Falconiere/toolu/issues/217)) ([3b920b3](https://github.com/Falconiere/toolu/commit/3b920b3ef15795de1a50b38d0e68d140a6043cf8))
* **tooling:** portable-core contracts and OpenCode capability probe ([#205](https://github.com/Falconiere/toolu/issues/205)) ([#215](https://github.com/Falconiere/toolu/issues/215)) ([eabad7e](https://github.com/Falconiere/toolu/commit/eabad7e8093920f9adf0e86ebb2b1b8babb13889))
* **workspace:** Bun packages skeleton and CI TS lane ([#208](https://github.com/Falconiere/toolu/issues/208)) ([#219](https://github.com/Falconiere/toolu/issues/219)) ([ceac986](https://github.com/Falconiere/toolu/commit/ceac98625623979e727ea8b02f1d579307c9aa69))

## [6.4.0](https://github.com/Falconiere/toolu/compare/v6.3.1...v6.4.0) (2026-09-21)


### Features

* **jev:** use evidence-based judgments throughout problem solving ([b1277f6](https://github.com/Falconiere/toolu/commit/b1277f68a48dc043ecb2707646fe1829f0e56d4e))


### Bug Fixes

* **jev:** tighten ongoing-use reminder assertions ([ab95d37](https://github.com/Falconiere/toolu/commit/ab95d37f7c9d72667f1213d25fd4865cad7440aa))

## [6.3.1](https://github.com/Falconiere/toolu/compare/v6.3.0...v6.3.1) (2026-09-20)


### Bug Fixes

* **agents:** restore CLAUDE.md pointer so Claude Code reaches AGENTS.md ([8e7fab6](https://github.com/Falconiere/toolu/commit/8e7fab6ce6eec5de090b029dd0be648530c898b8))
* **workflows:** address PR review feedback ([7d450ce](https://github.com/Falconiere/toolu/commit/7d450ce6d55e3f4646566f5552e627d7a2cf952c))

## [6.3.0](https://github.com/Falconiere/toolu/compare/v6.2.0...v6.3.0) (2026-09-20)


### Features

* **pr-babysit:** add reducer, tick orchestrator and write side ([b0520e5](https://github.com/Falconiere/toolu/commit/b0520e5e37eacc1f3a1ad5a3762a71410cb9d6ac))
* **pr-babysit:** ship tick helper libs and collector ([4356d52](https://github.com/Falconiere/toolu/commit/4356d52fcb8dd6fd148913d0768217ed9690ee70))


### Bug Fixes

* **pr-babysit:** address CI review round 1 ([1e69667](https://github.com/Falconiere/toolu/commit/1e69667ecad334ba680daed5bfb3406f3fa416b3))
* **pr-babysit:** address CI review round 2 and close two residue windows ([39f7aa8](https://github.com/Falconiere/toolu/commit/39f7aa8729bdadbf10f567f143d2d117cf508b8f))
* **pr-babysit:** pass GraphQL string variables raw and validate state identity ([b8823f3](https://github.com/Falconiere/toolu/commit/b8823f398127a31df9f0b3147b2b83768fd08b63))
* **pr-babysit:** test the head-moved retry and state resolve error codes precisely ([1524020](https://github.com/Falconiere/toolu/commit/15240206d4e1cf9c0ea3d6673e03d34647ac74f7))
* **toolu,toolu-review:** accept detached-worktree pushes with a refspec ([d09f0aa](https://github.com/Falconiere/toolu/commit/d09f0aac74d6409fa457e77fbca6133f42f87cf4))

## [6.2.0](https://github.com/Falconiere/toolu/compare/v6.1.1...v6.2.0) (2026-09-20)


### Features

* **jev:** enforce Jev on every task and align wrapper with live docs ([a96095e](https://github.com/Falconiere/toolu/commit/a96095efedd1904c07b54ea36f5634f9d4157ec9))


### Bug Fixes

* **jev:** address PR review feedback ([c489ea4](https://github.com/Falconiere/toolu/commit/c489ea45462a5d2c1c1dca603e21f49ab29aff22))
* **jev:** tighten path assertions and retry a 000 status ([07bfd94](https://github.com/Falconiere/toolu/commit/07bfd942222c9fc3eaf7ae05b8b290ee8909769c))

## [6.1.1](https://github.com/Falconiere/toolu/compare/v6.1.0...v6.1.1) (2026-09-20)


### Bug Fixes

* **codex:** address PR review feedback ([a66205d](https://github.com/Falconiere/toolu/commit/a66205d7ef14d282757c779fa617b31b263ffcdb))
* **codex:** drain pre-compact hook input ([7c8759e](https://github.com/Falconiere/toolu/commit/7c8759ea795b2bd25f736a2f7d6d09b88e89ea5f))
* **codex:** handle pre-compact hook output ([1344624](https://github.com/Falconiere/toolu/commit/134462447a828ad1aa63ba30d9a0aaf113a775a2))

## [6.1.0](https://github.com/Falconiere/toolu/compare/v6.0.0...v6.1.0) (2026-09-20)


### Features

* **statusline:** display Jev readiness ([4a085ad](https://github.com/Falconiere/toolu/commit/4a085adec4930c294ca84b1da5def554a0a6a499))


### Bug Fixes

* **statusline:** preserve no-workspace rendering and tighten checks ([7ea0e1c](https://github.com/Falconiere/toolu/commit/7ea0e1c07418b4aef5606036907f71e18dd28567))
* **statusline:** skip project reads without a workspace ([c8d07d8](https://github.com/Falconiere/toolu/commit/c8d07d846b8159220d918fb7a98473fc199a6e77))

## [6.0.0](https://github.com/Falconiere/toolu/compare/v5.4.0...v6.0.0) (2026-09-20)


### ⚠ BREAKING CHANGES

* a push-review state file listing only `caveman:cavecrew-reviewer` no longer satisfies the push-review gate. Re-review with /code-review or toolu-review:review to regenerate it.

### Features

* remove the caveman integration entirely ([e3e3dae](https://github.com/Falconiere/toolu/commit/e3e3daec4e3c179c6cbeddf954d4252805d72ec3))

## [5.4.0](https://github.com/Falconiere/toolu/compare/v5.3.0...v5.4.0) (2026-09-19)


### Features

* **jev:** add typed-judgment plugin over TypeSafe System One ([85fed7b](https://github.com/Falconiere/toolu/commit/85fed7b3d7f99f928fbba97d0af293c3f7b66a3f))


### Bug Fixes

* **jev:** apply the CI reviewer's three findings ([c536330](https://github.com/Falconiere/toolu/commit/c5363308d3585a26bfae3cfece5d81e080215031))
* **jev:** integrate conditional workflow use and reliable transport ([3366908](https://github.com/Falconiere/toolu/commit/3366908edba62de9284d0b9399034c1e92fad4ee))
* **jev:** protect credentials and address review feedback ([591ba19](https://github.com/Falconiere/toolu/commit/591ba199eda1b5b63f8560c40f9d1d6b4619075c))
* **jev:** tighten the wrapper's option contract and its tests ([ae9ab1c](https://github.com/Falconiere/toolu/commit/ae9ab1c12bb9790cf3c7ef99f8c1024eb3c3e69c))

## [5.3.0](https://github.com/Falconiere/toolu/compare/v5.2.0...v5.3.0) (2026-09-15)


### Features

* **comemory:** retire legacy toolu plugin ([22c7314](https://github.com/Falconiere/toolu/commit/22c731418c3f1d7823439724b98e1a3e30db95e2))

## [5.2.0](https://github.com/Falconiere/toolu/compare/v5.1.0...v5.2.0) (2026-09-07)


### Features

* **workflow:** adopt adaptive delivery chain ([b8991cd](https://github.com/Falconiere/toolu/commit/b8991cd20a3be6eb538cebc34858b995103004c0))


### Bug Fixes

* **workflow:** attest the committed delivery diff ([47f9388](https://github.com/Falconiere/toolu/commit/47f93882745e4cb8d7d6053fff42d3ed58908045))
* **workflow:** clarify delivery artifacts ([3811fed](https://github.com/Falconiere/toolu/commit/3811fedfd764f95ec8de5787f13012fc4d71ec69))
* **workflow:** require one final ledger verification ([0292340](https://github.com/Falconiere/toolu/commit/0292340b32575fcc8ff96b49f4154237120d4f3c))

## [5.1.0](https://github.com/Falconiere/toolu/compare/v5.0.0...v5.1.0) (2026-09-06)


### Features

* **brainstorm:** add adaptive triage ([e57459d](https://github.com/Falconiere/toolu/commit/e57459d95c15753e81a7759df50f93ca09771918))


### Bug Fixes

* **brainstorm:** link routing rubric ([9eac919](https://github.com/Falconiere/toolu/commit/9eac919a8c05a3d68465633b7ba50904a324b129))
* **brainstorm:** restore routing rubric link ([f2a29be](https://github.com/Falconiere/toolu/commit/f2a29be08e8491571bec2602326d403b2abc97da))

## [5.0.0](https://github.com/Falconiere/toolu/compare/v4.10.2...v5.0.0) (2026-09-03)


### ⚠ BREAKING CHANGES

* **hooks:** protectedFiles, mcpBlocker and bashCommands now prompt the user by default instead of hard-denying. Approving lets the call through. Restore the old behavior with {"gates":{"protectedFiles":{"mode":"block"},"mcpBlocker":{"mode":"block"}, "bashCommands":{"mode":"block"}}} or {"gates":{"preset":"strict"}}.

### Bug Fixes

* **hooks:** close protected-files Bash bypass, fix misleading deny message ([#177](https://github.com/Falconiere/toolu/issues/177)) ([d143c83](https://github.com/Falconiere/toolu/commit/d143c83e409bec0903f308a117acdb57a74c7477))

## [4.10.2](https://github.com/Falconiere/toolu/compare/v4.10.1...v4.10.2) (2026-09-01)


### Bug Fixes

* **rust-quality:** exempt colocated tests under src/ from production rules ([#174](https://github.com/Falconiere/toolu/issues/174)) ([b867e16](https://github.com/Falconiere/toolu/commit/b867e16349d5121950e6811bb66a91cf31af961e))

## [4.10.1](https://github.com/Falconiere/toolu/compare/v4.10.0...v4.10.1) (2026-09-01)


### Bug Fixes

* **rust-quality:** exempt #[path]-wired test modules and test-file allow headers ([#171](https://github.com/Falconiere/toolu/issues/171)) ([4fbcc19](https://github.com/Falconiere/toolu/commit/4fbcc197b3f529bf669a299b324bb3f3c19468b0))

## [4.10.0](https://github.com/Falconiere/toolu/compare/v4.9.0...v4.10.0) (2026-08-31)


### Features

* **python-quality:** add Python quality gate plugin + Rust colocated tests ([#165](https://github.com/Falconiere/toolu/issues/165)) ([fcf7d5d](https://github.com/Falconiere/toolu/commit/fcf7d5dab72442e74e602087daed9bde94b9a89b))

## [4.9.0](https://github.com/Falconiere/toolu/compare/v4.8.0...v4.9.0) (2026-08-31)


### Features

* **toolu:** stop prompting on default gates and workflow skills ([#163](https://github.com/Falconiere/toolu/issues/163)) ([8db67b6](https://github.com/Falconiere/toolu/commit/8db67b67f2cb246b007cdf14bb8d7a5ff0d4a813))

## [4.8.0](https://github.com/Falconiere/toolu/compare/v4.7.1...v4.8.0) (2026-08-27)


### Features

* **comemory:** add project-skills self-learning harness ([#161](https://github.com/Falconiere/toolu/issues/161)) ([84916b1](https://github.com/Falconiere/toolu/commit/84916b104591bc6488ef0df48186b77372c2b8f3))

## [4.7.1](https://github.com/Falconiere/toolu/compare/v4.7.0...v4.7.1) (2026-08-27)


### Bug Fixes

* **pr-babysit:** surface Top-N must-fix, and stop superseded CI runs ([#159](https://github.com/Falconiere/toolu/issues/159)) ([a10ed16](https://github.com/Falconiere/toolu/commit/a10ed16163ced2da6d8274e26f54026b7ca66f62))

## [4.7.0](https://github.com/Falconiere/toolu/compare/v4.6.0...v4.7.0) (2026-08-27)


### Features

* **toolu:** gates as configurable modes, relaxed defaults, self-cleaning state ([#153](https://github.com/Falconiere/toolu/issues/153)) ([13015b5](https://github.com/Falconiere/toolu/commit/13015b578b2bc09977f488c9a9c3556bffc264e7))
* **toolu:** make inline the default and bound every delegation ([#155](https://github.com/Falconiere/toolu/issues/155)) ([1cb438e](https://github.com/Falconiere/toolu/commit/1cb438e37b741b9f9be8be70d2987edead660ba3))


### Performance Improvements

* **toolu:** let a plan step declare what its freshness depends on ([#157](https://github.com/Falconiere/toolu/issues/157)) ([640eef3](https://github.com/Falconiere/toolu/commit/640eef336286f90e3d98914794ab28dd9e945094))

## [4.6.0](https://github.com/Falconiere/toolu/compare/v4.5.0...v4.6.0) (2026-08-13)


### Features

* **codex:** add first-class plugin support ([d87b7e0](https://github.com/Falconiere/toolu/commit/d87b7e0cf1a6b892327e6fc1df244295fe7be1a3))


### Bug Fixes

* **codex:** fail open when jq is unavailable ([193f373](https://github.com/Falconiere/toolu/commit/193f37356ebd2460033321e44df74a089c4e82ad))

## [4.5.0](https://github.com/Falconiere/toolu/compare/v4.4.0...v4.5.0) (2026-08-10)


### Features

* **toolu:** add deep-research skill — brainstorm-first cited research pipeline ([9db0ceb](https://github.com/Falconiere/toolu/commit/9db0ceb424ef5b95fa99d50b489cc14ee8123b87))


### Bug Fixes

* **toolu:** address PR review feedback ([657bc01](https://github.com/Falconiere/toolu/commit/657bc01eb97a4eaa89e68b8e3adbb0fba5f9eb4a))

## [4.4.0](https://github.com/Falconiere/toolu/compare/v4.3.0...v4.4.0) (2026-08-10)


### Features

* **brainstorm:** ask in rounds with options instead of one prose pass ([5f24e52](https://github.com/Falconiere/toolu/commit/5f24e520551ba329128fc34686c5d632684324b2))

## [4.3.0](https://github.com/Falconiere/toolu/compare/v4.2.1...v4.3.0) (2026-08-10)


### Features

* **statusline:** show the Claude account's email domain ([3f7640a](https://github.com/Falconiere/toolu/commit/3f7640aff33dc3c35c8af5ed57cd46eed195d17c))


### Bug Fixes

* **statusline:** tighten two bot-flagged test assertions ([f65a159](https://github.com/Falconiere/toolu/commit/f65a159b2e48ff170144aaf1fe8d26304082d310))

## [4.2.1](https://github.com/Falconiere/toolu/compare/v4.2.0...v4.2.1) (2026-07-31)


### Bug Fixes

* **toolu:** make the agent-tier pre-tool hook executable ([#143](https://github.com/Falconiere/toolu/issues/143)) ([5e7f112](https://github.com/Falconiere/toolu/commit/5e7f1124a105b65b383e0611f687f141aff25153))

## [4.2.0](https://github.com/Falconiere/toolu/compare/v4.1.1...v4.2.0) (2026-07-31)


### Features

* **toolu:** workflow harness v2 — unified verdict, telemetry, hybrid enforcement ([#141](https://github.com/Falconiere/toolu/issues/141)) ([66a0a71](https://github.com/Falconiere/toolu/commit/66a0a7139a45dd83755e05014d9957829ff4b628))

## [4.1.1](https://github.com/Falconiere/toolu/compare/v4.1.0...v4.1.1) (2026-07-30)


### Bug Fixes

* **pr-babysit:** catch replied-but-unresolved threads independent of last-comment filter ([#138](https://github.com/Falconiere/toolu/issues/138)) ([cabb726](https://github.com/Falconiere/toolu/commit/cabb726686e55aa2d36b10d69ef9c1e528d7c194))

## [4.1.0](https://github.com/Falconiere/toolu/compare/v4.0.1...v4.1.0) (2026-07-29)


### Features

* **toolu:** route delegated work to a model tier by task complexity ([#137](https://github.com/Falconiere/toolu/issues/137)) ([6875c89](https://github.com/Falconiere/toolu/commit/6875c89c4be90b49b3f448e4e953e0b09b399010))


### Bug Fixes

* **pr-babysit:** strictly clear every PR comment each tick ([#135](https://github.com/Falconiere/toolu/issues/135)) ([0c488cd](https://github.com/Falconiere/toolu/commit/0c488cda5eeb5643c7648f8d73e36432d21822df))

## [4.0.1](https://github.com/Falconiere/toolu/compare/v4.0.0...v4.0.1) (2026-07-28)


### Bug Fixes

* **toolu:** gate pushes on the target repo, not the hook's cwd ([#133](https://github.com/Falconiere/toolu/issues/133)) ([adfe24c](https://github.com/Falconiere/toolu/commit/adfe24c929e750c6cad77fc132c145ac47e892ff))

## [4.0.0](https://github.com/Falconiere/toolu/compare/v3.3.0...v4.0.0) (2026-07-27)


### ⚠ BREAKING CHANGES

* pi and opencode are no longer supported hosts. Installs made via `pi install` or tooling/install-opencode.sh will not receive updates; the `pi` package manifest, the @earendil-works/pi-coding-agent dependency, and the opencode adapter are gone. Claude Code is the only supported host.

### Bug Fixes

* correct and speed up the quality gates; drop pi and opencode ([#131](https://github.com/Falconiere/toolu/issues/131)) ([47d7954](https://github.com/Falconiere/toolu/commit/47d79540dd585a41f6a209a5efa307c57ddbdd45))

## [3.3.0](https://github.com/Falconiere/toolu/compare/v3.2.1...v3.3.0) (2026-07-20)


### Features

* **agent-browser:** token-lean browser automation plugin (skill + CLI wrapper) ([#129](https://github.com/Falconiere/toolu/issues/129)) ([9ffdac3](https://github.com/Falconiere/toolu/commit/9ffdac3567e1d82612b3a26ed1c5562712c6b325))

## [3.2.1](https://github.com/Falconiere/toolu/compare/v3.2.0...v3.2.1) (2026-07-20)


### Bug Fixes

* **ts-quality:** gate the ../ import rule on a @/ alias, clean the store's as/catch ([#127](https://github.com/Falconiere/toolu/issues/127)) ([1c63157](https://github.com/Falconiere/toolu/commit/1c6315740ff314464f547e8a5d5c183ca6fd0ae6))

## [3.2.0](https://github.com/Falconiere/toolu/compare/v3.1.0...v3.2.0) (2026-07-20)


### Features

* **toolu:** add exa-search and context7 proactive-use mandates ([aed41a3](https://github.com/Falconiere/toolu/commit/aed41a30992adbee73776397700c4c92f6d329e5))


### Bug Fixes

* **comemory:** cap the symlink walk and cover relative link chains ([4f7becd](https://github.com/Falconiere/toolu/commit/4f7becd6676d11d052dc62d25c28b304db2a287d))
* **comemory:** resolve the wrapper's own path through symlinks ([e50f1a1](https://github.com/Falconiere/toolu/commit/e50f1a1da705853297dcd310b248c8801f66ef69))
* **dashboard:** address review — derive test clock from fixture, JSDoc the param ([4b88852](https://github.com/Falconiere/toolu/commit/4b88852771f329e80fc2b465d9fe7a784991c5de))
* **dashboard:** thread the injected clock through session retention ([02cc295](https://github.com/Falconiere/toolu/commit/02cc295d21f201f7387422b4eb40461ecbf2e8f8))
* **toolu:** address PR review feedback ([0ae9f6d](https://github.com/Falconiere/toolu/commit/0ae9f6d8fc7831678de332ad7fe2920491296785))
* **toolu:** point the recall hint at the published wrapper path ([a426915](https://github.com/Falconiere/toolu/commit/a426915a2de5c2f788a222e13572e35e540d761e))

## [3.1.0](https://github.com/Falconiere/toolu/compare/v3.0.0...v3.1.0) (2026-07-09)


### Features

* **jira:** add plan family to decompose ticket work ([e0d0316](https://github.com/Falconiere/toolu/commit/e0d031674aad061a0feca6a7ef7cd1f393962736))


### Bug Fixes

* **dashboard:** surface dropped config warning ([5cf58e4](https://github.com/Falconiere/toolu/commit/5cf58e4f029f615b36054a30a805946ffc698116))
* **jira:** validate the issue key before building any path ([03618c3](https://github.com/Falconiere/toolu/commit/03618c33c4432cdb87070dfdcfe2c94947857f96))
* **pr-babysit:** parse the review bot's current verdict label ([375d648](https://github.com/Falconiere/toolu/commit/375d64842006f93533e740880c007d9e7ef38af4))

## [3.0.0](https://github.com/Falconiere/toolu/compare/v2.1.1...v3.0.0) (2026-07-06)


### ⚠ BREAKING CHANGES

* **comemory:** installing toolu no longer auto-installs caveman or code-simplifier — install them yourself if you want them. The comemory persistent-memory mandate is now opt-in: run /comemory:setup once per repo to enable recall/save; users who relied on auto-activation must run it.

### Features

* **comemory:** make comemory opt-in via /comemory:setup; drop caveman + code-simplifier to optional ([c7a25bf](https://github.com/Falconiere/toolu/commit/c7a25bff78589ff723d27e2977847546de352197))


### Bug Fixes

* **comemory:** suppress setup nudge on explicit setup_done=false ([fbccb6e](https://github.com/Falconiere/toolu/commit/fbccb6e41515865cf18e3f939c18fa4cd616da11))
* **comemory:** tighten path-parity assertion + add resolver drift guards ([e41725d](https://github.com/Falconiere/toolu/commit/e41725d5c133230b4fb6dad921191521bcfc0b1c))

## [2.1.1](https://github.com/Falconiere/toolu/compare/v2.1.0...v2.1.1) (2026-06-19)


### Bug Fixes

* **pr-babysit:** add GraphQL no-suffix claude form to CI_REVIEWER ([427011a](https://github.com/Falconiere/toolu/commit/427011a46a968ab2707875f478a7e5aa4b84e354))
* **pr-babysit:** reply to CI bot inline threads, drop summary comments ([f7f38ba](https://github.com/Falconiere/toolu/commit/f7f38baa6649f04d633b73677088188ca4ebe026))

## [2.1.0](https://github.com/Falconiere/toolu/compare/v2.0.0...v2.1.0) (2026-06-19)


### Features

* **plan-ledger:** enrich step schema with ac_refs, retries, depends_on, input ([e0688a3](https://github.com/Falconiere/toolu/commit/e0688a395bf9b4190054f6a84eada85ee0d4adbc))

## [2.0.0](https://github.com/Falconiere/toolu/compare/v1.23.0...v2.0.0) (2026-06-18)


### ⚠ BREAKING CHANGES

* **design:** the design-review skill is renamed to design and is now invoked as /design <command> [target].

### Features

* **debug:** add break-glass debug skill with evidence helpers ([7f3be16](https://github.com/Falconiere/toolu/commit/7f3be166acaf4c859eada7dbea3fd70245b8d855))
* **design:** replace review-only skill with /design command dispatcher ([d2c227e](https://github.com/Falconiere/toolu/commit/d2c227ed9c34cd00b40e4d0a3dd7790c7004b98d))


### Bug Fixes

* bash 3.2 portability (mapfile) and test env isolation ([80d0df9](https://github.com/Falconiere/toolu/commit/80d0df999c6066bbab75ec479d69e75ba5207a1a))

## [1.23.0](https://github.com/Falconiere/toolu/compare/v1.22.0...v1.23.0) (2026-06-18)


### Features

* **statusline:** show git working-tree status and ahead/behind in statusline ([a3915f0](https://github.com/Falconiere/toolu/commit/a3915f037beeb2f942da4ac40475cbb5c394a2fd))


### Bug Fixes

* **statusline:** use explicit -b main in ahead/behind tests for CI compat ([c4c5ef7](https://github.com/Falconiere/toolu/commit/c4c5ef7ba076af2cb53bb222e82bd941b11a3244))

## [1.22.0](https://github.com/Falconiere/toolu/compare/v1.21.0...v1.22.0) (2026-06-18)


### Features

* **design:** add design plugin with stack-aware design-review skill ([5fc238c](https://github.com/Falconiere/toolu/commit/5fc238c3d448f836939f75181a904eb5ae1c99dd))

## [1.21.0](https://github.com/Falconiere/toolu/compare/v1.20.0...v1.21.0) (2026-06-17)


### Features

* **jira:** nudge Claude to the jira skill over the Atlassian MCP ([10f06ae](https://github.com/Falconiere/toolu/commit/10f06aee0320e998eb8cc28cf565134996a552a6))

## [1.20.0](https://github.com/Falconiere/toolu/compare/v1.19.0...v1.20.0) (2026-06-17)


### Features

* **opencode:** add opencode adapter, install script, and opencode-format agents/commands ([af54ca9](https://github.com/Falconiere/toolu/commit/af54ca96bd56e5a79b784da19a6f8f01188df348))
* **tooling:** --dry-run plan, auto-draft release notes, wire curated notes into GitHub Release body ([#84](https://github.com/Falconiere/toolu/issues/84)) ([3943741](https://github.com/Falconiere/toolu/commit/3943741eb8dd22c18f730c0c59fdcb5f80deab07))
* **tooling:** automate releases with release-please ([29fc41f](https://github.com/Falconiere/toolu/commit/29fc41f8c1ac54baf3b504c17047f01dbf081c39))


### Bug Fixes

* **opencode:** address review comments on the opencode port ([1706d44](https://github.com/Falconiere/toolu/commit/1706d44571c3a8bc1e496105c5553742943c229a))
* **opencode:** guard unbound TOOLU_CONFIG_DIR in install script ([6111a7a](https://github.com/Falconiere/toolu/commit/6111a7a584bd3166a988f3810de55c0593f412af))
* **release:** check out repo so the package.json sync step has files ([fce0dc4](https://github.com/Falconiere/toolu/commit/fce0dc41465bc86684eea7115e67523cc2941c53))
* **release:** switch release-please to whole-repo single-version mode ([31b9d8a](https://github.com/Falconiere/toolu/commit/31b9d8ad543de8dda6602cd2a77d42f30f2ae12c))
