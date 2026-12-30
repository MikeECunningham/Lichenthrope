"""Compare stream block boundaries, cache sums and exported hash formatting."""
from pathlib import Path
import os
import subprocess
import shlex
import file_hash
from check_crates import workspace_crate

HERE = Path(__file__).resolve().parents[1]
ROOT = Path(os.environ.get("OVERDONE_SOURCE",HERE.parents[1]/"overgrowth-online")).resolve()
OUT = HERE.parent/"target/file-hash"
OUT.mkdir(parents=True,exist_ok=True)
source = '#[path="'+str(HERE/'src/file_hash.rs')+'"] mod file_hash;'
subprocess.run(["rustc","--edition=2024","--crate-type=staticlib","-O","-C","panic=abort",
                *workspace_crate("lichenthrope-storage"), "-", "-o", OUT/"hash.a"],check=True,input=source,text=True)
common=(ROOT/"Source/Internal/common.cpp").read_text()
checksum=(ROOT/"Source/Internal/checksum.cpp").read_text()
reference=common[common.index("int djb2_hash("):]+checksum[checksum.index("unsigned long djb2_string_hash("):]
adapter=file_hash.asset_hash((ROOT/"Source/Utility/hash.cpp").read_text())
code = r"""
#include <iostream>
#include <fstream>
#include <cstring>
#include <cassert>
#include <random>
#include <sstream>
#include <murmurhash3/MurmurHash3.h>
extern "C" unsigned long lich_name_hash(const char*);
extern "C" int lich_buffer_hash(const unsigned char*,size_t);
extern "C" int lich_file_sum(const char*,unsigned short*);
extern "C" float lich_move_towards(float,float,float);
"""
code+=reference+adapter
code+=r"""
int main(){
    std::mt19937 rng(727);
    int count=0;
    const char* path="sample.bin";
    for(int block: {0,16,256,4096,8192,16384,32768,500000}){
        for(int offset=-16;offset<=31;offset++){
            int n=block+offset;
            if(n<0)continue;
            std::vector<unsigned char> input(n+1);
            for(int i=0;i<n;++i)input[i]=static_cast<unsigned char>(rng());
            char* chars=(char*)input.data();
            std::ofstream(path,std::ios::binary).write(chars,n);
            unsigned short sum=0,real=0;
            for(int i=1;i<n;i+=2)sum+=input[i-1]+(input[i]<<8);
            assert(lich_file_sum(path,&real)==0 && real==sum);
            assert(lich_name_hash(chars)==djb2_string_hash(chars));
            assert(lich_buffer_hash(input.data(),n)==djb2_hash_len(input.data(),n));
            assert(lich_buffer_hash(input.data(),strlen(chars))==djb2_hash(input.data()));
            MurmurHash native{};
            if(n)MurmurHash3_x86_128(input.data(),n,1337,native.hash);
            auto rust=GetFileHash(path);
            assert(memcmp(&rust,&native,sizeof(rust))==0);
            std::ostringstream name;
            name<<std::hex<<native.hash[0]<<native.hash[1];
            assert(name.str()==rust.ToString());
            float x=float(rng()%512),y=float(rng()%512),z=float(rng()%1024)/8.f;
            assert(lich_move_towards(x,y,z)==MoveTowards(x,y,z));
            ++count;
        }
    }
    std::cout<<count<<" file hashes, cache sums and command keys match"<<std::endl;
}
"""
cpp=shlex.split(os.environ.get("CXX","c++"))
subprocess.run([*cpp,"-std=c++14","-O2","-I",ROOT/"Libraries","-I",ROOT/"Source",
                "-iquote",ROOT/"Source/Utility","-x","c++","-","-x","none",
                ROOT/"Libraries/murmurhash3/MurmurHash3.cpp",OUT/"hash.a","-ldl","-lpthread",
                "-o",OUT/"check"],input=code,text=True,check=True)
subprocess.run([OUT/"check"],cwd=OUT,timeout=25,check=True)
