//! The trait lives in a normal crate. The derive macro lives in `describe_derive`.
//! Re-exporting the macro under the same name is the usual pattern (serde does it too).

/// Types that can produce a human-readable one-line description.
pub trait Describe {
    fn describe(&self) -> String;
}

// Trait (type namespace) and derive macro (macro namespace) can share a name.
pub use describe_derive::Describe;
