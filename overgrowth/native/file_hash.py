"""Keep the native string ABI, directory resolution, profiler and error dialog."""
from hashlib import sha256

SOURCES = {
    "cache_choice": "Internal/cachefile",
    "asset_sum": "Internal/checksum",
    "asset_hash": "Utility/hash",
    "name_hash": "Internal/common",
}

DIGESTS = {
    "cache_choice": "58d493f56b06906b1444d4ee44264ff5316fc142635278081153da7eee18c730",
    "asset_sum": "e844f585b1c3d810c3821ea2a8dc03c8f5415facf68df7edd670c2ea00f53ec5",
    "asset_hash": "02798a45db67f18f5575fcd41f3cdfc0774287a120d5579a4699a207ab35bab7",
    "name_hash": "a19ac674b3540858151c9120910a523e4ca803334d80b7d92dc636ba619d694f",
}


class Adapter:
    def __init__(self, name):
        self.name = name
        self.SOURCE = "Source/" + SOURCES[name] + ".cpp"

    def patch(self, source):
        if sha256(source.encode()).hexdigest() != DIGESTS[self.name]:
            raise ValueError(f"Review {self.SOURCE} against file_hash.rs")
        return globals()[self.name](source)


def name_hash(source):
    return source[:source.index("// From http")] + """
#include <cstring>
extern "C" int lich_buffer_hash(const unsigned char*,size_t);
extern "C" float lich_move_towards(float,float,float);
int djb2_hash(unsigned char* str) {return lich_buffer_hash(str,strlen(reinterpret_cast<const char*>(str)));}
int djb2_hash_len(unsigned char* str,int len) {return lich_buffer_hash(str,len>0?size_t(len):0);}
float MoveTowards(float value,float target,float amount){return lich_move_towards(value,target,amount);}
"""


def cache_choice(source):
    return (source[:source.index("bool CacheFile::")] +
            'extern "C" int lich_latest_cache(const int64_t*,int);\n' +
            source[source.index("bool CacheFile::"):source.index("    char *cache_path")] + """
    auto latest=[](char* paths,int count) {
        int64_t dates[kMaxPaths];
        for (int i=0;i<count;++i) dates[i]=GetDateModifiedInt64(paths+kPathSize*i);
        return lich_latest_cache(dates,count);
    };
    int cache=latest(abs_cache_paths,num_cache_paths_found);
    int base=latest(abs_base_paths,num_base_paths_found);
    *checksum=base<0?0:Checksum(abs_base_paths+kPathSize*base);
    if (cache<0) return false;
    *load_path=abs_cache_paths+kPathSize*cache;
    *load_modsource=cache_modsources[cache];
    return true;
}
""")


def asset_hash(source):
    return source[:source.index("#include <Internal/filesystem.h>")] + """
extern "C" void lich_file_hash(const char*,uint64_t*);
extern "C" size_t lich_hash_text(const uint64_t*,char*);
MurmurHash GetFileHash(const char* path) {
    MurmurHash result{};
    lich_file_hash(path,result.hash);
    return result;
}
std::string MurmurHash::ToString() {
    char text[32]={};
    auto n=lich_hash_text(hash,text);
    return std::string(text,n);
}
"""


def asset_sum(source):
    return source[:source.index("// TODO")] + """
extern "C" int lich_file_sum(const char*,unsigned short*);
extern "C" unsigned long lich_name_hash(const char*);
unsigned long djb2_string_hash(const char* name) {return lich_name_hash(name);}
unsigned short Checksum(const string& abs_path){
    PROFILER_ZONE(g_profiler_ctx, "Checksum");
    unsigned short sum=0;
    int status=lich_file_sum(abs_path.c_str(),&sum);
#ifndef NO_ERR
    char msg[512];
    while (status==1) {
        FormatString(msg,sizeof(msg),"Could not open file: %s. Retry?",abs_path.c_str());
        DisplayError("Error",msg,_ok_cancel);
        status=lich_file_sum(abs_path.c_str(),&sum);
    }
    if (status==2) {
        FormatString(msg,sizeof(msg),"Could not read data from file: %s.",abs_path.c_str());
        FatalError("Error",msg);
    }
#else
    if (status) LOGE << "Failed to read file " << abs_path << endl;
#endif
    return sum;
}
"""
