// Link the reference game instead of the Rust game crate for this comparison only.
// SPDX-License-Identifier: Apache-2.0
// Storage interfaces for the Linux client. Keep standard library construction,
// destruction and reallocation in the calling C++ library. No STL internals are
// assumed by the Rust code, including short string optimization.
#include <cstdint>
#include <cstddef>
#include <iostream>
#include <new>
#include <utility>
#include <vector>
#include <string>
#include <Internal/path.h>
#include <Internal/spawneritem.h>
#include <Internal/stopwatch.h>
#include <Internal/error.h>
#include <Steam/ugc_id.h>
#include <Logging/logdata.h>
#include <Game/EntityDescription.h>

static_assert(sizeof(std::string) == 32 && alignof(std::string) == 8, "std::string storage");
static_assert(sizeof(SpawnerItem)==128 && offsetof(SpawnerItem,thumbnail_path)==96,"spawner ABI");
static_assert(sizeof(ModID)==4 && sizeof(UGCID)==4 && sizeof(ModValidity)==16,"mod ABI");
static_assert(kPathSize==2048 && sizeof(Path)==4108 && offsetof(Path,resolved)==2052 &&
              offsetof(Path,source)==4100 && offsetof(Path,valid)==4104, "path ABI");
static_assert(sizeof(Stopwatch)==4 && sizeof(PrecisionStopwatch)==8,"timer ABI");
static_assert(sizeof(ItemConnectionData)==48 && offsetof(ItemConnectionData,mirrored)==40 &&
              offsetof(ItemConnectionData,attachment_str)==8 && sizeof(NavMeshConnectionData)==12,
              "editor records");
extern "C" {
void fixture_write(std::ostream* out,const char* p,size_t n){out->write(p,n);}
void fixture_decimal(std::ostream* out,int32_t v){*out << v;}
void fixture_unsigned(std::ostream* out,uint64_t v){*out << v;}
void fixture_endl(std::ostream* out){*out << std::endl;}
void lich_host_timer(uint64_t elapsed,const std::string* label){LOGI<<elapsed<<" "<<*label<<std::endl;}
void lich_host_notice(const char* message){DisplayError("Error",message);}
}
