//! Rust ownership boundary for the optional NRD dispatch generator. The SDK
//! owns the shader code and resource tables for the lifetime of an instance.
//! A list of dispatches is valid only until its next call, so it borrows the
//! instance exclusively. No Vulkan device or gameplay state enters the SDK.
// SPDX-License-Identifier: Apache-2.0

use super::Frame;
use libloading::Library;
use std::{ffi::c_void, path::Path, ptr};
#[allow(clippy::all)]
mod raw {
    include!(concat!(env!("OUT_DIR"), "/nrd.rs"));
}
use api::{
    CommonSettings, DenoiserDesc, DispatchDesc, Instance, InstanceCreationDesc, InstanceDesc,
    LibraryDesc, ReblurSettings, SigmaSettings,
};
pub(super) use raw::root::nrd as api;

fn defaults() -> (CommonSettings, SigmaSettings, ReblurSettings) {
    Default::default()
}

type Status = api::Result::Type;
type Load = unsafe extern "C" fn() -> *const LibraryDesc;
type Create = unsafe extern "C" fn(*const InstanceCreationDesc, *mut *mut Instance) -> Status;
type Info = unsafe extern "C" fn(*const Instance) -> *const InstanceDesc;
pub(super) struct Sdk {
    _library: Library,
    instance: *mut Instance,
    pub desc: InstanceDesc,
    pub offsets: api::SPIRVBindingOffsets,
    destroy: unsafe extern "C" fn(*mut Instance),
    common: unsafe extern "C" fn(*mut Instance, *const CommonSettings) -> Status,
    settings: unsafe extern "C" fn(*mut Instance, u32, *const c_void) -> Status,
    compute: unsafe extern "C" fn(
        *mut Instance,
        *const u32,
        u32,
        *mut *const DispatchDesc,
        *mut u32,
    ) -> Status,
}
impl Drop for Sdk {
    fn drop(&mut self) {
        unsafe { (self.destroy)(self.instance) }
    }
}

const SUN: u32 = 1;
const LIGHTS: u32 = 2;
const AO: u32 = 3;
const GI: u32 = 4;

