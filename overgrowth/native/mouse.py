"""Keep SDL window access, capture and clock sampling in the platform layer."""
from hashlib import sha256

SOURCE = "Source/UserInput/mouse.cpp"


def patch(code):
    if sha256(code.encode()).hexdigest() != "b02769191f4aebcca8e3de542213e09ca420ab106468d40c6c021563b04d3f95":
        raise ValueError("Review mouse changes against devices.rs")
    return (code[:code.index("bool WindowPointer::MenuPosition")] + r"""
static_assert(sizeof(Mouse::MousePress)==8 && Mouse::button_input_buffer_size==16 && Mouse::NUM_BUTTONS==11);
extern "C" void lich_mouse_record(Mouse::MousePress*,size_t*,uint16_t*,int);
extern "C" void lich_mouse_change(bool,uint32_t,bool*,int*,int*,int*);
extern "C" void lich_mouse_frame(bool*,int*,int*,int*,int*);
extern "C" bool lich_pointer_position(int,int,int,int,float,float,float*);
bool WindowPointer::MenuPosition(vec2& position) const {
    if(!available)return false;
    Graphics* g=Graphics::Instance();
    int w=0,h=0;
    SDL_GetWindowSize(g->sdl_window_,&w,&h);
    float p[2]={};
    if(!lich_pointer_position(x,y,w,h,g->window_dims[0],g->window_dims[1],p))return false;
    position=vec2(p[0],p[1]);
    return true;
}
""" + code[code.index("Mouse::Mouse()"):code.index("void Mouse::Update()")] + r"""
void Mouse::Update(){
    lich_mouse_frame(mouse_double_click_,mouse_down_,delta_,&wheel_delta_x_,&wheel_delta_y_);
}
void Mouse::MouseWheelEvent(int x,int y){
    wheel_delta_x_+=x;
    wheel_delta_y_+=y;
}
void Mouse::MouseDownEvent(int button){
    if (button<=0 || button>NUM_BUTTONS)return;
    AddKeyCodeBufferItem(button);
    int i=button-1;
    lich_mouse_change(true,SDL_TS_GetTicks(),&mouse_double_click_[i],&mouse_down_[i],
                      &double_click_timer_[i],&mouse_click_count_[i]);
}
void Mouse::MouseUpEvent(int button){
    if (button<=0 || button>NUM_BUTTONS)return;
    int i=button-1;
    lich_mouse_change(false,0,&mouse_double_click_[i],&mouse_down_[i],
                      &double_click_timer_[i],&mouse_click_count_[i]);
}
void Mouse::AddKeyCodeBufferItem(int button){
    lich_mouse_record(button_input_buffer,&button_input_buffer_count,&button_input_buffer_sequence_counter,button);
}
""" + code[code.index("std::vector<Mouse::MousePress> Mouse::GetMouseInputs"):])
