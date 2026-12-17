// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! The one set of data types INGODOCR passes between its parts. Types and validation only: no I/O.

mod page;

pub use page::*;

/// Version of the JSON this crate writes; bump on any breaking change.
pub const SCHEMA_VERSION: u32 = 1;
