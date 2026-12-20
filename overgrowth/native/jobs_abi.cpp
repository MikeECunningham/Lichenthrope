// The Rust worker can invoke small or heap-owned SDK callbacks.
#include <functional>
using Kernel = std::function<void(int,int)>;
static_assert(sizeof(Kernel)==32 && alignof(Kernel)==8, "libstdc++ callback layout");
