// SPDX-License-Identifier: Apache-2.0
#include <zstd.h>
unsigned sdk_zstd_version(void) {
    return ZSTD_versionNumber() == ZSTD_VERSION_NUMBER;
}
