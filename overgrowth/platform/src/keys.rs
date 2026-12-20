// SPDX-License-Identifier: Apache-2.0
//! Preserve physical USB usage numbers in input bindings. Text entry is
//! separate and uses the composed characters reported by the window.
#![forbid(unsafe_code)]
use std::ffi::CStr;
use winit::keyboard::KeyCode;

pub const BUTTONS: [&CStr; 21] = [
    c"a",
    c"b",
    c"x",
    c"y",
    c"back",
    c"guide",
    c"start",
    c"leftstick",
    c"rightstick",
    c"leftshoulder",
    c"rightshoulder",
    c"dpup",
    c"dpdown",
    c"dpleft",
    c"dpright",
    c"misc1",
    c"paddle1",
    c"paddle2",
    c"paddle3",
    c"paddle4",
    c"touchpad",
];
pub const AXES: [&CStr; 6] = [
    c"leftx",
    c"lefty",
    c"rightx",
    c"righty",
    c"lefttrigger",
    c"righttrigger",
];

pub fn identify(names: &[&CStr], text: &[u8]) -> i32 {
    names
        .iter()
        .position(|n| n.to_bytes().eq_ignore_ascii_case(text))
        .map_or(-1, |i| i as i32)
}

macro_rules! keys {
    ($($key:ident=$id:literal=>$label:literal),+ $(,)?)=>{
        pub fn scan(key:KeyCode)->u32{
            match key {$(KeyCode::$key=>$id,)+ KeyCode::NumpadStar=>85, _=>0}
        }
        pub const fn name(code:u32)->&'static CStr{
            match code {$($id=>$label,)+ _=>extended_name(code)}
        }
    }
}
keys! {
    KeyA=4=>c"A",KeyB=5=>c"B",KeyC=6=>c"C",KeyD=7=>c"D",KeyE=8=>c"E",KeyF=9=>c"F",
    KeyG=10=>c"G",KeyH=11=>c"H",KeyI=12=>c"I",KeyJ=13=>c"J",KeyK=14=>c"K",KeyL=15=>c"L",
    KeyM=16=>c"M",KeyN=17=>c"N",KeyO=18=>c"O",KeyP=19=>c"P",KeyQ=20=>c"Q",KeyR=21=>c"R",
    KeyS=22=>c"S",KeyT=23=>c"T",KeyU=24=>c"U",KeyV=25=>c"V",KeyW=26=>c"W",KeyX=27=>c"X",KeyY=28=>c"Y",KeyZ=29=>c"Z",
    Digit1=30=>c"1",Digit2=31=>c"2",Digit3=32=>c"3",Digit4=33=>c"4",Digit5=34=>c"5",Digit6=35=>c"6",Digit7=36=>c"7",Digit8=37=>c"8",Digit9=38=>c"9",Digit0=39=>c"0",
    Enter=40=>c"Return",Escape=41=>c"Escape",Backspace=42=>c"Backspace",Tab=43=>c"Tab",Space=44=>c"Space",
    Minus=45=>c"-",Equal=46=>c"=",BracketLeft=47=>c"[",BracketRight=48=>c"]",Backslash=49=>c"\\",
    Semicolon=51=>c";",Quote=52=>c"'",Backquote=53=>c"`",Comma=54=>c",",Period=55=>c".",Slash=56=>c"/",CapsLock=57=>c"CapsLock",
    F1=58=>c"F1",F2=59=>c"F2",F3=60=>c"F3",F4=61=>c"F4",F5=62=>c"F5",F6=63=>c"F6",F7=64=>c"F7",F8=65=>c"F8",F9=66=>c"F9",F10=67=>c"F10",F11=68=>c"F11",F12=69=>c"F12",
    PrintScreen=70=>c"PrintScreen",ScrollLock=71=>c"ScrollLock",Pause=72=>c"Pause",Insert=73=>c"Insert",Home=74=>c"Home",PageUp=75=>c"PageUp",
    Delete=76=>c"Delete",End=77=>c"End",PageDown=78=>c"PageDown",ArrowRight=79=>c"Right",ArrowLeft=80=>c"Left",ArrowDown=81=>c"Down",ArrowUp=82=>c"Up",
    NumLock=83=>c"Numlock",NumpadDivide=84=>c"Keypad /",NumpadMultiply=85=>c"Keypad *",NumpadSubtract=86=>c"Keypad -",NumpadAdd=87=>c"Keypad +",NumpadEnter=88=>c"Keypad Enter",
    Numpad1=89=>c"Keypad 1",Numpad2=90=>c"Keypad 2",Numpad3=91=>c"Keypad 3",Numpad4=92=>c"Keypad 4",Numpad5=93=>c"Keypad 5",Numpad6=94=>c"Keypad 6",Numpad7=95=>c"Keypad 7",Numpad8=96=>c"Keypad 8",Numpad9=97=>c"Keypad 9",Numpad0=98=>c"Keypad 0",
    NumpadDecimal=99=>c"Keypad .",IntlBackslash=100=>c"NonUSBackslash",ContextMenu=101=>c"Application",Power=102=>c"Power",NumpadEqual=103=>c"Keypad =",
    F13=104=>c"F13",F14=105=>c"F14",F15=106=>c"F15",F16=107=>c"F16",F17=108=>c"F17",F18=109=>c"F18",F19=110=>c"F19",F20=111=>c"F20",F21=112=>c"F21",F22=113=>c"F22",F23=114=>c"F23",F24=115=>c"F24",
    Open=116=>c"Execute",Help=117=>c"Help",Select=119=>c"Select",Again=121=>c"Again",Undo=122=>c"Undo",Cut=123=>c"Cut",Copy=124=>c"Copy",Paste=125=>c"Paste",Find=126=>c"Find",
    AudioVolumeMute=127=>c"Mute",AudioVolumeUp=128=>c"VolumeUp",AudioVolumeDown=129=>c"VolumeDown",
    NumpadComma=133=>c"Keypad ,",IntlRo=135=>c"IntlRo",KanaMode=136=>c"Kana",IntlYen=137=>c"Yen",Convert=138=>c"Convert",NonConvert=139=>c"NonConvert",
    Lang1=144=>c"Lang1",Lang2=145=>c"Lang2",Lang3=146=>c"Lang3",Lang4=147=>c"Lang4",Lang5=148=>c"Lang5",
    NumpadParenLeft=182=>c"Keypad (",NumpadParenRight=183=>c"Keypad )",NumpadBackspace=187=>c"Keypad Backspace",NumpadHash=204=>c"Keypad #",NumpadMemoryStore=208=>c"Keypad MemStore",NumpadMemoryRecall=209=>c"Keypad MemRecall",NumpadMemoryClear=210=>c"Keypad MemClear",NumpadMemoryAdd=211=>c"Keypad MemAdd",NumpadMemorySubtract=212=>c"Keypad MemSubtract",NumpadClear=216=>c"Keypad Clear",NumpadClearEntry=217=>c"Keypad ClearEntry",
    ControlLeft=224=>c"Left Ctrl",ShiftLeft=225=>c"Left Shift",AltLeft=226=>c"Left Alt",SuperLeft=227=>c"Left GUI",
    ControlRight=228=>c"Right Ctrl",ShiftRight=229=>c"Right Shift",AltRight=230=>c"Right Alt",SuperRight=231=>c"Right GUI",
    MediaTrackNext=258=>c"AudioNext",MediaTrackPrevious=259=>c"AudioPrev",MediaStop=260=>c"AudioStop",MediaPlayPause=261=>c"AudioPlay",MediaSelect=263=>c"MediaSelect",LaunchMail=265=>c"Mail",BrowserSearch=268=>c"AC Search",BrowserHome=269=>c"AC Home",BrowserBack=270=>c"AC Back",BrowserForward=271=>c"AC Forward",BrowserStop=272=>c"AC Stop",BrowserRefresh=273=>c"AC Refresh",BrowserFavorites=274=>c"AC Bookmarks",Eject=281=>c"Eject",Sleep=282=>c"Sleep",LaunchApp1=283=>c"App1",LaunchApp2=284=>c"App2",
}
// Configs and scripts can reference USB usages even on a platform that
// reports no distinct physical key for them. Keep their labels available
// without mapping an unrelated physical key to a missing usage.
const fn extended_name(code: u32) -> &'static CStr {
    match code {
        50 => c"#",
        118 => c"Menu",
        120 => c"Stop",
        134 => c"Keypad = (AS400)",
        140 => c"International6",
        141 => c"International7",
        142 => c"International8",
        143 => c"International9",
        149 => c"Lang6",
        150 => c"Lang7",
        151 => c"Lang8",
        152 => c"Lang9",
        153 => c"AltErase",
        154 => c"SysReq",
        155 => c"Cancel",
        156 => c"Clear",
        157 => c"Prior",
        158 => c"Return",
        159 => c"Separator",
        160 => c"Out",
        161 => c"Oper",
        162 => c"Clear / Again",
        163 => c"CrSel",
        164 => c"ExSel",
        176 => c"Keypad 00",
        177 => c"Keypad 000",
        178 => c"ThousandsSeparator",
        179 => c"DecimalSeparator",
        180 => c"CurrencyUnit",
        181 => c"CurrencySubUnit",
        184 => c"Keypad {",
        185 => c"Keypad }",
        186 => c"Keypad Tab",
        188 => c"Keypad A",
        189 => c"Keypad B",
        190 => c"Keypad C",
        191 => c"Keypad D",
        192 => c"Keypad E",
        193 => c"Keypad F",
        194 => c"Keypad XOR",
        195 => c"Keypad ^",
        196 => c"Keypad %",
        197 => c"Keypad <",
        198 => c"Keypad >",
        199 => c"Keypad &",
        200 => c"Keypad &&",
        201 => c"Keypad |",
        202 => c"Keypad ||",
        203 => c"Keypad :",
        205 => c"Keypad Space",
        206 => c"Keypad @",
        207 => c"Keypad !",
        213 => c"Keypad MemMultiply",
        214 => c"Keypad MemDivide",
        215 => c"Keypad +/-",
        218 => c"Keypad Binary",
        219 => c"Keypad Octal",
        220 => c"Keypad Decimal",
        221 => c"Keypad Hexadecimal",
        257 => c"ModeSwitch",
        262 => c"AudioMute",
        264 => c"WWW",
        266 => c"Calculator",
        267 => c"Computer",
        275 => c"BrightnessDown",
        276 => c"BrightnessUp",
        277 => c"DisplaySwitch",
        278 => c"KBDIllumToggle",
        279 => c"KBDIllumDown",
        280 => c"KBDIllumUp",
        _ => c"",
    }
}

