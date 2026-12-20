"""Keep SDL translation and the publicly accessible keyboard map."""
from hashlib import sha256

SOURCE = "Source/UserInput/keyboard.cpp"


def patch(code):
    if sha256(code.encode()).hexdigest() != "01a5428891d2457985456f4b7a403dba698ca51d8bbc4d9b8665c7f9679f41ba":
        raise ValueError("Review keyboard changes against devices.rs")
    return code[:code.index("void Keyboard::addKeyQueue")] + r"""
static_assert(sizeof(Keyboard::KeyboardPress)==16 && offsetof(Keyboard::KeyboardPress,mod)==12);
static_assert(sizeof(KeyStatus)==3 && Keyboard::keycode_input_buffer_size==16);
static_assert(SDLK_CTRL==1000 && SDLK_SHIFT==1001 && SDLK_GUI==1002 && SDLK_ALT==1003);
static_assert(SDL_SCANCODE_KP_0==98 && SDL_SCANCODE_KP_EQUALS==103 && SDL_SCANCODE_LCTRL==224);
extern "C" {
void lich_key_record(Keyboard::KeyboardPress*,size_t*,uint16_t*,uint32_t,uint32_t,uint16_t);
void lich_key_event(KeyStatus*,bool,bool,float*);
void lich_key_text(char*,int*,int,unsigned char,bool);
uint32_t lich_key_repeat(bool,float*,float);
bool lich_key_query(const void*,const KeyStatus*(*)(const void*,int),int(*)(int),uint32_t,uint32_t,int,int,bool,bool);
}
static const KeyStatus* status_lookup(const void* data,int sc){
    auto& keys=static_cast<const Keyboard*>(data)->keys;
    auto it=keys.find(SDL_Scancode(sc));
    return it==keys.end()?nullptr:&it->second;
}
static int key_scan(int code) {return SDL_GetScancodeFromKey(code);}
void Keyboard::addKeyQueue(SDL_Keysym key) {
    if (key_queue_length>=250) return;
    const char* name=SDL_GetKeyName(key.sym);
    unsigned char c=name && name[0] && !name[1]?name[0]:0;
    bool shift=c && (keys[SDL_SCANCODE_LSHIFT].down || keys[SDL_SCANCODE_RSHIFT].down);
    lich_key_text(key_queue,&key_queue_length,key.sym,c,shift);
}
void Keyboard::addKeyCodeBufferItem(SDL_Keysym key){
    lich_key_record(keycode_input_buffer,&keycode_input_buffer_count,
        &keycode_input_buffer_sequence_counter,key.sym,key.scancode,key.mod);
}
void Keyboard::handleKeyDown(SDL_Keysym key,bool menu){
    lich_key_event(&keys[key.scancode],true,menu,&last_key_delay);
    last_key=key;
    addKeyQueue(key);
}
void Keyboard::handleKeyDownFirst(SDL_Keysym key){addKeyCodeBufferItem(key);}
void Keyboard::Update(float dt){
    auto count=lich_key_repeat(keys[last_key.scancode].down,&last_key_delay,dt);
    for(unsigned i=0;i<count && key_queue_length<250;++i)addKeyQueue(last_key);
}
void Keyboard::handleKeyUp(SDL_Keysym key){
    lich_key_event(&keys[key.scancode],false,false,&last_key_delay);
}
""" + "".join(query(*params) for params in [
        ("isKeycodeDown",False,False,False),
        ("isScancodeDown",True,False,False),
        ("isKeycodeCombinationDown",False,True,False),
        ("wasKeycodeCombinationPressed",False,True,True),
        ("isScancodeCombinationDown",True,True,False),
        ("wasKeycodePressed",False,False,True),
        ("wasScancodePressed",True,False,True)
    ]) + code[code.index("void Keyboard::clearKeyPresses"):]


def query(name, raw, combination, edge):
    param = "int combo," if combination else ""
    code = "SDL_Scancode" if raw else "SDL_Keycode"
    value = "combo" if combination else "0"
    return f"""
bool Keyboard::{name}({param}{code} key,uint32_t mask) const {{
    return lich_key_query(this,status_lookup,key_scan,input_mode,mask,key,{value},{int(raw)},{int(edge)});
}}
"""
