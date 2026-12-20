"""Call both versions of the PCM, fade, limiter and transition paths."""
from pathlib import Path
from array import array
import shlex
import subprocess
import os
from direct_units import UNITS
from test_libm import pinned_libm
import soundtrack

HERE = Path(__file__).resolve().parents[1]
ROOT = Path(os.environ.get("OVERDONE_SOURCE",HERE.parents[1]/"overgrowth-online")).resolve()
OUT = HERE.parent/"target/audio-check"
OUT.mkdir(parents=True,exist_ok=True)
cpp = shlex.split(os.environ.get("CXX","c++"))
src = ROOT/"Source"
rust = "".join(f'#[path="{HERE}/src/{name}.rs"] mod {name};\n' for name in ("audio","soundtrack"))
rust += 'mod physics {#[path="'+str(HERE)+'/src/scalar.rs"] pub mod scalar;}'


def run(version):
    link = []
    music = (ROOT/soundtrack.SOURCE).read_text()
    if version=="original":
        for name in UNITS["audio"]:
            file = src/(name+".cpp")
            # Only remove engine logging. Inputs have matching rates and channels.
            text = file.read_text().replace("#include <Logging/logdata.h>","").replace("#include <Utility/assert.h>","")
            text = text.replace("LOG_ASSERT(","assert(").replace('LOGE << "No transition function used" << std::endl;', 'abort();')
            out = OUT/file.name
            out.write_text("#include <cassert>\n"+text)
            link.extend(["-iquote",file.parent,out])
    else:
        music = soundtrack.patch(music)
        opts = ["--cfg","lich_bullet_reference"] if version=="host" else []
        subprocess.run(["rustc","--edition=2024","--crate-type=staticlib","-O","-Adead_code",
                        "-C","panic=abort","--extern","libm="+str(pinned_libm()),*opts,
                        "-","-o",OUT/"audio.a"],input=rust,text=True,check=True)
        link = [OUT/"audio.a","-ldl","-lpthread"]
    pre = music.index("static void ToHighResBufferSegment" if version=="original" else "static_assert(")
    start = music.index("    if (songbuf.data_size > 0)" if version=="original" else "    lich_channel_gain(")
    code = music[pre:music.index("PlayedInterface::PlayedInterface")]
    code += 'void track(BufferSegment &songbuf,int &current_volume_step,float &from_gain,float target_gain,float &current_gain,float volume_change_per_second){\n'
    code += music[start:music.index("    if (IsAtEnd())",start)]+'}\n'
    code += 'void master(HighResBufferSegment &data,int &current_volume_step,float &volume_start,float volume_target,float volume_change_per_second){ auto* buffer=&data;\n'
    code += music[music.index("{",music.index("void Soundtrack::PostProcessVolume"))+1:music.index("void Soundtrack::Dispose")]
    (OUT/"music.inc").write_text(code)
    exe=OUT/version
    subprocess.run([*cpp,"-std=c++14","-O3","-ffp-contract=off","-I",src,"-I",OUT,
                    HERE/"tests/audio_trace.cpp",*link,"-o",exe],check=True)
    return array("i",subprocess.check_output([exe],timeout=20))


old = run("original")
for variant in ("host","portable"):
    trace = run(variant)
    assert len(trace)==len(old)
    diff = [abs(x-y) for x,y in zip(old,trace) if x!=y]
    print(variant,len(old),"PCM fields,",len(diff),"differences, max",max(diff,default=0))
    assert max(diff,default=0)<=(0 if variant=="host" else 1)
