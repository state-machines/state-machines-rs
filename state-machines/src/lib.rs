#![no_std]
#![cfg_attr(test, allow(non_camel_case_types, non_snake_case))]
#![doc = include_str!("../README.md")]

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "runtime-send")]
extern crate std;

/// Select runtime adapter bounds using the facade's features, not the macro host's.
#[doc(hidden)]
#[cfg(feature = "runtime-send")]
#[macro_export]
macro_rules! __sm_runtime_mode {
    (local { $($local:tt)* } send { $($send:tt)* }) => { $($send)* };
}
#[doc(hidden)]
#[cfg(not(feature = "runtime-send"))]
#[macro_export]
macro_rules! __sm_runtime_mode {
    (local { $($local:tt)* } send { $($send:tt)* }) => { $($local)* };
}

#[cfg(feature = "runtime")]
pub mod runtime;

#[doc(hidden)]
#[cfg(feature = "runtime")]
#[macro_export]
macro_rules! __sm_require_runtime {
    () => {};
}
#[doc(hidden)]
#[cfg(not(feature = "runtime"))]
#[macro_export]
macro_rules! __sm_require_runtime {
    () => {
        compile_error!("runtime declarations require the state-machines runtime feature");
    };
}

#[doc(hidden)]
#[cfg(feature = "runtime")]
#[macro_export]
macro_rules! __sm_if_runtime {
    ($($item:tt)*) => { $($item)* };
}

#[doc(hidden)]
#[cfg(not(feature = "runtime"))]
#[macro_export]
macro_rules! __sm_if_runtime {
    ($($item:tt)*) => {};
}

#[doc(hidden)]
pub mod __private {
    #[cfg(feature = "alloc")]
    pub use alloc::boxed::Box;
    #[cfg(feature = "alloc")]
    pub use alloc::string::String;
    #[cfg(feature = "alloc")]
    pub use alloc::vec;
    #[cfg(feature = "alloc")]
    pub use alloc::vec::Vec;
    #[cfg(feature = "serde")]
    pub use serde;
}

#[doc(hidden)]
#[cfg(feature = "serde")]
#[macro_export]
macro_rules! __sm_if_serde {
    ($($item:tt)*) => { $($item)* };
}

#[doc(hidden)]
#[cfg(not(feature = "serde"))]
#[macro_export]
macro_rules! __sm_if_serde {
    ($($item:tt)*) => {};
}

/// Emit the macro-generated introspection code only when this crate's
/// `inspect` feature is on.
///
/// The gate has to live here, not in the proc-macro: the macro is built once
/// for the host with features unified across build-dependencies, so it cannot
/// tell whether the `state-machines` a caller links exports `MachineSchema`.
#[doc(hidden)]
#[cfg(feature = "inspect")]
#[macro_export]
macro_rules! __sm_if_inspect {
    ($($item:tt)*) => { $($item)* };
}

#[doc(hidden)]
#[cfg(not(feature = "inspect"))]
#[macro_export]
macro_rules! __sm_if_inspect {
    ($($item:tt)*) => {};
}

/// Emit a machine's dynamic-dispatch code by what the facade a caller links
/// provides, for the same reason as `__sm_if_inspect`: the macro's own
/// features are unified across every crate of the build.
///
/// - `declared { .. }`: the machine says `dynamic: true`. Kept whenever this
///   crate has `alloc`, which the generated code needs; without it the
///   caller gets a `compile_error!` naming the feature.
/// - `implied { .. }`: the machine does not say it. Kept only when this
///   crate's `dynamic` feature is on.
#[doc(hidden)]
#[cfg(feature = "dynamic")]
#[macro_export]
macro_rules! __sm_dynamic {
    (declared { $($item:tt)* }) => { $($item)* };
    (implied { $($item:tt)* }) => { $($item)* };
}

#[doc(hidden)]
#[cfg(all(feature = "alloc", not(feature = "dynamic")))]
#[macro_export]
macro_rules! __sm_dynamic {
    (declared { $($item:tt)* }) => { $($item)* };
    (implied { $($item:tt)* }) => {};
}

