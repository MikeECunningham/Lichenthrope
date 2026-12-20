// Borrow native Path resolution, the engine cache and storage. All file reads,
// text substitution, source maps and content hashes live in scripts.rs.
namespace {
struct LichText {
    const char* data;
    size_t size;
    std::string str() const {return std::string(data,size);}
};
LichText ViewScript(const std::string& v){return {v.data(),v.size()};}
struct LichSource {unsigned index; LichText body;};
struct LichRange {unsigned start,length,offset,file;};
using ScriptSend=void(*)(void*,LichText);
using ResolveScript=LichSource(*)(void*,LichText);
using FinishScript=void(*)(void*,LichText,const LichRange*,size_t,uint64_t);
extern "C" {
bool lich_script_read(const char*,bool,void*,ScriptSend,ScriptSend);
void lich_script_expand(void*,LichText,LichText,bool,ResolveScript,FinishScript);
void lich_script_paths(void*,LichText,ScriptSend);
}
static_assert(sizeof(LichText)==16 && sizeof(LichSource)==24 && sizeof(LichRange)==16);

const ScriptFile* CachedScript(const ScriptFile* parent,const Path& path){
    auto& cache=ScriptFileCache::Instance()->files;
    const auto name=path.GetFullPathStr();
    auto existing=cache.find(name);
    if(existing!=cache.end() && !ScriptFileUtil::DetectScriptFileChanged(path)) return &existing->second;
    std::string code;
    const bool read=lich_script_read(path.GetFullPath(),path.GetModsource()==CoreGameModID,&code,
        [](void* dest,LichText s){static_cast<std::string*>(dest)->assign(s.data,s.size);},
        [](void*,LichText msg){LOGI << msg.str() << std::endl;});
    if(!read){
        FatalError("Error","Failed to load script file: %s\n%s",path.GetFullPath(),code.c_str());
        return nullptr;
    }
    auto& file=cache[name];
    file.parent=parent;
    file.unexpanded_contents=std::move(code);
    file.file_path=path;
    file.dependencies.clear();
    file.dependencies.push_back({path,GetDateModifiedInt64(path)});
    file.latest_modification=file.dependencies.front().modified;
    file.ExpandIncludePaths();
    file.parent=nullptr;
    return &file;
}

LichSource ResolveInclude(void* ctx,LichText name){
    auto& file=*static_cast<ScriptFile*>(ctx);
    const Path path=FindFilePath(name.str(),kDataPaths|kModPaths);
    if(!path.isValid()){
        LOGE << "Could not resolve script include: " << name.str() << std::endl;
        return {};
    }
    // The cache is keyed by the resolved path, including for aliases.
    const auto full=path.GetFullPathStr();
    for(const ScriptFile* p=&file;p;p=p->parent) if(full==p->file_path.GetFullPathStr()) return {};
    for(const auto& dep:file.dependencies) if(full==dep.path.GetFullPathStr()) return {};
    auto modified=GetDateModifiedInt64(path.GetFullPath());
    auto index=static_cast<unsigned>(file.dependencies.size());
    file.dependencies.push_back({path,modified});
    file.latest_modification=max(file.latest_modification,modified);
    const auto* dep=CachedScript(&file,path);
    if(!dep) return {};
    return {index,ViewScript(dep->unexpanded_contents)};
}

void FinishInclude(void* ctx,LichText text,const LichRange* ranges,size_t count,uint64_t hash){
    auto& file=*static_cast<ScriptFile*>(ctx);
    file.contents.assign(text.data,text.size);
    file.hash=hash;
    file.file_range.clear();
    for(size_t i=0;i<count;++i){
        const auto& r=ranges[i];
        file.file_range.emplace_back(r.start,r.length,r.offset,file.dependencies[r.file].path);
    }
}
}

void ScriptFile::ExpandIncludePaths(){
    lich_script_expand(this,ViewScript(unexpanded_contents),ViewScript(script_dir_path),
                       config["dump_include_scripts"].toBool(),ResolveInclude,FinishInclude);
}

LineFile ScriptFile::GetCorrectedLine(unsigned line) const {
    for(auto it=file_range.rbegin();it!=file_range.rend();++it)
        if(line>=it->start) return LineFile(line-it->offset,it->file_path);
    return LineFile(line,file_path);
}

bool ScriptFileUtil::DetectScriptFileChanged(const Path& path){
    const auto& cache=ScriptFileCache::Instance()->files;
    auto it=cache.find(path.GetFullPathStr());
    return it==cache.end() || GetLatestModification(path)>it->second.latest_modification;
}

int64_t ScriptFileUtil::GetLatestModification(const Path& path){
    const auto& cache=ScriptFileCache::Instance()->files;
    auto it=cache.find(path.GetFullPathStr());
    if(it==cache.end()){
        DisplayError("Error","Getting latest modification of unloaded script");
        return 0;
    }
    int64_t current=0;
    for(const auto& dep:it->second.dependencies) current=max(current,GetDateModifiedInt64(dep.path));
    return current;
}

const ScriptFile* ScriptFileUtil::GetScriptFile(const Path& path){return CachedScript(nullptr,path);}
void ScriptFileUtil::ReturnPaths(const Path& path,PathSet& paths){
    paths.insert("script "+path.GetOriginalPathStr());
    auto* script=GetScriptFile(path);
    if(script) lich_script_paths(&paths,ViewScript(script->contents),[](void* dest,LichText text){
        ReturnPathUtil::ReturnPathsFromPath(text.str(),*static_cast<PathSet*>(dest));
    });
}
void ScriptFileCache::Dispose(){files.clear();}
