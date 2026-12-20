"""Retain vector construction, backing allocations and overflow diagnostics."""
from hashlib import sha256

SOURCE = "Source/Memory/block_allocator.cpp"


def patch(source):
    if sha256(source.encode()).hexdigest() != "2baf1641545f33fb23e1beb3c4e2d8f23bfef8438459fff36a859ef27f334691":
        raise ValueError("Review block allocator against block_pool.rs")
    return source[:source.index("void* BlockAllocator::Alloc")] + r"""
#include <Memory/stack_allocator.h>
static_assert(sizeof(Bitarray)==16 && sizeof(BlockAllocation)==24 && sizeof(StackAllocator)==832);
static_assert(offsetof(BlockAllocation,block_count)==8 && offsetof(BlockAllocation,ptr)==16);
#ifdef DEBUG_DISABLE_STACK_ALLOCATOR
#error "The Rust stack allocator uses the release allocation policy"
#endif
extern "C" bool lich_block_room(const Bitarray*,size_t,size_t);
extern "C" void* lich_block_take(Bitarray*,BlockAllocation*,void*,size_t,size_t);
extern "C" bool lich_block_release(Bitarray*,BlockAllocation*,void*);
bool BlockAllocator::CanAlloc(size_t size){
    return lich_block_room(&allocations_placements,blocksize,size);
}
void* BlockAllocator::Alloc(size_t size){
    if (void* ptr=lich_block_take(&allocations_placements,allocations,base_mem,blocksize,size))
        return ptr;
    if(!no_log) LOGW << "Out of block allocator memory slots, falling back to normal heap." << endl;
    void* ptr=OG_MALLOC(size);
    if(ptr) backup.push_back(ptr);
    else if(!no_log) LOGE << "Unable to allocate with OG_MALLOC()" << endl;
    return ptr;
}
void BlockAllocator::Free(void* ptr){
    if(lich_block_release(&allocations_placements,allocations,ptr))return;
""" + source[source.index("    vector<void*>::iterator backupit;"):]
