//! Remaining translated scene inputs. GPU-owned records live with their
//! typed implementations in vk_draw, vk_gl, and vk_rt.
// SPDX-License-Identifier: Apache-2.0
use crate::view::element::Ops;
pub(crate) const SHADOW_MEMBERS: Ops = Ops::plain(24);
