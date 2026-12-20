// Wolfire Games LLC, 2022. Apache-2.0.
struct LichField {
    CharacterField kind;
    const char* key;
    const char* value;
    int index;
    float start[3], end[3];
};
static_assert(sizeof(LichField)==56, "assets.rs character layout");
extern "C" void lich_character(const TiXmlElement*, Character*,
                               void(*)(Character*, const LichField*), float*);
int Character::Load(const string& path, uint32_t load_flags) {
    TiXmlDocument doc;
    if (!LoadXMLRetryable(doc,path,"Character") || !doc.RootElement()) return kLoadErrorMissingFile;
    obj_path.clear();
    skeleton_path.clear();
    anim_paths.clear();
    attack_paths.clear();
    fur_path.clear();
    morph_path.clear();
    morph_info.clear();
    team.clear();
    float scales[3] = {};
    lich_character(doc.RootElement(),this,[](Character* c,const LichField* p) {
        const char* value=p->value;
        switch (p->kind) {
            case CharacterField::Model: c->obj_path=value; break;
            case CharacterField::Skeleton: c->skeleton_path=value; break;
            case CharacterField::Fur: c->fur_path=value; break;
            case CharacterField::Morph: c->morph_path=value; break;
            case CharacterField::Channel: c->channels[p->index]=value; break;
            case CharacterField::Animation: c->anim_paths[p->key]=value; break;
            case CharacterField::Attack: c->attack_paths[p->key]=value; break;
            case CharacterField::Tag: c->tags[p->key]=value; break;
            case CharacterField::Voice: c->voice_path=value; break;
            case CharacterField::Team: c->team.insert(value); break;
            case CharacterField::Clothing: c->clothing_path=value; break;
            case CharacterField::Sound: c->sound_mod=value; break;
            case CharacterField::Shape: c->morph_info.push_back({value,p->index}); break;
            case CharacterField::Anchor:
                c->morph_meta.push_back({value, vec3(p->start[0],p->start[1],p->start[2]),
                                                vec3(p->end[0],p->end[1],p->end[2])});
                break;
            case CharacterField::Viseme: c->vis2morph[p->key]=value; break;
        }
    }, scales);
    model_scale=scales[0];
    default_scale=scales[1];
    voice_pitch=scales[2];
    return kLoadOk;
}
