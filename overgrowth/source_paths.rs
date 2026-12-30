// SPDX-License-Identifier: Apache-2.0
//! Common to Cargo, the optional GPU SDK setup and local packaging.

/// Emitted only in the build configuration that omits the private DLSS SDK.
pub fn package_tag(relocatable: Option<&str>) -> Option<&'static str> {
    (relocatable == Some("1")).then_some("Lichenthrope relocatable v1 (DLSS SDK excluded)")
}
