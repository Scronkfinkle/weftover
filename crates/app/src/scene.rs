//! Draws cloth with OpenGL, inside a rectangle of the window.

use eframe::egui_glow;
use eframe::glow::{self, HasContext};
use std::sync::Arc;
use weftover_core::yarn::{Mesh, Vertex};

/// A flat picture of the cloth to lay on the sheet.
pub struct Picture {
    pub width: usize,
    pub height: usize,
    /// Front then back, RGB.
    pub faces: [Vec<u8>; 2],
}

pub enum Cloth {
    Yarn(Arc<Mesh>),
    Picture(Arc<Picture>),
}

/// One frame, handed to the graphics card while painting.
pub struct Frame {
    pub cloth: Cloth,
    /// Changes whenever `cloth` does.
    pub version: u64,
    /// Positions of the sheet's particles, row by row from the top.
    pub sheet: Vec<[f32; 3]>,
    pub grid: (usize, usize),
    /// Size of the flat sheet in the same units as `sheet`.
    pub size: [f32; 2],
    /// 0 on the loom, 1 washed.
    pub wash: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub background: [f32; 3],
}

struct Target {
    size: (i32, i32),
    draw: glow::Framebuffer,
    draw_parts: [glow::Renderbuffer; 2],
    show: glow::Framebuffer,
    texture: glow::Texture,
}

struct Shape {
    array: glow::VertexArray,
    buffers: [glow::Buffer; 2],
    count: i32,
}

#[derive(Default)]
pub struct Scene {
    programs: Option<[glow::Program; 2]>,
    sheet: Option<glow::Texture>,
    target: Option<Target>,
    shape: Option<Shape>,
    faces: Vec<glow::Texture>,
    blank: Option<glow::VertexArray>,
    version: Option<u64>,
    pub error: Option<String>,
}

const VERTEX: &str = r#"
layout(location = 0) in vec3 a_loom;
layout(location = 1) in vec3 a_loom_normal;
layout(location = 2) in vec3 a_washed;
layout(location = 3) in vec3 a_washed_normal;
layout(location = 4) in vec3 a_color;
layout(location = 5) in float a_shade;
layout(location = 6) in float a_twist;
uniform sampler2D u_sheet;
uniform vec2 u_threads;
uniform vec2 u_size;
uniform float u_wash;
uniform mat4 u_camera;
uniform bool u_flat;
out vec3 v_color;
out vec3 v_normal;
out vec3 v_at;
out vec2 v_uv;
out float v_shade;
out float v_twist;

vec3 point(ivec2 c) { return texelFetch(u_sheet, c, 0).xyz; }

void main() {
    vec3 p = mix(a_loom, a_washed, u_wash);
    vec3 n = normalize(mix(a_loom_normal, a_washed_normal, u_wash));
    vec2 uv = u_flat ? a_loom.xy : vec2(0.5 + p.x / u_threads.x, 0.5 - p.y / u_threads.y);
    ivec2 grid = textureSize(u_sheet, 0);
    vec2 g = uv * vec2(grid - 1);
    ivec2 c = clamp(ivec2(floor(g)), ivec2(0), grid - 2);
    vec2 f = g - vec2(c);
    vec3 a = point(c), b = point(c + ivec2(1, 0));
    vec3 d = point(c + ivec2(0, 1)), e = point(c + ivec2(1, 1));
    vec3 world = mix(mix(a, b, f.x), mix(d, e, f.x), f.y);
    // Smooth slopes: average the cell before and after, blended by position.
    ivec2 lo = ivec2(0), hi = grid - 1;
    vec3 u0 = point(clamp(c + ivec2(1, 0), lo, hi)) - point(clamp(c - ivec2(1, 0), lo, hi));
    vec3 u1 = point(clamp(c + ivec2(2, 0), lo, hi)) - point(clamp(c, lo, hi));
    vec3 w0 = point(clamp(c + ivec2(0, 1), lo, hi)) - point(clamp(c - ivec2(0, 1), lo, hi));
    vec3 w1 = point(clamp(c + ivec2(0, 2), lo, hi)) - point(clamp(c, lo, hi));
    vec3 right = normalize(mix(u0, u1, clamp(f.x, 0.0, 1.0)));
    vec3 down = normalize(mix(w0, w1, clamp(f.y, 0.0, 1.0)));
    vec3 out_of = normalize(cross(down, right));
    vec3 up = cross(out_of, right);
    float scale = u_size.x / max(u_threads.x, 1.0);
    if (!u_flat) world += out_of * p.z * scale;
    v_normal = u_flat ? out_of : right * n.x + up * n.y + out_of * n.z;
    v_color = a_color;
    v_shade = u_flat ? 1.0 : a_shade;
    v_twist = a_twist;
    v_uv = uv;
    v_at = world;
    gl_Position = u_camera * vec4(world, 1.0);
}
"#;

