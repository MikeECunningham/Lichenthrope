namespace Jobs {
using Callback = std::function<void(int,int)>;
namespace {
extern "C" {
int lich_pool_reset(int request, int hardware, int configured);
int lich_pool_count();
int lich_worker_id();
double lich_worker_time();
void lich_parallel_for(int n, int grain, bool nested, const void*, void(*)(const void*,int,int));
void lich_run_job(const void* context, int first, int last) {
    const bool outer = detail::in_job;
    detail::in_job = true;
    (*static_cast<const Callback*>(context))(first,last);
    detail::in_job = outer;
}
}
std::atomic<int> violations{0};
std::mutex violation_mutex;
std::set<std::string> violation_sites;
}

void Init(int count) {
    int hardware = int(std::thread::hardware_concurrency());
    int configured = count < 0 && config.HasKey("jobs") ? config["jobs"].toNumber<int>() : hardware-1;
    int workers = lich_pool_reset(count, hardware, configured);
    LOGI << "Jobs: " << workers << " Bevy worker threads" << std::endl;
}
void Shutdown() { lich_pool_reset(0,0,0); }
int WorkerCount() { return lich_pool_count(); }
void ParallelFor(int n, int grain, const Callback& fn) {
    lich_parallel_for(n,grain,detail::in_job,&fn,lich_run_job);
}
int ThreadIndex() { return lich_worker_id(); }
double TakeWorkerBusyMs() { return lich_worker_time(); }
