"""The multimap binding order and strings belong to the caller."""
from hashlib import sha256

SOURCE = "Source/UserInput/joystick.cpp"


def patch(code):
    if sha256(code.encode()).hexdigest() != "06ebf9d072b09393ba987753f40b7cb23383a7d7eb518e9c87e356ef04c132ef":
        raise ValueError("Review joystick changes against devices.rs")
    return (code[:code.index("bool Joystick::HandleInputChange")] + r"""
static_assert(sizeof(Joystick::JoystickPress)==12 && Joystick::button_input_buffer_size==16);
static_assert(ControllerInput::L_TRIGGER==19 && ControllerInput::R_TRIGGER==20);
static_assert(ControllerInput::L_STICK_XN==22 && ControllerInput::R_STICK_YP==29);
extern "C" void lich_pad_record(Joystick::JoystickPress*,size_t*,uint32_t,int,float);
extern "C" float lich_pad_depth(float,float);
extern "C" bool lich_pad_change(int,float,float,bool*,uint64_t*,uint64_t*,float*);
bool Joystick::HandleInputChange(ControllerInput::Input input,float value,uint32_t sequence_id,uint64_t& menu_sequence){
    if (unsigned(input)>=menu_pressed_.size())return false;
    float depth=0;
    bool pressed=lich_pad_change(input,value,deadzone,&menu_pressed_[input],&menu_sequence,&last_menu_press_,&depth);
    if(depth>0) AddInputBufferItem(input,depth,sequence_id);
    auto range=binding_.equal_range(input);
    for(auto it=range.first;it!=range.second;++it){
        SetButtonDown(it->second,depth);
        if(pressed && it->second.compare(0,5,"menu_")==0) menu_binding_presses_[it->second]=last_menu_press_;
    }
    return depth>0;
}
""" + code[code.index("bool Joystick::MenuBindingPredates"):code.index("void Joystick::AddInputBufferItem")] + r"""
void Joystick::AddInputBufferItem(ControllerInput::Input input,float depth,uint32_t serial){
    lich_pad_record(button_input_buffer,&button_input_buffer_count,serial,input,depth);
}
float Joystick::NormalizeJoystick(float value){return lich_pad_depth(value,deadzone);}
""" + code[code.index("std::vector<Joystick::JoystickPress> Joystick::GetJoystickInputs"):code.index("float Joystick::NormalizeJoystick")] +
            code[code.index("const float KeyState::kDepthThreshold"):])
