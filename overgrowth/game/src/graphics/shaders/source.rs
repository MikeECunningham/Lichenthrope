//! Expand game shader directives before either graphics driver sees them.
//! Work on bytes so a non-UTF8 comment cannot corrupt an otherwise valid
//! material. The stage header order and line endings are part of cache keys.
// Derived from Graphics/shaders.cpp. Copyright 2022 Wolfire Games LLC
// and Overgrowth Online contributors. SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
use super::{FRAGMENT, GEOM, TESS_CTRL, TESS_EVAL, VERTEX};
use std::borrow::Cow;

#[derive(Default)]
pub(super) struct Features {
    pub sample_shading: bool,
    pub lod: bool,
    pub vulkan: bool,
}

#[derive(Debug)]
pub(super) struct Stage {
    pub source: Vec<u8>,
    pub transparent: bool,
    pub tangent: bool,
    pub color: bool,
    pub velocity: bool,
    pub depth_only: bool,
    pub particle: bool,
    pub blend: [i32; 2],
    pub game_version: [i32; 2],
    version: i32,
    ray_queries: bool,
}

fn directive(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let text = line
        .trim_ascii_start()
        .strip_prefix(b"#")?
        .trim_ascii_start();
    let end = text
        .iter()
        .position(u8::is_ascii_whitespace)
        .unwrap_or(text.len());
    Some((&text[..end], text[end..].trim_ascii_start()))
}
fn word(raw: &[u8]) -> &[u8] {
    raw.split(u8::is_ascii_whitespace)
        .next()
        .unwrap_or_default()
}
fn number(raw: &[u8]) -> Result<i32, String> {
    std::str::from_utf8(word(raw))
        .ok()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| {
            format!(
                "Invalid shader version {}",
                String::from_utf8_lossy(word(raw))
            )
        })
}

impl Stage {
    fn pragma(&mut self, name: &[u8]) -> bool {
        match name {
            b"transparent" => self.transparent = true,
            b"use_tangent" => self.tangent = true,
            b"blendmode_add" => self.blend = [770, 1],
            b"blendmode_multiply" => self.blend = [774, 771],
            b"bind_out_color" => self.color = true,
            b"bind_out_vel" => self.velocity = true,
            _ => return false,
        }
        true
    }

    // The engine resolves relative includes against the shader directory
    // (including enabled mod overlays). Do not suppress repeated includes:
    // shader authors use macros around them. Reject only active recursion.
    fn expand(
        &mut self,
        text: &[u8],
        stack: &mut Vec<Vec<u8>>,
        read: &mut impl FnMut(&[u8]) -> Result<Vec<u8>, String>,
    ) -> Result<(), String> {
        for record in text.split_inclusive(|b| matches!(b, b'\n' | b'\r')) {
            let (line, newline) = match record.split_last() {
                Some((b'\n' | b'\r', line)) => (line, &record[line.len()..]),
                _ => (record, &[][..]),
            };
            if self.source.len().saturating_add(record.len()) > 64 * 1024 * 1024 {
                return Err("Expanded shader exceeds 64 MiB".into());
            }
            let mut include = None;
            let mut blank = false;
            let comment = match directive(line) {
                Some((b"include", value)) => {
                    let Some(path) = value
                        .strip_prefix(b"\"")
                        .and_then(|s| s.iter().position(|&c| c == b'"').map(|n| &s[..n]))
                        .filter(|s| !s.is_empty() && !s.contains(&0))
                    else {
                        return Err(format!(
                            "Invalid shader include {}",
                            String::from_utf8_lossy(value)
                        ));
                    };
                    if stack.len() >= 64 || stack.iter().any(|p| p == path) {
                        return Err(format!(
                            "Recursive or excessively nested shader include {}",
                            String::from_utf8_lossy(path)
                        ));
                    }
                    self.ray_queries |= path == b"rt_reflect.glsl";
                    include = Some(path);
                    blank = true;
                    true
                }
                Some((b"pragma", value)) => self.pragma(word(value)),
                Some((label @ (b"version" | b"og_version_major" | b"og_version_minor"), value)) => {
                    let n = number(value)?;
                    match label {
                        b"version" => self.version = n,
                        b"og_version_major" => self.game_version[0] = n,
                        _ => self.game_version[1] = n,
                    }
                    blank = true;
                    true
                }
                _ => false,
            };
            if comment {
                self.source.extend_from_slice(b"//");
            }
            self.source.extend_from_slice(line);
            if blank {
                self.source.push(b'\n');
            }
            if let Some(path) = include {
                let contents = read(path)?;
                stack.push(path.to_vec());
                self.expand(&contents, stack, read)?;
                stack.pop();
            }
            self.source.extend_from_slice(newline);
        }
        Ok(())
    }
}