const FRAGMENT: &str = r#"
in vec3 v_color;
in vec3 v_normal;
in vec3 v_at;
in vec2 v_uv;
in float v_shade;
in float v_twist;
uniform vec3 u_eye;
uniform bool u_flat;
uniform sampler2D u_front;
uniform sampler2D u_back;
out vec4 f_color;

void main() {
    vec3 n = normalize(v_normal);
    vec3 eye = normalize(u_eye - v_at);
    vec3 base = v_color;
    if (u_flat) {
        bool front = dot(n, eye) > 0.0;
        base = pow(front ? texture(u_front, v_uv).rgb : texture(u_back, v_uv).rgb, vec3(2.2));
        if (!front) n = -n;
    } else {
        // Plies of the yarn.
        float ply = sin(6.2832 * (v_twist * 2.0));
        float near = 1.0 - smoothstep(0.1, 0.5, fwidth(v_twist * 2.0));
        base *= 1.0 + 0.10 * ply * near;
    }
    // Over the viewer's left shoulder, so both faces are well lit.
    vec3 ahead = normalize(u_eye);
    vec3 side = normalize(cross(vec3(0.0, 1.0, 0.0), ahead));
    vec3 key = normalize(ahead * 1.2 - side * 0.8 + vec3(0.0, 1.1, 0.0));
    float light = max(dot(n, key), 0.0);
    float sky = 0.5 + 0.5 * n.y;
    float facing = max(dot(n, eye), 0.0);
    vec3 c = base * v_shade * (0.26 + 0.14 * sky + 0.20 * facing + 0.72 * light);
    // Fuzz catches light at the rim.
    c += base * 0.10 * pow(1.0 - facing, 3.0);
    c += 0.035 * v_shade * pow(max(dot(n, normalize(key + eye)), 0.0), 18.0);
    f_color = vec4(pow(c, vec3(1.0 / 2.2)), 1.0);
}
"#;

const SHOW_VERTEX: &str = r#"
out vec2 v_uv;
void main() {
    v_uv = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    gl_Position = vec4(v_uv * 2.0 - 1.0, 0.0, 1.0);
}
"#;

const SHOW_FRAGMENT: &str = r#"
in vec2 v_uv;
uniform sampler2D u_image;
out vec4 f_color;
void main() { f_color = vec4(texture(u_image, v_uv).rgb, 1.0); }
"#;

type M4 = [f32; 16];

fn mul(a: &M4, b: &M4) -> M4 {
    std::array::from_fn(|i| {
        let (col, row) = (i / 4, i % 4);
        (0..4).map(|k| a[k * 4 + row] * b[col * 4 + k]).sum()
    })
}

/// Column-major camera matrix and where the eye is.
fn camera(f: &Frame, aspect: f32) -> (M4, [f32; 3]) {
    let (sy, cy) = f.yaw.sin_cos();
    let (sp, cp) = f.pitch.sin_cos();
    // Rows of the rotation: right, up, toward the eye.
    let back = [sy * cp, sp, cy * cp];
    let right = [cy, 0.0, -sy];
    let up = [-sy * sp, cp, -cy * sp];
    let d = f.distance;
    let view = [
        right[0], up[0], back[0], 0.0, right[1], up[1], back[1], 0.0, right[2], up[2], back[2],
        0.0, 0.0, 0.0, -d, 1.0,
    ];
    // Keep the cloth in view in tall windows too.
    let zoom = 1.0 / (0.36f32).tan() * aspect.min(1.0);
    let (near, far) = ((d - 2.5).max(0.02), d + 4.0);
    let mut lens = [0.0; 16];
    lens[0] = zoom / aspect;
    lens[5] = zoom;
    lens[10] = (far + near) / (near - far);
    lens[11] = -1.0;
    lens[14] = 2.0 * far * near / (near - far);
    (mul(&lens, &view), [back[0] * d, back[1] * d, back[2] * d])
}

