// SPDX-License-Identifier: Apache-2.0
//! A clip's clock advances with the particle. Renderer state is created only
//! on the first visible frame and is never consulted when advancing the clock.
use super::{Media, PARTICLE_TYPE_AE_REF, ffi};
use crate::{
    asset::asset::animationeffect::{
        self,
        playback::{Clip, Decoder},
    },
    graphics::textures::VideoTexture,
};
use std::{
    cell::{Cell, RefCell},
    sync::Arc,
};

pub(super) struct Animation {
    clip: Arc<Clip>,
    elapsed: Cell<f64>,
    render: RefCell<Render>,
}

#[derive(Default)]
enum Render {
    #[default]
    Unloaded,
    Playing(Box<(Decoder, VideoTexture)>),
    Failed,
}

impl Animation {
    pub fn new(clip: Arc<Clip>) -> Self {
        Self {
            clip,
            elapsed: Cell::new(0.),
            render: RefCell::default(),
        }
    }
    pub fn advance(&self, dt: f32) -> bool {
        self.elapsed.set(self.elapsed.get() + f64::from(dt));
        self.clip.index(self.elapsed.get()).is_none()
    }
    /// The renderer and media lease must be live on the current thread.
    pub unsafe fn bind(&self, media: &Media) -> bool {
        let Some(index) = self.clip.index(self.elapsed.get()) else {
            return false;
        };
        if !self.clip.is_movie() {
            // SAFETY: Media holds the type and its animation reference.
            return unsafe {
                let handle = ffi::asset_ref_get_2(media.lease()).add(PARTICLE_TYPE_AE_REF);
                if let Some(frame) = animationeffect::frame(handle, index) {
                    crate::calls::textures_bind_texture(ffi::textures_instance(), frame);
                    true
                } else {
                    false
                }
            };
        }
        let mut render = self.render.borrow_mut();
        match unsafe { render.frame(&self.clip, index) } {
            Ok(bound) => bound,
            Err(reason) => {
                eprintln!("Could not play particle movie: {reason}");
                *render = Render::Failed;
                false
            }
        }
    }
}

impl Render {
    unsafe fn frame(&mut self, clip: &Clip, index: u64) -> Result<bool, String> {
        if matches!(self, Self::Unloaded) {
            let decoder = Decoder::open(clip)?;
            let texture = unsafe { VideoTexture::allocate(decoder.extent) }
                .ok_or("could not allocate a video texture")?;
            *self = Self::Playing(Box::new((decoder, texture)));
        }
        let Self::Playing(state) = self else {
            return Ok(false);
        };
        let (decoder, texture) = &mut **state;
        if !texture.present(decoder.frame(index)?) {
            return Err("could not update the video texture".into());
        }
        Ok(true)
    }
}
