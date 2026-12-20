// Link the reference game instead of the Rust game crate for this comparison only.
// SPDX-License-Identifier: Apache-2.0
// Bridge STL containers. Byte counts are checked by the Rust decoder.
#include <Main/engine.h>
#include <Online/online.h>
#include <Objects/movementobject.h>
#include <new>
using Bytes=std::vector<char>;
using Words=std::vector<uint32_t>;
using Hits=std::vector<int>;
static_assert(sizeof(Bytes)==24 && sizeof(Hits)==24 && sizeof(Words)==24 && sizeof(int)==4,
              "vector ABI");
extern "C" {
void lich_data_queue(OnlineSession* session,uint32_t state,const Bytes* data,bool persistent){
    auto& queue=persistent ? session->peer_queued_sync_updates : session->peer_queued_level_updates;
    queue.push(AngelScriptUpdate{state,*data});
}
void lich_actor_data(MovementObject* actor,uint32_t state,const Words* data) {
    actor->addAngelScriptUpdate(state,*data);
}
void lich_cut_queue(MovementObject* actor,const OnlineMessageRef* ref) {
    actor->incoming_cut_lines.push_back(*ref);
}
}