impl Sdk {
    pub fn load() -> Result<Self, &'static str> {
        let file = std::env::current_exe()
            .map_err(|_| "missing executable path")?
            .with_file_name("libNRD.so");
        let installed = Path::new(env!("LICH_NRD_LIBRARY"));
        let file = if file.is_file() {
            file.as_path()
        } else {
            installed
        };
        if !file.is_absolute() {
            return Err("no local library");
        }
        // Resolve all symbols before allocating anything. Never search the
        // current directory, a mod directory, or the user's library path.
        unsafe {
            let library = Library::new(file).map_err(|_| "cannot load libNRD.so")?;
            macro_rules! entry {
                ($k:literal) => {
                    *library
                        .get(concat!($k, "\0").as_bytes())
                        .map_err(|_| concat!("missing ", $k))?
                };
            }
            let load: Load = entry!("GetLibraryDesc");
            let create: Create = entry!("CreateInstance");
            let info: Info = entry!("GetInstanceDesc");
            let destroy: unsafe extern "C" fn(*mut Instance) = entry!("DestroyInstance");
            let common = entry!("SetCommonSettings");
            let settings = entry!("SetDenoiserSettings");
            let compute = entry!("GetComputeDispatches");
            let version = load().as_ref().ok_or("missing library description")?;
            if u32::from(version.versionMajor) != raw::root::NRD_VERSION_MAJOR
                || u32::from(version.versionMinor) != raw::root::NRD_VERSION_MINOR
                || version.normalEncoding != api::NormalEncoding::R10_G10_B10_A2_UNORM
                || version.roughnessEncoding != api::RoughnessEncoding::LINEAR
            {
                return Err("incompatible NRD version or signal encoding");
            }
            let denoisers = [
                DenoiserDesc {
                    identifier: SUN,
                    denoiser: api::Denoiser::SIGMA_SHADOW,
                },
                DenoiserDesc {
                    identifier: LIGHTS,
                    denoiser: api::Denoiser::SIGMA_SHADOW_TRANSLUCENCY,
                },
                DenoiserDesc {
                    identifier: AO,
                    denoiser: api::Denoiser::REBLUR_DIFFUSE_OCCLUSION,
                },
                DenoiserDesc {
                    identifier: GI,
                    denoiser: api::Denoiser::REBLUR_DIFFUSE_SH,
                },
            ];
            let ci = InstanceCreationDesc {
                allocationCallbacks: Default::default(),
                denoisers: denoisers.as_ptr(),
                denoisersNum: denoisers.len() as _,
            };
            let mut instance = ptr::null_mut();
            if create(&ci, &mut instance) != api::Result::SUCCESS || instance.is_null() {
                return Err("instance creation failed");
            }
            let Some(desc) = info(instance).as_ref().copied() else {
                destroy(instance);
                return Err("missing instance description");
            };
            let sdk = Self {
                _library: library,
                instance,
                desc,
                offsets: version.spirvBindingOffsets,
                destroy,
                common,
                settings,
                compute,
            };
            if !matches!(
                (
                    desc.resourcesSpaceIndex,
                    desc.constantBufferAndSamplersSpaceIndex
                ),
                (0, 1) | (1, 0)
            ) || desc.samplersNum > api::Sampler::MAX_NUM
                || desc.shaderEntryPoint.is_null()
                || desc.constantBufferMaxDataSize == 0
            {
                return Err("unsupported shader layout");
            }
            Ok(sdk)
        }
    }

    pub fn dispatches(
        &mut self,
        f: &Frame,
        index: u32,
        initialized: u32,
        previous: u32,
    ) -> Option<&[DispatchDesc]> {
        let signals = f.signals();
        if signals == 0 || f.width == 0 || f.height == 0 {
            return None;
        }
        let size = [f.width.try_into().ok()?, f.height.try_into().ok()?];
        let (mut common, lights, mut gi) = defaults();
        common.viewToClipMatrix = f.proj;
        common.viewToClipMatrixPrev = f.proj_prev;
        common.worldToViewMatrix = f.view;
        common.worldToViewMatrixPrev = f.view_prev;
        common.motionVectorScale = [1.0; 3];
        common.resourceSize = size;
        common.resourceSizePrev = size;
        common.rectSize = size;
        common.rectSizePrev = size;
        common.denoisingRange = f.denoising_range;
        common.frameIndex = index;
        // Clear per signal on first use. A simple camera cut only invalidates
        // temporal accumulation and does not require erasing the history pool.
        if signals & !initialized != 0 {
            common.accumulationMode = api::AccumulationMode::CLEAR_AND_RESTART;
        } else if f.reset || signals & !previous != 0 {
            common.accumulationMode = api::AccumulationMode::RESTART;
        }
        let sun = SigmaSettings {
            lightDirection: f.sun,
            ..lights
        };
        let mut ao = gi;
        ao.hitDistanceParameters.A = f.ao_range.max(0.01);
        ao.hitDistanceParameters.B = 0.;
        ao.hitDistanceParameters.C = 1.;
        gi.checkerboardMode = api::CheckerboardMode::BLACK;
        let mut ids = [0u32; 4];
        let mut len = 0;
        for (id, on) in [
            (SUN, f.sun_shadow),
            (LIGHTS, f.lights),
            (AO, f.ao),
            (GI, f.gi),
        ] {
            if on {
                ids[len] = id;
                len += 1
            }
        }
        let mut ptr = ptr::null();
        let mut n = 0;
        // No temporary is retained by any of the settings calls.
        unsafe {
            if (self.common)(self.instance, &common) != api::Result::SUCCESS {
                return None;
            }
            for (id, data) in [
                (SUN, ptr::from_ref(&sun).cast()),
                (LIGHTS, ptr::from_ref(&lights).cast()),
                (AO, ptr::from_ref(&ao).cast()),
                (GI, ptr::from_ref(&gi).cast()),
            ] {
                if (self.settings)(self.instance, id, data) != api::Result::SUCCESS {
                    return None;
                }
            }
            if (self.compute)(self.instance, ids.as_ptr(), len as u32, &mut ptr, &mut n)
                != api::Result::SUCCESS
                || ptr.is_null()
                || n == 0
            {
                return None;
            }
            Some(std::slice::from_raw_parts(ptr, n as usize))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_signals_and_history_restart() {
        if !Path::new(env!("LICH_NRD_LIBRARY")).is_file() {
            return;
        }
        let mut sdk = Sdk::load().expect("load the installed NRD with its matching headers");
        let desc = sdk.desc;
        assert!(desc.pipelinesNum > 0);
        for i in 0..desc.pipelinesNum {
            let pd = unsafe { *desc.pipelines.add(i as usize) };
            let shader = pd.computeShaderSPIRV;
            assert!(
                shader.size >= 20 && shader.size.is_multiple_of(4) && !shader.bytecode.is_null()
            );
            assert_eq!(
                unsafe { shader.bytecode.cast::<u32>().read_unaligned() },
                0x07230203
            );
        }
        let view = [
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
        ];
        let proj = [
            0.65, 0., 0., 0., 0., 1., 0., 0., 0., 0., -1.001, -1., 0., 0., -0.1, 0.,
        ];
        let mut frame = Frame {
            width: 805,
            height: 483,
            view,
            proj,
            view_prev: view,
            proj_prev: proj,
            sun: [0., 1., 0.],
            ao_range: 1.5,
            sun_shadow: true,
            lights: true,
            ao: true,
            gi: true,
            reset: false,
            denoising_range: 1000.,
            sh: Default::default(),
        };
        let mut seen = 0;
        let mut previous = 0;
        for (tick, signals) in [1, 3, 7, 15, 15, 1, 8, 15].into_iter().enumerate() {
            frame.ao = signals & 2 != 0;
            frame.gi = signals & 8 != 0;
            frame.sun_shadow = signals & 1 != 0;
            frame.lights = signals & 4 != 0;
            frame.reset = tick == 7;
            assert_eq!(frame.signals(), signals);
            let passes = sdk
                .dispatches(&frame, tick as u32, seen, previous)
                .expect("valid SIGMA/REBLUR frame");
            assert!(passes.len() <= 256);
            for pass in passes {
                assert!(pass.gridWidth > 0 && pass.gridHeight > 0);
                assert!(u32::from(pass.pipelineIndex) < desc.pipelinesNum);
                assert!(pass.constantBufferDataSize <= desc.constantBufferMaxDataSize);
                let pd = unsafe { *desc.pipelines.add(pass.pipelineIndex as usize) };
                let mut i = 0;
                for j in 0..pd.resourceRangesNum {
                    let range = unsafe { *pd.resourceRanges.add(j as usize) };
                    for _ in 0..range.descriptorsNum {
                        assert!(i < pass.resourcesNum);
                        let resource = unsafe { *pass.resources.add(i as usize) };
                        assert_eq!(resource.descriptorType, range.descriptorType);
                        i += 1;
                    }
                }
                assert_eq!(i, pass.resourcesNum);
            }
            seen |= signals;
            previous = signals;
        }
    }
}
