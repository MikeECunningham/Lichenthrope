//! Text command interpreter. Subclasses can supply both I/O and controls.
use super::*;

pub(super) unsafe extern "C" fn output(_this: This, msg: Ptr) {
    let _ = std::io::stdout().write_all(unsafe { text::bytes(msg) });
}

pub(super) unsafe extern "C" fn commands(this: This, ctx: Ptr) {
    let mut buf = Vec::new();
    loop {
        unsafe {
            display(this, b"[dbg]> ");
        }
        let _ = std::io::stdout().flush();
        buf.clear();
        match std::io::stdin().lock().read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        if buf.last() == Some(&b'\n') {
            buf.pop();
        }
        if from_bytes(&buf, |line| unsafe {
            call::interpret(this.cast(), line, ctx)
        }) {
            break;
        }
    }
}

#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZN9CDebugger9PrintHelpEv"))]
pub(super) unsafe extern "C" fn help(this: This) {
    unsafe {
        display(this,b"c - Continue\ns - Step into\nn - Next step\no - Step out\nb - Set break point\nl - List various things\nr - Remove break point\np - Print value\nw - Where am I?\na - Abort execution\nh - Print this help text\n");
    }
}

fn argument(s: &[u8]) -> &[u8] {
    let rest = &s[1..];
    &rest[rest
        .iter()
        .position(|b| !matches!(b, b' ' | b'\t'))
        .unwrap_or(rest.len())..]
}

fn number(s: &[u8]) -> i32 {
    let s = s.trim_ascii_start();
    let negative = s.first() == Some(&b'-');
    let offset = usize::from(matches!(s.first(), Some(b'-' | b'+')));
    let n = s[offset..]
        .iter()
        .take_while(|x| x.is_ascii_digit())
        .fold(0i32, |n, &b| {
            n.saturating_mul(10).saturating_add((b - b'0') as i32)
        });
    if negative { -n } else { n }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(
        export_name = "_ZN9CDebugger16InterpretCommandERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEP16asIScriptContext"
    )
)]
pub(super) unsafe extern "C" fn interpret(this: This, cmd: Ptr, ctx: Ptr) -> bool {
    unsafe {
        let c = text::bytes(cmd);
        let d = this.cast();
        let Some(&key) = c.first() else {
            return true;
        };
        match key{
            b'c'|b's'=>{(*this).action=u32::from(key==b's');return true;}
            b'n'|b'o'=>{
                if inactive(this,ctx){return false;}
                (*this).action=if key==b'n'{2}else{3};
                (*this).level=context_get_callstack_size(ctx);
                return true;
            }
            b'a'=>{
                if inactive(this,ctx){return false;}
                context_abort(ctx);
                return true;
            }
            b'b'=>match c.iter().position(|&b|b==b':'){
                Some(p) if p>2=>from_bytes(&c[2..p],|file|call::location(d,file,number(&c[p+1..]))),
                None if !argument(c).is_empty()=>from_bytes(argument(c),|name|call::function(d,name)),
                _=>display(this,b"Incorrect format for setting break point, expected one of:\nb <file name>:<line number>\nb <function name>\n")
            },
            b'r'=>match c.get(2..).filter(|b|!b.is_empty()){
                Some(b"all")=>{
                    storage::clear(this);
                    display(this,b"All break points have been removed\n");
                }
                Some(s)=>{
                    let i=number(s) as usize;
                    if i<count(this){storage::erase(this,i);}
                    call::points(d);
                }
                None=>display(this,b"Incorrect format for removing break points, expected:\nr <all|number of break point>\n")
            }
            b'l'=>match argument(c).first(){
                Some(b'b')=>call::points(d),
                Some(b'v')=>call::locals(d,ctx),
                Some(b'g')=>call::globals(d,ctx),
                Some(b'm')=>call::members(d,ctx),
                Some(b's')=>call::stats(d,ctx),
                Some(_)=>display(this,b"Unknown list option, expected one of:\nb - breakpoints\nv - local variables\nm - member properties\ng - global variables\ns - statistics\n"),
                None=>display(this,b"Incorrect format for list, expected:\nl <list option>\n")
            },
            b'h'=>call::help(d),
            b'w'=>call::stack(d,ctx),
            b'p' if !argument(c).is_empty()=>from_bytes(argument(c),|expr| call::print(d,expr,ctx)),
            b'p'=>display(this,b"Incorrect format for print, expected:\np <expression>\n"),
            _=>display(this,b"Unknown command\n"),
        }
        false
    }
}
