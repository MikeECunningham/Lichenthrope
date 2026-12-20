use super::*;
use crate::{graphics::animationreader::witness::clip, main::steps::action::Bytes};

unsafe fn fades(out: &mut Bytes, group: Ptr) {
    unsafe {
        let elements = view::elements::<296>(group.add(FADE_COLLECTION_FADE_OUT));
        out.number(elements.len() as u32);
        for index in 0..elements.len() {
            let fade = elements.first.add(296 * index as usize);
            clip(out, fade.add(ANIMATION_FADE_OUT_READER));
            out.words(
                fade,
                &[ANIMATION_FADE_OUT_OPAC, ANIMATION_FADE_OUT_FADE_SPEED],
            );
            out.flags(fade, &[ANIMATION_FADE_OUT_OVERSHOOT]);
        }
    }
}

pub(crate) unsafe fn playback(out: &mut Bytes, client: Ptr) {
    unsafe {
        out.string(client.add(ANIMATION_CLIENT_CURRENT_ANIM));
        out.flags(client, &[ANIMATION_CLIENT_FLAGS]);
        clip(out, client.add(ANIMATION_CLIENT_READER));
        fades(out, client.add(ANIMATION_CLIENT_FADE_OUT));
        let layers = view::elements::<280>(client.add(ANIMATION_CLIENT_LAYERS));
        out.number(layers.len() as u32);
        for index in 0..layers.len() {
            let layer = layers.first.add(index as usize * 280);
            out.words(
                layer,
                &[
                    ANIMATION_LAYER_ID,
                    ANIMATION_LAYER_OPAC,
                    ANIMATION_LAYER_OPAC_MULT,
                    ANIMATION_LAYER_FADE_OPAC,
                    ANIMATION_LAYER_FADE_SPEED,
                ],
            );
            out.flags(layer, &[ANIMATION_LAYER_FADING]);
            clip(out, layer.add(ANIMATION_LAYER_READER));
            fades(out, layer.add(ANIMATION_LAYER_FADE_OUT));
        }
    }
}
