//! Narrow C interface to glslang. Keep both DSOs loaded until process exit,
//! as compiled shaders and the default resources belong to those libraries.
// Portions copyright Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

use super::{ERROR, INFO, base, log, spirv};
#[cfg(windows)]
use libloading::Library;
#[cfg(unix)]
use libloading::os::unix::{Library, RTLD_LOCAL, RTLD_NOW};
use std::{
    ffi::{CStr, c_char, c_void},
    path::PathBuf,
    ptr,
    sync::OnceLock,
};

const COMPUTE: usize = 5;
const NAMES: [&str; 5] = [
    "vertex",
    "tessellation control",
    "tessellation evaluation",
    "geometry",
    "fragment",
];
const MESSAGES: i32 = 8 | 16; // SPIR-V and Vulkan rules
const OPTIONS: i32 = 1 | 2 | 4; // Map bindings and locations, relaxed Vulkan rules
type Object = *mut c_void;

#[derive(Default)]
#[repr(C)]
struct Version {
    major: i32,
    minor: i32,
    patch: i32,
    flavor: *const c_char,
}

#[repr(C)]
struct Input {
    language: i32,
    stage: i32,
    client: i32,
    client_version: i32,
    target: i32,
    target_version: i32,
    code: *const c_char,
    default_version: i32,
    profile: i32,
    force: i32,
    forward: i32,
    messages: i32,
    resource: *const c_void,
    callbacks: [Object; 3],
    context: Object,
}
const _: () = assert!(size_of::<Version>() == 24 && size_of::<Input>() == 96);

macro_rules! compiler {
    ($($field:ident : $symbol:literal => $sig:ty),+ $(,)?) => {
        pub(super) struct Compiler {
            pub(super) version: String,
            resource: unsafe extern "C" fn() -> *const c_void,
            $($field: $sig,)+
            _limits: Library,
            _compiler: Library,
        }
        impl Compiler {
            unsafe fn open(lib: Library, limits: Library, from: &str) -> Result<Self,String> {
                unsafe {
                    let resource = symbol(&limits,c"glslang_default_resource")?;
                    let init: unsafe extern "C" fn()->i32 = symbol(&lib,c"glslang_initialize_process")?;
                    let version: unsafe extern "C" fn(*mut Version) = symbol(&lib,c"glslang_get_version")?;
                    let mut driver = Self {
                        version: String::new(), resource,
                        $($field: symbol(&lib,$symbol)?,)+
                        _limits: limits, _compiler: lib,
                    };
                    if init() == 0 || (driver.resource)().is_null() {
                        return Err("glslang failed to initialize".into());
                    }
                    let mut v = Version::default();
                    version(&mut v);
                    let flavor = message(v.flavor);
                    driver.version = format!("{}.{}.{}",v.major,v.minor,v.patch);
                    if !flavor.is_empty() {
                        driver.version.push('-');
                        driver.version.push_str(&flavor);
                    }
                    if driver.version.len() > 63 {
                        driver.version.truncate(driver.version.floor_char_boundary(63));
                    }
                    log(INFO,&format!("SPIR-V: programs missing from the SPIR-V build are compiled with glslang {} ({from})", driver.version));
                    Ok(driver)
                }
            }
        }
    };
}

unsafe fn symbol<T: Copy>(lib: &Library, name: &CStr) -> Result<T, String> {
    unsafe { lib.get::<T>(name.to_bytes_with_nul()) }
        .map(|s| *s)
        .map_err(|_| format!("{} is missing from glslang", name.to_string_lossy()))
}

unsafe fn message(text: *const c_char) -> String {
    if text.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned()
    }
}

compiler! {
    create_shader: c"glslang_shader_create" => unsafe extern "C" fn(*const Input) -> Object,
    delete_shader: c"glslang_shader_delete" => unsafe extern "C" fn(Object),
    options: c"glslang_shader_set_options" => unsafe extern "C" fn(Object,i32),
    preprocess: c"glslang_shader_preprocess" => unsafe extern "C" fn(Object,*const Input) -> i32,
    parse: c"glslang_shader_parse" => unsafe extern "C" fn(Object,*const Input) -> i32,
    shader_log: c"glslang_shader_get_info_log" => unsafe extern "C" fn(Object)->*const c_char,
    create_program: c"glslang_program_create" => unsafe extern "C" fn()->Object,
    delete_program: c"glslang_program_delete" => unsafe extern "C" fn(Object),
    add: c"glslang_program_add_shader" => unsafe extern "C" fn(Object,Object),
    link: c"glslang_program_link" => unsafe extern "C" fn(Object,i32)->i32,
    map: c"glslang_program_map_io" => unsafe extern "C" fn(Object)->i32,
    program_log: c"glslang_program_get_info_log" => unsafe extern "C" fn(Object)->*const c_char,
    generate: c"glslang_program_SPIRV_generate" => unsafe extern "C" fn(Object,i32),
    length: c"glslang_program_SPIRV_get_size" => unsafe extern "C" fn(Object)->usize,
    words: c"glslang_program_SPIRV_get" => unsafe extern "C" fn(Object,*mut u32),
    messages: c"glslang_program_SPIRV_get_messages" => unsafe extern "C" fn(Object)->*const c_char,
}