unsafe fn program(gl: &glow::Context, sources: [&str; 2]) -> Result<glow::Program, String> {
    let header = if gl.version().is_embedded {
        "#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\n"
    } else {
        "#version 330 core\n"
    };
    unsafe {
        let program = gl.create_program()?;
        for (kind, source) in [glow::VERTEX_SHADER, glow::FRAGMENT_SHADER]
            .into_iter()
            .zip(sources)
        {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(shader, &format!("{header}{source}"));
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                return Err(gl.get_shader_info_log(shader));
            }
            gl.attach_shader(program, shader);
            gl.delete_shader(shader);
        }
        gl.link_program(program);
        match gl.get_program_link_status(program) {
            true => Ok(program),
            false => Err(gl.get_program_info_log(program)),
        }
    }
}

/// Vertices and indices as the bytes the graphics card reads.
fn bytes<T: Copy>(items: &[T]) -> &[u8] {
    // SAFETY: used only with `f32`, `u32` and `Vertex`, a `repr(C)` struct of
    // `f32`, none of which have padding.
    unsafe { std::slice::from_raw_parts(items.as_ptr().cast(), size_of_val(items)) }
}

impl Scene {
    /// Paints the frame. A graphics problem is kept in `error`, not repeated.
    pub fn paint(
        &mut self,
        f: &Frame,
        info: &eframe::egui::PaintCallbackInfo,
        painter: &egui_glow::Painter,
    ) {
        if self.error.is_some() {
            return;
        }
        let v = info.viewport_in_pixels();
        if v.width_px <= 0 || v.height_px <= 0 {
            return;
        }
        let gl = painter.gl();
        // SAFETY: the context is current while egui paints, and every object
        // used belongs to it.
        unsafe {
            if let Err(e) = self.draw(gl, f, (v.width_px, v.height_px)) {
                self.error = Some(e);
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, painter.intermediate_fbo());
            gl.disable(glow::DEPTH_TEST);
            gl.depth_mask(false);
            gl.viewport(v.left_px, v.from_bottom_px, v.width_px, v.height_px);
            let c = info.clip_rect_in_pixels();
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(c.left_px, c.from_bottom_px, c.width_px, c.height_px);
            if let (Some(t), Some([_, show]), None) = (&self.target, self.programs, &self.error) {
                gl.use_program(Some(show));
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D, Some(t.texture));
                gl.uniform_1_i32(gl.get_uniform_location(show, "u_image").as_ref(), 0);
                gl.disable(glow::BLEND);
                gl.bind_vertex_array(self.blank);
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
                gl.enable(glow::BLEND);
            }
            gl.bind_vertex_array(None);
        }
    }

    unsafe fn draw(
        &mut self,
        gl: &glow::Context,
        f: &Frame,
        size: (i32, i32),
    ) -> Result<(), String> {
        unsafe {
            if self.programs.is_none() {
                self.programs = Some([
                    program(gl, [VERTEX, FRAGMENT])?,
                    program(gl, [SHOW_VERTEX, SHOW_FRAGMENT])?,
                ]);
                self.blank = Some(gl.create_vertex_array()?);
                self.sheet = Some(gl.create_texture()?);
            }
            if self.target.as_ref().is_none_or(|t| t.size != size) {
                self.drop_target(gl);
                self.target = Some(target(gl, size)?);
            }
            if self.version != Some(f.version) {
                self.load(gl, f)?;
                self.version = Some(f.version);
            }
            let (Some([cloth, _]), Some(t), Some(shape)) =
                (self.programs, &self.target, &self.shape)
            else {
                return Ok(());
            };

            let data: Vec<f32> = f
                .sheet
                .iter()
                .flat_map(|p| [p[0], p[1], p[2], 1.0])
                .collect();
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, self.sheet);
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA32F as i32,
                f.grid.0 as i32,
                f.grid.1 as i32,
                0,
                glow::RGBA,
                glow::FLOAT,
                glow::PixelUnpackData::Slice(Some(bytes(&data))),
            );
            for p in [glow::TEXTURE_MIN_FILTER, glow::TEXTURE_MAG_FILTER] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, p, glow::NEAREST as i32);
            }

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(t.draw));
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::BLEND);
            gl.disable(glow::CULL_FACE);
            gl.viewport(0, 0, size.0, size.1);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LESS);
            gl.depth_mask(true);
            gl.color_mask(true, true, true, true);
            let b = f.background;
            gl.clear_color(b[0], b[1], b[2], 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);

            gl.use_program(Some(cloth));
            let at = |name: &str| gl.get_uniform_location(cloth, name);
            let (matrix, eye) = camera(f, size.0 as f32 / size.1 as f32);
            let (flat, threads) = match &f.cloth {
                Cloth::Yarn(m) => (0, m.size),
                Cloth::Picture(_) => (1, [1.0, 1.0]),
            };
            gl.uniform_matrix_4_f32_slice(at("u_camera").as_ref(), false, &matrix);
            gl.uniform_3_f32(at("u_eye").as_ref(), eye[0], eye[1], eye[2]);
            gl.uniform_2_f32(at("u_threads").as_ref(), threads[0], threads[1]);
            gl.uniform_2_f32(at("u_size").as_ref(), f.size[0], f.size[1]);
            gl.uniform_1_f32(at("u_wash").as_ref(), f.wash);
            gl.uniform_1_i32(at("u_flat").as_ref(), flat);
            gl.uniform_1_i32(at("u_sheet").as_ref(), 0);
            for (i, name) in ["u_front", "u_back"].into_iter().enumerate() {
                gl.uniform_1_i32(at(name).as_ref(), i as i32 + 1);
                gl.active_texture(glow::TEXTURE1 + i as u32);
                gl.bind_texture(glow::TEXTURE_2D, self.faces.get(i).copied());
            }
            gl.bind_vertex_array(Some(shape.array));
            gl.draw_elements(glow::TRIANGLES, shape.count, glow::UNSIGNED_INT, 0);
            gl.bind_vertex_array(None);
            gl.active_texture(glow::TEXTURE0);

            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(t.draw));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(t.show));
            let (w, h) = size;
            gl.blit_framebuffer(
                0,
                0,
                w,
                h,
                0,
                0,
                w,
                h,
                glow::COLOR_BUFFER_BIT,
                glow::NEAREST,
            );
            Ok(())
        }
    }

    unsafe fn drop_target(&mut self, gl: &glow::Context) {
        if let Some(t) = self.target.take() {
            unsafe {
                gl.delete_framebuffer(t.draw);
                gl.delete_framebuffer(t.show);
                gl.delete_texture(t.texture);
                t.draw_parts
                    .into_iter()
                    .for_each(|p| gl.delete_renderbuffer(p));
            }
        }
    }

    unsafe fn load(&mut self, gl: &glow::Context, f: &Frame) -> Result<(), String> {
        unsafe {
            if let Some(s) = self.shape.take() {
                gl.delete_vertex_array(s.array);
                s.buffers.into_iter().for_each(|b| gl.delete_buffer(b));
            }
            self.faces.drain(..).for_each(|t| gl.delete_texture(t));
            match &f.cloth {
                Cloth::Yarn(m) => self.shape = Some(shape(gl, &m.vertices, &m.indices)?),
                Cloth::Picture(p) => {
                    let (vertices, indices) = plane(160);
                    self.shape = Some(shape(gl, &vertices, &indices)?);
                    for face in &p.faces {
                        self.faces.push(texture(gl, p.width, p.height, face)?);
                    }
                }
            }
            Ok(())
        }
    }
}

