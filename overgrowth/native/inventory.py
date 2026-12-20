"""Keep session JSON, game assets and rig objects in the native inventory adapter."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/weapon_inventory.cpp"
_EXPECTED = "d7f7503c7ca6bef3ac67a90973556be06e2fefb8d7dde427ca7cdd674ca592f0"

_PENDING = """\
            int categories[4] = {};
            for (int slot = 0; slot < 4; ++slot) {
                const auto* category = WeaponCategories::Find(build.weapons[slot].category);
                if (category) categories[slot] = category->offhand ? 2 : 1;
            }
            pending = lich_inventory_pending(pending, legacy, categories);
"""

_REUSE = """\
                unsigned eligible = 0;
                for (unsigned i = 0; i < 4; ++i) {
                    auto* candidate = initial.slots[i];
                    if (candidate && candidate->obj_file == path && !used.count(candidate->GetID()) &&
                        !reserved.count(online->GetOriginalID(candidate->GetID()))) eligible |= 1u << i;
                }
                const int selected = lich_inventory_reuse(slot, eligible);
                if (selected >= 0) item = initial.slots[selected];
"""

_RESTORE = """\
            AttachmentSlot socket;
            if (!WeaponInventory::SocketFor(actor, item->item_ref(), slot, socket) &&
                !WeaponInventory(&scene, &actor).FindSlot(
                    actor, item->item_ref(), lich_inventory_mirrored(slot), socket)) continue;
            const auto type = socket.type;
            const bool mirror = socket.mirrored;
"""

_TRANSFORM = """\
            double values[4] = {};
            int index = 0;
            for (const auto& v : vector) {
                if (!v.isNumeric()) return false;
                values[index++] = v.asDouble();
            }
            if (!lich_inventory_transform(values, rotation)) return false;
"""


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _EXPECTED:
        raise RuntimeError(f"{SOURCE} has changed. Check the Rust inventory port before updating its digest.")

    def span(begin, end, replacement):
        nonlocal source
        left = source.index(begin)
        right = source.index(end, left)
        source = source[:left] + replacement + source[right:]

    span("int Socket(", "bool AuthoredWeapon(", "")
    span("WeaponInventory::WeaponInventory(", "Json::Value WeaponInventory::Save()",
         Path(__file__).with_suffix(".inc").read_text() + "\n")
    span("            double norm = 0;", "        }\n    }\n    return true;", _TRANSFORM)
    span("            for (int slot = 0; slot < 4; ++slot)", "        }\n        online->RestoredWeaponLoadout", _PENDING)
    span("                for (unsigned i = 0; i < 4; ++i)", "            }\n            if (!item)", _REUSE)
    span("            AttachmentType type = slot", "            item->SetParent(&actor);", _RESTORE)
    return source
