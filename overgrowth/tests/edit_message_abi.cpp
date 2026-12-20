// Link the reference game instead of the Rust game crate for this comparison only.
// SPDX-License-Identifier: Apache-2.0
#include <Online/online.h>
extern "C" EditSync* lich_edit_queue(Online* online) {return &online->edit_sync;}
