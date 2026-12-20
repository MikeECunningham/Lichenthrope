// SPDX-License-Identifier: Apache-2.0
// The game owns ItemObject pointers, rig attachment lists and asset references.
static_assert(_at_grip == 0 && _at_sheathe == 1, "attachment type values changed");
extern "C" {
static int ItemSlotCost(const ItemObject *item) {
    return item->item_ref()->GetNumHands();
}
static int RequestedSlotCost(const ItemRef *ref) {
    return (*ref)->GetNumHands();
}
int lich_inventory_socket(int, bool);
int lich_inventory_mirrored(int);
void lich_inventory_record(ItemObject **, ItemObject *, int, int, bool);
int lich_inventory_free(ItemObject *const *, decltype(&ItemSlotCost));
int lich_inventory_support(ItemObject *const *, int, decltype(&ItemSlotCost));
int lich_inventory_can_place(ItemObject *const *, int, const ItemRef *, decltype(&RequestedSlotCost), decltype(&ItemSlotCost));
int lich_inventory_choose(ItemObject *const *, unsigned, bool, int, decltype(&ItemSlotCost));
int lich_inventory_pending(int, int, const int *);
int lich_inventory_reuse(unsigned, unsigned);
int lich_inventory_transform(const double *, bool);
}

WeaponInventory::WeaponInventory(SceneGraph* scene, MovementObject* actor) {
    if (!scene || !actor) return;
    auto owned = [&](ItemObject *item) {
        return item && item->enabled_ && item->item_ref().valid() && item->HeldByWhom() == actor->GetID();
    };
    if (actor->as_context && actor->ASHasVar("weapon_slots")) {
        for (int i = 0; i < 4; ++i) {
            int id = actor->ASGetArrayIntVar("weapon_slots", i);
            if (id < 0 || !scene->DoesObjectWithIdExist(id)) continue;
            Object *object = scene->GetObjectFromID(id);
            if (!object || object->GetType() != _item_object) continue;
            auto *item = static_cast<ItemObject *>(object);
            if (owned(item)) lich_inventory_record(slots.data(), item, i, 0, false);
        }
    }
    if (!actor->rigged_object()) return;
    for (const auto& attached : actor->rigged_object()->attached_items.items) {
        const auto& reader = attached.item;
        auto *item = reader.GetAttached();
        if (owned(item))
            lich_inventory_record(slots.data(), item, -1, reader.attachment_type, reader.attachment_mirror);
    }
}

int WeaponInventory::FreeHands() const {
    return lich_inventory_free(slots.data(), ItemSlotCost);
}

ItemObject* WeaponInventory::SupportingGrip(int slot) const {
    const int other = lich_inventory_support(slots.data(), slot, ItemSlotCost);
    return other < 0 ? nullptr : slots[other];
}

bool WeaponInventory::CanPlace(int index, const ItemRef& item) const {
    return lich_inventory_can_place(slots.data(), index, &item, RequestedSlotCost, ItemSlotCost);
}

bool WeaponInventory::SocketFor(MovementObject& actor, const ItemRef& item, int index, AttachmentSlot& result) {
    AttachmentSlotList available;
    actor.rigged_object()->AvailableItemSlots(item, &available);
    for (const auto& slot : available) {
        if (index >= 0 && lich_inventory_socket(slot.type, slot.mirrored) == index) {
            result = slot;
            return true;
        }
    }
    return false;
}

bool WeaponInventory::FindSlot(MovementObject& actor, const ItemRef& item, bool prefer_mirrored, AttachmentSlot& result) const {
    AttachmentSlotList available;
    actor.rigged_object()->AvailableItemSlots(item, &available);
    const AttachmentSlot *choices[4] = {};
    unsigned mask = 0;
    for (const auto& slot : available) {
        const int index = lich_inventory_socket(slot.type, slot.mirrored);
        if (index >= 0 && !choices[index]) {
            choices[index] = &slot;
            mask |= 1u << index;
        }
    }
    const int selected = lich_inventory_choose(slots.data(), mask, prefer_mirrored, item->GetNumHands(), ItemSlotCost);
    if (selected < 0) return false;
    result = *choices[selected];
    return true;
}