pub(super) fn load() -> Option<&'static Compiler> {
    static DRIVER: OnceLock<Option<Compiler>> = OnceLock::new();
    DRIVER.get_or_init(|| {
        let mut dirs: Vec<PathBuf> = base().into_iter().collect();
        if let Some(sdk) = std::env::var_os("VULKAN_SDK").filter(|path| !path.is_empty()) {
            let sdk = PathBuf::from(sdk);
            #[cfg(windows)]
            dirs.push(sdk.join("Bin"));
            dirs.push(sdk.join("lib"));
            dirs.push(sdk.join("lib64"));
        }
        // An empty prefix delegates to the dynamic loader's normal search.
        #[cfg(unix)]
        dirs.push(PathBuf::new());
        for dir in dirs {
            #[cfg(windows)]
            let open = |file: &str| unsafe { Library::new(dir.join(format!("{file}.dll"))) };
            #[cfg(unix)]
            let open = |file: &str| unsafe { Library::open(Some(dir.join(format!("lib{file}.so"))),RTLD_NOW|RTLD_LOCAL) };
            let Ok(lib) = open("glslang") else { continue };
            let Ok(limits) = open("glslang-default-resource-limits") else { continue };
            let source = dir.to_string_lossy();
            let from = if source.is_empty() { "the library path" } else { source.as_ref() };
            return unsafe { Compiler::open(lib,limits,from) }.map_err(|e|log(ERROR,&format!("SPIR-V: {e}"))).ok();
        }
        log(ERROR,"SPIR-V: no glslang (install the glslang and glslang-default-resource-limits libraries beside the game): programs missing from the SPIR-V build can't be made");
        None
    }).as_ref()
}

struct Program<'a> {
    api: &'a Compiler,
    program: Object,
    shaders: Vec<(usize, Object)>,
}

impl Drop for Program<'_> {
    fn drop(&mut self) {
        unsafe {
            (self.api.delete_program)(self.program);
            for &(_, shader) in &self.shaders {
                (self.api.delete_shader)(shader);
            }
        }
    }
}

impl<'a> Program<'a> {
    fn create(api: &'a Compiler) -> Result<Self, String> {
        let program = unsafe { (api.create_program)() };
        if program.is_null() {
            return Err("couldn't create shader program".into());
        }
        Ok(Self {
            api,
            program,
            shaders: Vec::new(),
        })
    }

    fn add(&mut self, stage: usize, source: &CStr) -> Result<(), String> {
        let api = self.api;
        let input = Input {
            language: 1,
            stage: stage as i32,
            client: 1,
            client_version: 0x402000, // Vulkan 1.2
            target: 1,
            target_version: 0x10500, // SPIR-V 1.5
            code: source.as_ptr(),
            default_version: if stage == COMPUTE { 460 } else { 100 },
            profile: 1,
            force: 0,
            forward: 0,
            messages: MESSAGES,
            resource: unsafe { (api.resource)() },
            callbacks: [ptr::null_mut(); 3],
            context: ptr::null_mut(),
        };
        unsafe {
            let shader = (api.create_shader)(&input);
            if shader.is_null() {
                return Err("couldn't create shader".into());
            }
            self.shaders.push((stage, shader));
            if stage != COMPUTE {
                (api.options)(shader, OPTIONS);
            }
            if (api.preprocess)(shader, &input) == 0 || (api.parse)(shader, &input) == 0 {
                return Err(message((api.shader_log)(shader)));
            }
            (api.add)(self.program, shader);
        }
        Ok(())
    }

    fn link(&self, map: bool) -> Result<(), String> {
        unsafe {
            if (self.api.link)(self.program, MESSAGES) == 0
                || (map && (self.api.map)(self.program) == 0)
            {
                return Err(format!(
                    "link: {}",
                    message((self.api.program_log)(self.program))
                ));
            }
        }
        Ok(())
    }

    fn generate(&self, stage: usize) -> Result<Vec<u32>, String> {
        unsafe {
            (self.api.generate)(self.program, stage as i32);
            let size = (self.api.length)(self.program);
            if size == 0 {
                let why = message((self.api.messages)(self.program));
                return Err(if why.is_empty() {
                    "no SPIR-V".into()
                } else {
                    format!("no SPIR-V: {why}")
                });
            }
            let mut words = vec![0; size];
            (self.api.words)(self.program, words.as_mut_ptr());
            Ok(words)
        }
    }
}

impl Compiler {
    pub(super) fn compute(&self, code: &CStr) -> Result<Vec<u32>, String> {
        let mut program = Program::create(self)?;
        program.add(COMPUTE, code)?;
        program.link(false)?;
        program.generate(COMPUTE)
    }

    pub(super) fn graphics(&self, sources: &[Option<&CStr>; 5]) -> Result<[Vec<u32>; 5], String> {
        let mut program = Program::create(self)?;
        for (i, source) in sources.iter().enumerate() {
            if let Some(source) = source {
                program
                    .add(i, source)
                    .map_err(|e| format!("{} stage: {e}", NAMES[i]))?;
            }
        }
        program.link(true)?;
        let mut out: [Vec<u32>; 5] = Default::default();
        for &(i, _) in &program.shaders {
            out[i] = program
                .generate(i)
                .map_err(|e| format!("{} stage: {e}", NAMES[i]))?;
        }
        spirv::patch(&mut out)?;
        Ok(out)
    }
}