/// A grid from 0 to 1 both ways, carried in the `loom` field.
fn plane(n: usize) -> (Vec<Vertex>, Vec<u32>) {
    let at = |i: usize| i as f32 / n as f32;
    let vertices = (0..(n + 1) * (n + 1))
        .map(|k| Vertex {
            loom: [at(k % (n + 1)), at(k / (n + 1)), 0.0],
            loom_normal: [0.0, 0.0, 1.0],
            washed: [0.0; 3],
            washed_normal: [0.0, 0.0, 1.0],
            color: [1.0; 3],
            shade: 1.0,
            twist: 0.0,
        })
        .collect();
    let row = n as u32 + 1;
    let indices = (0..n as u32 * n as u32)
        .flat_map(|q| {
            let k = q / n as u32 * row + q % n as u32;
            [k, k + 1, k + row, k + 1, k + row + 1, k + row]
        })
        .collect();
    (vertices, indices)
}

unsafe fn shape(gl: &glow::Context, v: &[Vertex], i: &[u32]) -> Result<Shape, String> {
    unsafe {
        let array = gl.create_vertex_array()?;
        let buffers = [gl.create_buffer()?, gl.create_buffer()?];
        gl.bind_vertex_array(Some(array));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffers[0]));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(v), glow::STATIC_DRAW);
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(buffers[1]));
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, bytes(i), glow::STATIC_DRAW);
        let mut offset = 0;
        for (slot, n) in [3, 3, 3, 3, 3, 1, 1].into_iter().enumerate() {
            gl.enable_vertex_attrib_array(slot as u32);
            let stride = size_of::<Vertex>() as i32;
            gl.vertex_attrib_pointer_f32(slot as u32, n, glow::FLOAT, false, stride, offset);
            offset += n * 4;
        }
        gl.bind_vertex_array(None);
        Ok(Shape {
            array,
            buffers,
            count: i.len() as i32,
        })
    }
}

