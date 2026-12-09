//! Code generation for the state machine macro.
//!
//! Supports both typestate pattern (compile-time safety) and dynamic dispatch
//! (runtime flexibility). Dynamic mode is opt-in, with `dynamic: true` or the
//! `dynamic` feature of the `state-machines` the caller links.

pub mod automatic;
pub mod branching;
pub mod dynamic;
pub mod finality;
pub mod history;
pub mod inspect;
pub mod runtime;
pub mod scopes;
pub mod snapshot;
pub mod typestate;
pub mod utils;

use crate::types::StateMachine;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::Result;

impl StateMachine {
    /// Generate the complete state machine code.
    ///
    /// Generates typestate pattern for compile-time type safety, and the
    /// dynamic dispatch wrapper behind `::state_machines::__sm_dynamic!`:
    /// kept when the machine says `dynamic: true`, or when the
    /// `state-machines` the caller links has its `dynamic` feature. The macro
    /// cannot decide that itself: it is built once for the host, with its
    /// features unified across every crate of the build.
    pub fn expand(&self) -> Result<TokenStream2> {
        self.validate()?;

        // Always generate typestate-based machine
        let typestate_code = typestate::generate_typestate_machine(self);

        // Generate Inspectable impl (gated on the linked facade's `inspect` feature)
        let inspect_code = inspect::generate_inspectable_impl(self);

        let dynamic_code = dynamic::generate_dynamic_wrapper(self);
        let snapshot_code = snapshot::generate(self);
        let mode = if self.dynamic_mode {
            quote! { declared }
        } else {
            quote! { implied }
        };
        let requirements = self.dynamic_requirements();

        Ok(quote! {
            #typestate_code
            #inspect_code
            #(::state_machines::__sm_require_dynamic!(#requirements);)*
            ::state_machines::__sm_dynamic! { #mode { #dynamic_code #snapshot_code } }
        })
    }

    /// What this machine declares that only dynamic mode serves, when it
    /// does not say `dynamic: true`: the linked facade's `dynamic` feature
    /// must then be on.
    fn dynamic_requirements(&self) -> Vec<&'static str> {
        if self.dynamic_mode {
            return Vec::new();
        }
        let mut requirements = Vec::new();
        if !self.runtime_lifecycle.is_empty() {
            requirements.push("runtime lifecycle declarations require dynamic mode");
        }
        if self.snapshot {
            requirements.push("`snapshot: true` requires dynamic mode");
        }
        requirements
    }
}
