// SPDX-License-Identifier: Apache-2.0
// Layout contract for Rust tween instances in the menu scripts.
#include "im_tween.h"
static_assert(sizeof(IMTween)==16 && alignof(IMTween)==8);
static_assert(linearTween == 0 && outInBounceTween == 32, "review the IMTweenType enum");