pub(super) fn prepare(
    name: &[u8],
    kind: u32,
    text: &[u8],
    defines: &[&[u8]],
    features: Features,
    mut read: impl FnMut(&[u8]) -> Result<Vec<u8>, String>,
) -> Result<Stage, String> {
    let mut stage = Stage {
        source: Vec::with_capacity(text.len() + 256),
        transparent: defines.contains(&b"ALPHA".as_slice()),
        tangent: defines.contains(&b"TANGENT".as_slice()),
        color: false,
        velocity: false,
        depth_only: defines.contains(&b"DEPTH_ONLY".as_slice()),
        particle: defines.contains(&b"PARTICLE".as_slice()),
        blend: [770, 771],
        game_version: [-1; 2],
        version: 130,
        ray_queries: false,
    };
    let text = particle_source(name, kind, text);
    stage.expand(&text, &mut Vec::new(), &mut read)?;
    stage.velocity &= !defines.contains(&b"NO_VELOCITY_BUF".as_slice());
    let rt = features.vulkan
        && kind == FRAGMENT
        && stage.ray_queries
        && defines.contains(&b"RT_REFLECTIONS".as_slice());
    let version = if rt {
        stage.version.max(460)
    } else {
        stage.version
    };
    let mut header = format!("#version {version}\n").into_bytes();
    if rt {
        for ext in [
            "ray_query",
            "ray_tracing_position_fetch",
            "nonuniform_qualifier",
            "buffer_reference",
            "buffer_reference_uvec2",
        ] {
            header.extend_from_slice(format!("#extension GL_EXT_{ext} : require\n").as_bytes());
        }
    }
    if kind == FRAGMENT && (features.vulkan || features.lod) {
        header.extend_from_slice(b"#extension GL_ARB_shader_texture_lod : enable\n");
    }
    if features.vulkan || features.sample_shading {
        header.extend_from_slice(b"#define ARB_sample_shading_available\n");
    }
    for def in defines.iter().rev() {
        header.extend_from_slice(b"#define ");
        header.extend_from_slice(def);
        header.push(b'\n');
    }
    header.extend_from_slice(match kind {
        VERTEX => b"#define VERTEX_SHADER\n",
        FRAGMENT => b"#define FRAGMENT_SHADER\n",
        GEOM => b"#define GEOMETRY_SHADER\n",
        TESS_CTRL => b"#define TESSELATION_CONTROL_SHADER\n",
        TESS_EVAL => b"#define TESSELATION_EVALUATOR_SHADER\n",
        _ => b"",
    });
    header.extend_from_slice(b"#define GAMMA_CORRECT\n");
    header.reserve_exact(stage.source.len());
    header.extend_from_slice(&stage.source);
    stage.source = header;
    Ok(stage)
}

