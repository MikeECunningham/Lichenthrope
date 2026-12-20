// Each implementation gets its own instance. Compare the callback order,
// copied strings and the caller-visible virtual interface after every step.
#include <Asset/assetbase.h>
#include <Asset/AssetLoader/fallbackassetloader.h>
#include <cassert>
#include <cstring>
#include <memory>
#include <vector>
#include <cstdio>

Asset::Asset(AssetManager* a, uint32_t id) : asset_id(id), owner(a) {}
Asset::~Asset() = default;

struct Probe : Asset {
    std::vector<std::string> calls;
    std::string message;
    uint32_t last = 0;
    Probe() : Asset(nullptr, 42) {}
    AssetLoaderBase* NewLoader() override { return new FallbackAssetLoader<Probe>(); }
    static const char* GetTypeName() { return "Probe"; }
    int Load(const std::string& path, uint32_t flags) {
        assert(path_ == path);
        last = flags;
        calls.emplace_back("load " + path + std::to_string(flags));
        const int error = flags % 3 ? 0 : 8;
        path_.clear();
        return error;
    }
    void Unload() { calls.emplace_back("unload " + path_); }
    void ReportLoad() override { calls.emplace_back("report"); }
    const char* GetLoadErrorString() {
        calls.emplace_back("error");
        message.assign(last % 90, 'x');
        return message.c_str();
    }
    const char* GetLoadErrorStringExtended() {
        calls.emplace_back("detail");
        message.assign(126 - last % 127, 'y');
        return message.c_str();
    }
};
extern "C" {
AssetLoaderBase* test_loader();
int probe_load(Probe* a, std::string* path, uint32_t f) { return a->Load(*path, f); }
void probe_report(Probe* a) { a->ReportLoad(); }
void probe_unload(Probe* a) { a->Unload(); }
const char* probe_error(Probe* a) { return a->GetLoadErrorString(); }
const char* probe_detail(Probe* a) { return a->GetLoadErrorStringExtended(); }
}
int main() {
    for (uint32_t i=0; i<8192; ++i) {
        Probe ref, rust;
        std::unique_ptr<AssetLoaderBase> a(ref.NewLoader()), b(test_loader());
        auto check = [&] {
            assert(ref.path_ == rust.path_ && ref.last == rust.last && ref.calls == rust.calls);
            assert(a->GetAssetLoadStepCount()==b->GetAssetLoadStepCount());
            assert(a->GetAssetUnloadStepCount()==b->GetAssetUnloadStepCount());
            assert(a->GetAssetLoadSteps()[0]==b->GetAssetLoadSteps()[0]);
            assert(a->GetAssetUnloadSteps()[0]==b->GetAssetUnloadSteps()[0]);
            assert(!strcmp(a->GetTypeName(), b->GetTypeName()));
            assert(!strcmp(a->GetLoadErrorString(), b->GetLoadErrorString()));
            assert(!strcmp(a->GetLoadErrorStringExtended(), b->GetLoadErrorStringExtended()));
        };
        check();
        for (uint32_t seq=0; seq<4; ++seq) {
            const uint32_t flags = i*0x013782cb + seq;
            std::string path((flags >> 4) % 211, char(flags & 255));
            a->Initialize(path,flags,&ref);
            b->Initialize(path,flags,&rust);
            path.assign(8192, 'q');
            for (int step : {-1, 1, 0, 0}) {
                assert(a->DoLoadStep(step)==b->DoLoadStep(step));
                check();
            }
            for (int step : {3, 0}) {
                assert(a->DoUnloadStep(step)==b->DoUnloadStep(step));
                check();
            }
        }
    }
    puts("Matched 32768 loader sequences, with failure, retries, reporting and unload.");
}
