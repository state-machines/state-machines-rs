# Changelog

## [0.36.2](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.36.1...state-machines-v0.36.2) (2026-12-09)


### Bug Fixes

* gate dynamic codegen on the facade's features ([1e436d4](https://github.com/state-machines/state-machines-rs/commit/1e436d4ca6b49e48b169eb5338ce553776496ebc))
* stop forwarding dynamic to the macro ([862e4e2](https://github.com/state-machines/state-machines-rs/commit/862e4e2bee3de318cb731c8e347d6c6f748de66c))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-macro bumped from 0.35.1 to 0.36.0

## [0.36.1](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.36.0...state-machines-v0.36.1) (2026-11-23)


### Bug Fixes

* restore the published state-machines-macro 0.35 baseline ([160cc51](https://github.com/state-machines/state-machines-rs/commit/160cc51eabee8c428cf13dcd3230a2d4d81fbd54))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-macro bumped from 0.35.0 to 0.35.1

## [0.36.0](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.35.0...state-machines-v0.36.0) (2026-11-23)


### ⚠ BREAKING CHANGES

* support allocator-free typestate machines

### Features

* support allocator-free typestate machines ([4bd822d](https://github.com/state-machines/state-machines-rs/commit/4bd822d3f8e3be105befab5b2b209c94fe29af59))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-core bumped from 0.15.0 to 0.16.0
    * state-machines-macro bumped from 0.35.0 to 0.31.0

## [0.35.0](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.34.2...state-machines-v0.35.0) (2026-11-17)


### ⚠ BREAKING CHANGES

* event methods of machines declaring `error: E` return `TransitionFailure<Self, Target, E>` instead of `(Self, EventError<E>)`. An around AfterSuccess Abort no longer fails the event, and a failing after callback, entry hook or completion hook keeps the target state (`TransitionFailure::Committed` / `DynamicError::CommittedCallbackFailed`) instead of reverting to the source state; on_error no longer runs for those failures.
* callback order changes for machines with around callbacks, and schema JSON uses `callbacks` instead of `before`/`around`/`after`.

### Features

* make the state change the commit point, as in Ruby ([d6f1401](https://github.com/state-machines/state-machines-rs/commit/d6f1401132a81ea503b11d956305648dc293e712))
* run transition callbacks in Ruby state_machines order ([2362bb3](https://github.com/state-machines/state-machines-rs/commit/2362bb32e041f989bb4b926fe126665ddb01a2ff))
* **schema:** emit the machine-wide callbacks block ([de33a41](https://github.com/state-machines/state-machines-rs/commit/de33a41dc0847eb35938842d46f608a076825916))


### Bug Fixes

* **macro:** append repeated top-level blocks, refuse repeated keys ([7d05293](https://github.com/state-machines/state-machines-rs/commit/7d052934168761c1f1ba5ac29a24b1be105a1b28))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-core bumped from 0.14.0 to 0.15.0
    * state-machines-macro bumped from 0.34.2 to 0.35.0

## [0.34.2](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.34.1...state-machines-v0.34.2) (2026-11-16)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-macro bumped from 0.34.1 to 0.34.2

## [0.34.1](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.34.0...state-machines-v0.34.1) (2026-11-06)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-macro bumped from 0.34.0 to 0.34.1

## [0.34.0](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.33.0...state-machines-v0.34.0) (2026-11-01)


### Features

* **macro:** resolve transition domains with harel-machines ([650f18f](https://github.com/state-machines/state-machines-rs/commit/650f18f54369660af3ef5080c1c2f79c7f4e525d))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-macro bumped from 0.33.0 to 0.34.0

## [0.33.0](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.32.1...state-machines-v0.33.0) (2026-10-31)


### Features

* re-export serde crates and hold every workspace to clippy pedantic ([49ab801](https://github.com/state-machines/state-machines-rs/commit/49ab8018ee51ae971c288f70689311398acec245))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-core bumped from 0.13.1 to 0.14.0
    * state-machines-macro bumped from 0.32.1 to 0.33.0

## [0.32.1](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.32.0...state-machines-v0.32.1) (2026-10-14)


### Bug Fixes

* **deps:** build state-machines-macro on syn 3 ([cf0f1bd](https://github.com/state-machines/state-machines-rs/commit/cf0f1bd5f3e42350dc89917eeaa70bab55298d90))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-core bumped from 0.13.0 to 0.13.1
    * state-machines-macro bumped from 0.32.0 to 0.32.1

## [0.32.0](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.31.0...state-machines-v0.32.0) (2026-10-14)


### Features

* DynamicMachine trait for generic sync dispatch ([#22](https://github.com/state-machines/state-machines-rs/issues/22)) ([bbb4980](https://github.com/state-machines/state-machines-rs/commit/bbb498037132399649a2c9c4711228cfc8297ded))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-core bumped from 0.12.0 to 0.13.0
    * state-machines-macro bumped from 0.31.0 to 0.32.0

## [0.31.0](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.30.1...state-machines-v0.31.0) (2026-10-09)


### Features

* implement Display and Error for every public error type ([027cf53](https://github.com/state-machines/state-machines-rs/commit/027cf53a4c7f83d5a2cccd6a54d64ee00f5de801))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-core bumped from 0.11.1 to 0.12.0
    * state-machines-macro bumped from 0.30.1 to 0.31.0

## [0.30.1](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.30.0...state-machines-v0.30.1) (2026-10-09)


### Bug Fixes

* **runtime:** stop rebuilding the external queue on every recall ([9ad182c](https://github.com/state-machines/state-machines-rs/commit/9ad182c01479cd24baebb332a2b7d7f88fd8487f))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-core bumped from 0.11.0 to 0.11.1
    * state-machines-macro bumped from 0.30.0 to 0.30.1

## [0.30.0](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.21.1...state-machines-v0.30.0) (2026-10-03)


### Features

* add bounded eventless transition stabilization ([12e5ab5](https://github.com/state-machines/state-machines-rs/commit/12e5ab503ff7540c2bea762f77f06c4d5215c7f2))
* add bounded queued deferred and raised event processing ([6da1943](https://github.com/state-machines/state-machines-rs/commit/6da194344a8cc94c6781c981f580542c4f4643c5))
* add cancellable activities and owned child invocation ([6d5e953](https://github.com/state-machines/state-machines-rs/commit/6d5e953f94ff0c9fa957447d9a6dde15fb192d72))
* add child-first hierarchical event selection ([ba8a017](https://github.com/state-machines/state-machines-rs/commit/ba8a017dd2292ee05a977ce73ce19de38c46758d))
* add explicit lifecycle startup and owned entry factories ([8bec661](https://github.com/state-machines/state-machines-rs/commit/8bec66112ed08ce5cbdef29cd97f92341d5de660))
* add final states and completion events ([ad6b6e9](https://github.com/state-machines/state-machines-rs/commit/ad6b6e9edc43a4bfef7e5edb9710b6b8fe8c6044))
* add guarded transition branching ([be96d2d](https://github.com/state-machines/state-machines-rs/commit/be96d2d3cff810cbcf9bed162e9b9ffbecbb7be2))
* add hierarchical lifecycle hooks ([51a248a](https://github.com/state-machines/state-machines-rs/commit/51a248a391accc2eb9a498b667b11095877dd951))
* add internal transitions ([b52e92a](https://github.com/state-machines/state-machines-rs/commit/b52e92a164b667dcd8753d66fcafab7b0b8d019a))
* add owned FSM snapshots ([8b3cb30](https://github.com/state-machines/state-machines-rs/commit/8b3cb30eb4d8fc8984244f0c44ff8880be4e1046))
* add shallow and deep history ([5d86db2](https://github.com/state-machines/state-machines-rs/commit/5d86db217d9a9ba9ea532633f15e620333858909))
* add transition failure hooks ([1a22301](https://github.com/state-machines/state-machines-rs/commit/1a22301f074334279b77a8fbd0f70d32bc07083d))
* add visit-scoped deadlines with stale timeout protection ([713be92](https://github.com/state-machines/state-machines-rs/commit/713be921e703f670d2fb11e28b7e1d9dac8d9601))
* advance parent scopes on final-child completion ([a17eae6](https://github.com/state-machines/state-machines-rs/commit/a17eae637a6b00b46216f35fa62d8c11115ba4b6))
* compose orthogonal regions with explicit fork and join ([907b1c5](https://github.com/state-machines/state-machines-rs/commit/907b1c53b44087e15e5b5669ec7007dc7e7f8486))
* declare native named orthogonal regions and owned routes ([245897b](https://github.com/state-machines/state-machines-rs/commit/245897b89605cc9e996309448f85627ae537ed76))
* declare scope-bound runtime lifecycle work ([0db9e82](https://github.com/state-machines/state-machines-rs/commit/0db9e82654f21aa60dab558530cb1045e9f33b9b))
* distinguish local and external composite transitions ([ee894f7](https://github.com/state-machines/state-machines-rs/commit/ee894f7afa0fe9baacec4f709c486b0ab8ca22ab))
* preserve composite-scoped timers and activities across local transitions ([6d3a102](https://github.com/state-machines/state-machines-rs/commit/6d3a102645ce815297aa70cf446ee1c48ebc095f))
* propagate completion through final composite states ([8192a4c](https://github.com/state-machines/state-machines-rs/commit/8192a4cbcb746d418c955b2f185eb7b2f2a10a15))
* **runtime:** add Send runtime ([533792b](https://github.com/state-machines/state-machines-rs/commit/533792bae88fda8bf8fa83a1560ce893fec9b452))
* unify owned region snapshots and history restoration ([056543e](https://github.com/state-machines/state-machines-rs/commit/056543e38f6bdd3c7bb93d6d50547c0098ac6f2e))
* validate FSM graphs ([54e023d](https://github.com/state-machines/state-machines-rs/commit/54e023d4bfb16ec82af6e9198da661e5b9ba18be))


### Bug Fixes

* define safe poisoning after interrupted dynamic dispatch ([8456dba](https://github.com/state-machines/state-machines-rs/commit/8456dba25e54687ce6ff664b2db85daf4b22b3e7))
* make typed state data access fallible ([1acfc80](https://github.com/state-machines/state-machines-rs/commit/1acfc80f321f98aadc1067b239b43a8c30518540))
* stabilize initial runner and region configurations before delivery ([9844182](https://github.com/state-machines/state-machines-rs/commit/98441821394432f1a1a604b9bd5f268ec47996e6))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-core bumped from 0.10.0 to 0.11.0
    * state-machines-macro bumped from 0.22.1 to 0.30.0

## [0.21.1](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.21.0...state-machines-v0.21.1) (2026-09-29)


### Bug Fixes

* gate introspection on the linked state-machines inspect feature ([7dae9a4](https://github.com/state-machines/state-machines-rs/commit/7dae9a499fed6121028d7ebe4a29bb0d893a1256))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-macro bumped from 0.22.0 to 0.22.1

## [0.21.0](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.20.1...state-machines-v0.21.0) (2026-09-14)


### Features

* generate can_&lt;event&gt; predicates in typestate mode ([38ae2d4](https://github.com/state-machines/state-machines-rs/commit/38ae2d48ca67a85cc41d0eda251632d8c5f7e615))
* implement global filtered callbacks block ([e7e4707](https://github.com/state-machines/state-machines-rs/commit/e7e4707ad135886a323e0899e4b4f2ff61cdebca))
* implement Inspectable, enrich schema, drop dead introspection API ([3b6a2d8](https://github.com/state-machines/state-machines-rs/commit/3b6a2d8adc6a71cce4edfe0fe08f2461a3845df1))
* implement superstate data lifecycle in typestate mode ([c69006b](https://github.com/state-machines/state-machines-rs/commit/c69006b5c71469f8164741b43583e71fd91d2edf))


### Bug Fixes

* remove dead superstate blanket-impl codegen path ([6a744f9](https://github.com/state-machines/state-machines-rs/commit/6a744f9ca497e45ac2ece9b8ba664067020fc928))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-core bumped from 0.9.0 to 0.10.0
    * state-machines-macro bumped from 0.21.0 to 0.22.0

## [0.20.1](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.20.0...state-machines-v0.20.1) (2026-06-27)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-macro bumped from 0.20.0 to 0.21.0

## [0.20.0](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.9.0...state-machines-v0.20.0) (2026-06-15)


### ⚠ BREAKING CHANGES

* `current_state()` returns the generated state enum instead of `&'static str`. Match on `{Machine}State` variants, or call `.name()` / `.to_string()` for the previous string form.

### Features

* typed runtime state enum for dynamic machines ([#12](https://github.com/state-machines/state-machines-rs/issues/12)) ([6f90319](https://github.com/state-machines/state-machines-rs/commit/6f903194d315679a1210b7907c97f7a437b7f0e6))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-macro bumped from 0.9.0 to 0.20.0

## [0.9.0](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.8.1...state-machines-v0.9.0) (2026-03-22)


### Features

* add fallible async callbacks with rollback semantics ([082611f](https://github.com/state-machines/state-machines-rs/commit/082611f5ba33e668e21725bbf81442b9b4a8a005))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-core bumped from 0.8.0 to 0.9.0
    * state-machines-macro bumped from 0.8.1 to 0.9.0

## [0.8.1](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.8.0...state-machines-v0.8.1) (2026-01-23)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-macro bumped from 0.8.0 to 0.8.1

## [0.8.0](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.7.1...state-machines-v0.8.0) (2026-01-17)


### Features

* add introspection and visualization support with Mermaid/JSON export ([#5](https://github.com/state-machines/state-machines-rs/issues/5)) ([2416648](https://github.com/state-machines/state-machines-rs/commit/2416648368151caf8a07955ce96606bc7bf30d73))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-core bumped from 0.7.0 to 0.8.0
    * state-machines-macro bumped from 0.7.1 to 0.8.0

## [0.7.1](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.7.0...state-machines-v0.7.1) (2025-11-15)


### Bug Fixes

* enable cargo-workspace plugin and update internal deps to 0.7.0 ([296c963](https://github.com/state-machines/state-machines-rs/commit/296c963bb826cdc1b818edd453d31758dcf7a1fc))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * state-machines-macro bumped from 0.7.0 to 0.7.1

## [0.7.0](https://github.com/state-machines/state-machines-rs/compare/state-machines-v0.6.0...state-machines-v0.7.0) (2025-11-15)


### Features

* add comprehensive performance benchmarks ([1f984d3](https://github.com/state-machines/state-machines-rs/commit/1f984d3b683609f322bc5f92d72f0f555aeabd88))
* add concrete context type support for embedded systems ([003500b](https://github.com/state-machines/state-machines-rs/commit/003500b9b2aeb2204dd7c060d8bbbc6fa0ca81f2))
* add concrete context type support for embedded systems ([0fd546c](https://github.com/state-machines/state-machines-rs/commit/0fd546ccdf45797257fcaa9dfb1c8a47e6659a8e))
* add dynamic dispatch mode for runtime event handling ([4472738](https://github.com/state-machines/state-machines-rs/commit/4472738f84252cb9db69acf68cf527825891765e))
* add state data accessors for dynamic mode (v0.6.0) ([4102b8f](https://github.com/state-machines/state-machines-rs/commit/4102b8f4d8e69e5db03439144de223af0dd94b92))
* add state-local storage accessors for hierarchical states ([4d24314](https://github.com/state-machines/state-machines-rs/commit/4d243147771dd62b089be5a62b94deed81a49733))
* add state-specific data accessors and automatic storage lifecycle ([d64f84f](https://github.com/state-machines/state-machines-rs/commit/d64f84fcefbd0cde802fab9352fe60e1a0fff813))
* enforce snake_case event names with validation ([586fbda](https://github.com/state-machines/state-machines-rs/commit/586fbda2e9808e43b90a753dc192f33b6a82835a))
* implement around callbacks with transaction-like semantics ([f117b83](https://github.com/state-machines/state-machines-rs/commit/f117b83945331c3380f2322f0e70400108a7bd1e))
* implement SubstateOf trait and polymorphic superstate transitions ([0f95e4a](https://github.com/state-machines/state-machines-rs/commit/0f95e4aa85d4423aec8c5b475b095102e70d1e83))
* update criterioni package ([9d6d932](https://github.com/state-machines/state-machines-rs/commit/9d6d932fa5fc0ad4e623873fb062c7135a5b8837))


### Bug Fixes

* add local README copy for packaging ([a764fc1](https://github.com/state-machines/state-machines-rs/commit/a764fc1b31e4aecb53442a55ae39011ec197ec50))
* correct README path for cargo publish ([0cc66ed](https://github.com/state-machines/state-machines-rs/commit/0cc66ed46737b0ea4aa72b3767743350f4463e15))
* correct README path in package and remove dead doc links ([50d45c6](https://github.com/state-machines/state-machines-rs/commit/50d45c681ced9ee0d78f03af1e5d1053cf42f56c))
* correct README.md path in package include ([6d62778](https://github.com/state-machines/state-machines-rs/commit/6d627786d832678a41c03265a6f84eb2e20fd0ba))
* generate superstate markers and avoid duplicate data() methods ([b0838f0](https://github.com/state-machines/state-machines-rs/commit/b0838f0312d16ff53939eaccaa8f4c8813317436))
* storage rollback corruption and clippy compliance ([4e5a5fa](https://github.com/state-machines/state-machines-rs/commit/4e5a5fa980a0b2f7ebb773d7808040ce38b1180a))
* suppress lint warnings in tests and benchmarks ([292b2e2](https://github.com/state-machines/state-machines-rs/commit/292b2e28135308628becd255b3a1ccef5fd98049))
* suppress naming convention warnings in dynamic_dispatch test ([0b5cfa9](https://github.com/state-machines/state-machines-rs/commit/0b5cfa99bed7f086d1de0a962b8ae10fddd38a30))