// Older video particle materials address the removed fixed-function
// pipeline. Remap their inputs to the actual streamed quad and depth
// attachment. Keep the artist's color math and blend directives intact.
// A replacement material that already uses explicit inputs passes through.
fn particle_source<'a>(name: &[u8], kind: u32, source: &'a [u8]) -> Cow<'a, [u8]> {
    let file = name
        .rsplit(|c| matches!(c, b'/' | b'\\'))
        .next()
        .unwrap_or_default();
    let stem = file.split(|b| *b == b'.').next().unwrap_or_default();
    if !matches!(
        stem,
        b"theora"
            | b"theoraadd"
            | b"theoraaddsoft"
            | b"theoraalpha"
            | b"theoraalphasoft"
            | b"theorablood"
            | b"theorabluescreensoft"
            | b"theorasoft"
    ) {
        return Cow::Borrowed(source);
    }
    let Ok(text) = std::str::from_utf8(source) else {
        return Cow::Borrowed(source);
    };
    let revised = match kind {
        VERTEX if text.contains("ftransform()") && text.contains("gl_MultiTexCoord0") => text
            .replacen("void main","in vec3 vertex_attrib;\nin vec2 tex_coord_attrib;\nuniform mat4 mvp;\nuniform vec4 color_tint;\nout vec2 particle_uv;\nout vec4 particle_color;\nvoid main",1)
            .replace("#extension GL_ARB_texture_rectangle : enable","")
            .replace("sampler2DRect","sampler2D")
            .replace("ftransform()","(mvp * vec4(vertex_attrib, 1.0))")
            .replace("gl_MultiTexCoord0","tex_coord_attrib")
            .replace("gl_TexCoord[0]","particle_uv")
            .replace("gl_FrontColor","particle_color")
            .replace("gl_Color","color_tint"),
        FRAGMENT if text.contains("gl_TexCoord[0]") && text.contains("gl_FragColor") => text
            // The unused helper references fixed-function shadow matrices.
            .replace("#include \"lighting.glsl\"","")
            .replace("#extension GL_ARB_texture_rectangle : enable","")
            .replacen("void main","#pragma bind_out_color\nin vec2 particle_uv;\nin vec4 particle_color;\nout vec4 out_color;\nvoid main",1)
            .replace("gl_FragColor","out_color")
            .replace("min(1.0,colormap.xyz", "min(vec3(1.0),colormap.xyz")
            .replace("gl_Color","particle_color")
            .replace("gl_TexCoord[0]","particle_uv")
            .replace("sampler2DRect","sampler2D")
            .replace("texture2DRect(tex5,gl_FragCoord.xy)","texelFetch(tex5, ivec2(gl_FragCoord.xy), 0)")
            .replace("texture2D(","texture("),
        _=>return Cow::Borrowed(source),
    };
    Cow::Owned(revised.into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_includes_preserve_flags_version_and_definition_order() {
        let mut loaded = Vec::new();
        let stage=prepare(b"test.frag",FRAGMENT,
            b"#version 150\r\n#pragma bind_out_color\n#include \"one\"\n#pragma bind_out_vel\n#pragma custom\n",
            &[b"TANGENT",b"RT_REFLECTIONS",b"NO_VELOCITY_BUF"],
            Features { vulkan:true,..Default::default() },
            |path| {
                loaded.push(path.to_vec());
                Ok(match path {
                    b"one"=> b"#include \"rt_reflect.glsl\"\n#og_version_major 3".to_vec(),
                    b"rt_reflect.glsl"=> b"#pragma blendmode_add\n#og_version_minor 12\n".to_vec(),
                    _=>panic!("unexpected include"),
                })
            }).unwrap();
        assert_eq!(loaded, [b"one".as_slice(), b"rt_reflect.glsl"]);
        assert_eq!(stage.game_version, [3, 12]);
        assert!(stage.tangent && stage.color && !stage.velocity);
        assert_eq!(stage.blend, [770, 1]);
        let text = String::from_utf8(stage.source).unwrap();
        assert!(text.starts_with("#version 460\n#extension GL_EXT_ray_query"));
        assert!(text.contains("#define NO_VELOCITY_BUF\n#define RT_REFLECTIONS\n#define TANGENT\n#define FRAGMENT_SHADER\n#define GAMMA_CORRECT\n//#version 150\n\r\n"));
        assert!(text.ends_with("//#pragma bind_out_vel\n#pragma custom\n"));
    }

    #[test]
    fn repeated_include_is_valid_but_a_cycle_or_malformed_path_is_an_error() {
        let load = |text: &[u8]| {
            prepare(
                b"test.vert",
                VERTEX,
                text,
                &[],
                Default::default(),
                |path| match path {
                    b"loop" => Ok(b"#include \"loop\"\n".to_vec()),
                    b"ok" => Ok(b"foo".to_vec()),
                    _ => Err("missing".into()),
                },
            )
        };
        let stage = load(b"// #include \"skip\"\n#include \"ok\"\n#include \"ok\"").unwrap();
        assert!(
            stage
                .source
                .ends_with(b"// #include \"skip\"\n//#include \"ok\"\nfoo\n//#include \"ok\"\nfoo")
        );
        for input in [
            b"#include \"loop\"".as_slice(),
            b"#include \"oops",
            b"#include \"\"",
            b"#include \"missing\"",
            b"#version invalid",
        ] {
            assert!(load(input).is_err());
        }
    }

    #[test]
    fn use_particle_inputs_only_for_legacy_materials() {
        let name = b"Data/GLSL/theoraaddsoft.frag";
        let modern = b"void main(){}";
        assert!(matches!(
            particle_source(name, FRAGMENT, modern),
            Cow::Borrowed(_)
        ));
        let legacy = b"uniform sampler2DRect tex5;\nvoid main(){gl_FragColor = gl_TexCoord[0];}";
        assert!(matches!(
            particle_source(b"other.frag", FRAGMENT, legacy),
            Cow::Borrowed(_)
        ));
        let stage = prepare(
            name,
            FRAGMENT,
            legacy,
            &[],
            Features::default(),
            |_| unreachable!(),
        )
        .unwrap();
        let text = String::from_utf8(stage.source).unwrap();
        assert!(stage.color && text.contains("uniform sampler2D tex5"));
        assert!(text.contains("out_color = particle_uv"));
        assert!(!text.contains("gl_TexCoord"));
    }
}
