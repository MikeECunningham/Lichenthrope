// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Keep pose sampling, clip decoding and retargeting independent of the
//! SDK containers that own the destination poses in a running game.
pub(crate) mod channels;
pub(crate) mod output;
mod sampling;
pub(crate) mod settings;
pub use sampling::*;