unsafe fn texture(
    gl: &glow::Context,
    width: usize,
    height: usize,
    rgb: &[u8],
) -> Result<glow::Texture, String> {
    unsafe {
        let t = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGB8 as i32,
            width as i32,
            height as i32,
            0,
            glow::RGB,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(rgb)),
        );
        gl.generate_mipmap(glow::TEXTURE_2D);
        for (p, v) in [
            (glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR),
            (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
            (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, p, v as i32);
        }
        Ok(t)
    }
}

/// A smoothed picture with depth, independent of what the window offers.
unsafe fn target(gl: &glow::Context, size: (i32, i32)) -> Result<Target, String> {
    unsafe {
        let samples = gl.get_parameter_i32(glow::MAX_SAMPLES).clamp(0, 4);
        let draw = gl.create_framebuffer()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(draw));
        let draw_parts = [gl.create_renderbuffer()?, gl.create_renderbuffer()?];
        for (part, format, slot) in [
            (draw_parts[0], glow::RGBA8, glow::COLOR_ATTACHMENT0),
            (
                draw_parts[1],
                glow::DEPTH_COMPONENT24,
                glow::DEPTH_ATTACHMENT,
            ),
        ] {
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(part));
            gl.renderbuffer_storage_multisample(
                glow::RENDERBUFFER,
                samples,
                format,
                size.0,
                size.1,
            );
            gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, slot, glow::RENDERBUFFER, Some(part));
        }
        let ok = gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
        let show = gl.create_framebuffer()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(show));
        let texture = gl.create_texture()?;
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA8 as i32,
            size.0,
            size.1,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(None),
        );
        for p in [glow::TEXTURE_MIN_FILTER, glow::TEXTURE_MAG_FILTER] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, p, glow::NEAREST as i32);
        }
        gl.framebuffer_texture_2d(
            glow::FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(texture),
            0,
        );
        let ok = ok && gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
        let t = Target {
            size,
            draw,
            draw_parts,
            show,
            texture,
        };
        ok.then_some(t)
            .ok_or_else(|| "This computer's graphics cannot draw the 3D view.".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vertices_have_no_padding() {
        assert_eq!(size_of::<Vertex>(), 17 * 4);
    }
}