pub fn from_name(text: &[u8]) -> u32 {
    if text.is_empty() {
        return 0;
    }
    match text {
        b"Enter" | b"enter" => 40,
        b"esc" | b"Esc" => 41,
        _ => (4..=284)
            .find(|&i| name(i).to_bytes().eq_ignore_ascii_case(text))
            .unwrap_or(0),
    }
}
pub fn symbol(scan: u32) -> i32 {
    match scan {
        0 => 0,
        40 => 13,
        41 => 27,
        42 => 8,
        43 => 9,
        44 => 32,
        76 => 127,
        _ => match name(scan).to_bytes() {
            [ascii] => ascii.to_ascii_lowercase().into(),
            _ => scan as i32 | 1 << 30,
        },
    }
}
pub fn from_symbol(key: i32) -> u32 {
    if key & 1 << 30 != 0 {
        return (key & !(1 << 30)) as u32;
    }
    let key = if (65..=90).contains(&key) {
        key + 32
    } else {
        key
    };
    (4..=284).find(|&i| symbol(i) == key).unwrap_or(0)
}

#[test]
fn physical_names_and_symbols_roundtrip() {
    for scan in 4..=284 {
        if !name(scan).is_empty() {
            // Both USB Return keys have historically shared one label.
            assert_eq!(
                from_name(name(scan).to_bytes()),
                if scan == 158 { 40 } else { scan }
            );
            assert_eq!(from_symbol(symbol(scan)), scan);
        }
    }
}