#[doc(hidden)]
#[cfg(not(feature = "alloc"))]
#[macro_export]
macro_rules! __sm_dynamic {
    (declared { $($item:tt)* }) => {
        compile_error!(
            "`dynamic: true` requires the state-machines `alloc` feature (or `dynamic`)"
        );
    };
    (implied { $($item:tt)* }) => {};
}

/// A declaration that only means something in dynamic mode (`runtime:`
/// rules, `snapshot: true`) on a machine that does not say `dynamic: true`:
/// fine when this crate's `dynamic` feature is on, a `compile_error!`
/// otherwise.
#[doc(hidden)]
#[cfg(feature = "dynamic")]
#[macro_export]
macro_rules! __sm_require_dynamic {
    ($($message:tt)*) => {};
}

#[doc(hidden)]
#[cfg(not(feature = "dynamic"))]
#[macro_export]
macro_rules! __sm_require_dynamic {
    ($($message:tt)*) => {
        compile_error!($($message)*);
    };
}

pub mod core {
    pub use state_machines_core::*;
}

pub use state_machines_core::{
    AroundOutcome, AroundStage, CallbackError, CompletionEvent, DynamicError, DynamicMachine,
    EventError, MachineState, SnapshotError, SubstateOf, TransitionError, TransitionErrorKind,
    TransitionFailure,
};
pub use state_machines_macro::state_machine;

/// The `serde` the snapshot and schema types derive against. Derive your own
/// payload types against it with `#[serde(crate = "state_machines::serde")]`
/// and you need no `serde` entry of your own.
#[cfg(feature = "serde")]
pub use serde;
/// The `serde_json` behind `MachineSchema::to_json`, for parsing schemas and
/// snapshots back without a dependency of your own.
#[cfg(feature = "std")]
pub use state_machines_core::serde_json;

#[cfg(feature = "inspect")]
pub use state_machines_core::{
    CallbackKind, CallbackSchema, DeadlineSchema, DiagnosticLevel, EventSchema, Inspectable,
    MachineCallbackSchema, MachineErrorCallbackSchema, MachineSchema, RegionEventSchema,
    RegionSchema, RuntimeLifecycleSchema, SchemaDiagnostic, StateLifecycleSchema, SuperstateSchema,
    TransitionSchema,
};

/// Abort an around callback with a guard-style error.
///
/// Around callbacks receive an [`AroundStage`] and return an
/// [`AroundOutcome`]; this macro builds the `Abort` arm without spelling
/// out the [`TransitionError`](core::TransitionError) by hand.
///
/// ```rust,ignore
/// use state_machines::{abort_guard, core::{AroundOutcome, AroundStage}};
///
/// fn resource_wrapper(&self, stage: AroundStage) -> AroundOutcome<Idle> {
///     if matches!(stage, AroundStage::Before) && !self.check_resources() {
///         // state marker, event name, failing guard
///         return abort_guard!(Idle, "provision", check_resources);
///     }
///     AroundOutcome::Proceed
/// }
/// ```
#[macro_export]
macro_rules! abort_guard {
    ($from:expr, $event:expr, $guard:ident) => {
        $crate::core::AroundOutcome::Abort($crate::core::TransitionError::guard_failed(
            $from,
            $event,
            stringify!($guard),
        ))
    };
    ($from:expr, $event:expr, $guard:expr) => {
        $crate::core::AroundOutcome::Abort($crate::core::TransitionError::guard_failed(
            $from, $event, $guard,
        ))
    };
}

/// Abort an around callback with a custom [`TransitionErrorKind`](core::TransitionErrorKind).
///
/// ```rust,ignore
/// use state_machines::{abort_with, core::{AroundOutcome, AroundStage, TransitionErrorKind}};
///
/// fn quota_wrapper(&self, stage: AroundStage) -> AroundOutcome<Idle> {
///     if matches!(stage, AroundStage::Before) && self.quota_exceeded() {
///         return abort_with!(Idle, "provision", TransitionErrorKind::ActionFailed {
///             action: "quota_check",
///         });
///     }
///     AroundOutcome::Proceed
/// }
/// ```
#[macro_export]
macro_rules! abort_with {
    ($from:expr, $event:expr, $kind:expr) => {
        $crate::core::AroundOutcome::Abort($crate::core::TransitionError {
            from: $from,
            event: $event,
            kind: $kind,
        })
    };
}
