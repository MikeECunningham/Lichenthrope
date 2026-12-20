"""Check allocation decisions using native C++ callers, without opening the game."""
from pathlib import Path
import os
import shlex
import subprocess
import block_pool

HERE = Path(__file__).resolve().parents[1]
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[1] / "overgrowth-online")).resolve()
OUT = HERE.parent/"target/memory-check"
OUT.mkdir(parents=True, exist_ok=True)
cpp = shlex.split(os.environ.get("CXX", "c++"))
subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                HERE/"src/arena_memory.rs", "-o", OUT/"arena.a"], check=True)
pre = r"""
#include <Memory/bitarray.h>
#include <Memory/block_allocator.h>
#include <Memory/stack_allocator.h>
#include <iostream>
#include <random>
#include <cstdlib>
#include <cstdio>
#define LOGW std::cerr
#define LOGE std::cerr
#define LOGF std::cerr
#define LOG_ASSERT(test) do{if(!(test))abort();}while(0)
#define OG_MALLOC(n) og_malloc(n,0)
#define OG_FREE(p) og_free(p)
using namespace std;
void* og_malloc(size_t n,uint8_t){return malloc(n);}
void og_free(void* p){free(p);}
[[noreturn]] void FatalError(const char*,const char*,...){abort();}
const char* GenerateStacktrace(){return "";}
static void emit(uint32_t x){fwrite(&x,4,1,stdout);}
"""
post = r"""
int main(){
    mt19937 r(138);
    Bitarray bits(0);
    for(unsigned n:{1,31,63,64,65,129,1021}){
        bits.ResizeAndReset(n);
        for(int i=0;i<4096;++i){
            auto index=r()%n, length=r()%(n-index+1);
            switch(r()%4){
                case 0:bits.SetBit(index);break;
                case 1:bits.FreeBit(index);break;
                case 2:bits.SetBits(index,length);break;
                case 3:bits.FreeBits(index,length);break;
            }
            emit(bits.GetBit(index));
            emit(bits.GetFirstFreeSlot(r()%(n+2)));
        }
    }
    unsigned char data[65536]={};
    StackAllocator s{};
    s.Init(data,sizeof(data));
    vector<void*> live;
    for(int i=0;i<40000;++i){
        if(live.empty() || (live.size()<98 && r()%2)){
            auto p=s.Alloc(r()%513);
            live.push_back(p);
            emit((unsigned char*)p-data);
        }else{s.Free(live.back());live.pop_back();}
        emit(s.GetCurrentAllocations());
        emit(s.AllocatedAmountMemory());
        emit(s.TopBlockSize());
        if(i%51==0)emit(s.GetAndResetAllocationCount());
    }
    while(!live.empty()){s.Free(live.back()); live.pop_back();}
    s.Dispose();
    BlockAllocator a;
    a.Init(data,257,64);
    a.no_log=true;
    for(int i=0;i<40000;++i){
        if(live.empty() || (live.size()<60 && r()%2)){
            unsigned size=1+r()%1024;
            emit(a.CanAlloc(size));
            auto p=a.Alloc(size);
            uintptr_t offset=uintptr_t(p)-uintptr_t(data);
            emit(offset<257*64?offset:0xffffffff);
            live.push_back(p);
        }else{
            auto slot=r()%live.size();
            a.Free(live[slot]);live.erase(live.begin()+slot);
        }
    }
    for(auto p:live)a.Free(p);
    emit(a.CanAlloc(257*64));
}
"""


def run(port):
    exe=OUT/("port" if port else "native")
    unit=exe.with_suffix(".cpp")
    code=pre
    if not port:
        for name,start in [("bitarray","Bitarray::Bitarray"), ("blockallocation","BlockAllocation::BlockAllocation"),
                           ("stack_allocator","void* StackAllocator::Alloc")]:
            src=(ROOT/f"Source/Memory/{name}.cpp").read_text()
            code+=src[src.index(start):]+"\n"
    pool=(ROOT/block_pool.SOURCE).read_text()
    if port:
        pool=block_pool.patch(pool)
    unit.write_text(code+pool[pool.index("BlockAllocator::BlockAllocator"):]+post)
    subprocess.run([*cpp,"-O3","-std=c++17","-I",ROOT/"Source",unit,"-o",exe,
                    *([OUT/"arena.a"] if port else [])],check=True)
    return subprocess.check_output([exe])


original, translated = run(False), run(True)
if not original or original != translated:
    offset = next((i for i,(a,b) in enumerate(zip(original,translated)) if a!=b),min(len(original),len(translated)))
    raise SystemExit(f"Mismatch at byte {offset}")
print(f"28,672 bit ranges, 40,000 stack and 40,000 pool operations match, {len(original)} bytes")
