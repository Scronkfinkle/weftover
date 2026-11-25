//! Draws cloth with OpenGL, inside a rectangle of the window.

use eframe::egui_glow;
use eframe::glow::{self, HasContext};
use std::sync::Arc;
use weftover_core::yarn::{Threads, Yarn};

/// A flat picture of the cloth to lay on the sheet.
pub struct Picture {
    pub width: usize,
    pub height: usize,
    /// Front then back, RGB.
    pub faces: [Vec<u8>; 2],
}

pub enum Cloth {
    Yarn(Arc<Threads>),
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
    pub yarn: Yarn,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    /// How far the view is slid, right and up.
    pub slide: [f32; 2],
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
    copies: i32,
}

#[derive(Default)]
pub struct Scene {
    programs: Option<[glow::Program; 2]>,
    sheet: Option<glow::Texture>,
    target: Option<Target>,
    shape: Option<Shape>,
    /// Both faces of a picture, or the places, sides and colors of threads.
    textures: Vec<glow::Texture>,
    blank: Option<glow::VertexArray>,
    version: Option<u64>,
    pub error: Option<String>,
}

const VERTEX: &str = r#"
layout(location = 0) in vec2 a_at;
uniform sampler2D u_sheet;
uniform highp sampler2D u_washed;
uniform sampler2D u_up;
uniform sampler2D u_colors;
// Ends and picks, or 1 and 1 for a picture.
uniform vec2 u_threads;
uniform vec2 u_yarn;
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

const int ROW = 2048;
ivec2 place(int k) { return ivec2(k % ROW, k / ROW); }

// Point `i` of a thread, with two loose ends past each edge, on the loom and
// after washing.
void along(bool warp, int thread, int i, int crossings, out vec3 loom, out vec3 washed) {
    int at = clamp(i - 2, 0, crossings - 1);
    int ends = int(u_threads.x);
    ivec2 e = warp ? ivec2(thread, at) : ivec2(at, thread);
    ivec2 k = place(e.y * ends + e.x);
    float side = texelFetch(u_up, k, 0).r > 0.5 ? 1.0 : -1.0;
    float lift = warp ? side * u_yarn.y * 0.5 : -side * u_yarn.x * 0.5;
    int cells = ends * int(u_threads.y);
    vec3 w = texelFetch(u_washed, place(e.y * ends + e.x + (warp ? 0 : cells)), 0).xyz;
    vec2 c = vec2(e) - (u_threads - 1.0) * 0.5;
    loom = vec3(c.x, -c.y, lift);
    washed = vec3(w.xy, lift + w.z);
    float past = i < 2 ? float(2 - i) : i > crossings + 1 ? -float(i - crossings - 1) : 0.0;
    vec2 outward = (warp ? vec2(0.0, 1.0) : vec2(-1.0, 0.0)) * past * 0.8;
    float fall = 1.0 - abs(past) / 3.0;
    loom = vec3(loom.xy + outward, loom.z * fall);
    washed = vec3(washed.xy + outward, washed.z * fall);
}

void curve(vec3 a, vec3 b, vec3 c, vec3 d, float t, out vec3 p, out vec3 slope) {
    vec3 m0 = (c - a) * 0.5, m1 = (d - b) * 0.5;
    float t2 = t * t, t3 = t2 * t;
    p = (2.0*t3 - 3.0*t2 + 1.0)*b + (t3 - 2.0*t2 + t)*m0 + (3.0*t2 - 2.0*t3)*c + (t3 - t2)*m1;
    slope = (6.0*t2 - 6.0*t)*(b - c) + (3.0*t2 - 4.0*t + 1.0)*m0 + (3.0*t2 - 2.0*t)*m1;
}

vec3 around(vec3 slope, float angle) {
    vec3 ahead = normalize(slope);
    vec3 side = normalize(cross(ahead, vec3(0.0, 0.0, 1.0)));
    return side * cos(angle) + cross(side, ahead) * sin(angle);
}

void main() {
    vec3 p = vec3(0.0), n = vec3(0.0, 0.0, 1.0);
    v_color = vec3(1.0);
    v_shade = 1.0;
    v_twist = 0.0;
    if (!u_flat) {
        int ends = int(u_threads.x), picks = int(u_threads.y);
        int first = ends * (picks + 3);
        bool warp = gl_InstanceID < first;
        int crossings = warp ? picks : ends;
        int id = warp ? gl_InstanceID : gl_InstanceID - first;
        int thread = id / (crossings + 3), i = id % (crossings + 3);
        vec3 l[4], w[4];
        for (int k = 0; k < 4; k++)
            along(warp, thread, clamp(i + k - 1, 0, crossings + 3), crossings, l[k], w[k]);
        vec3 p0, p1, s0, s1;
        curve(l[0], l[1], l[2], l[3], a_at.x, p0, s0);
        curve(w[0], w[1], w[2], w[3], a_at.x, p1, s1);
        float angle = a_at.y * 6.2831853;
        float radius = (warp ? u_yarn.x : u_yarn.y) * 0.5;
        vec3 n0 = around(s0, angle), n1 = around(s1, angle);
        p0 += n0 * radius;
        // Yarn plumps up in the wash.
        p1 += n1 * radius * 1.14;
        p = mix(p0, p1, u_wash);
        n = normalize(mix(n0, n1, u_wash));
        int color = warp ? thread : ends + thread;
        v_color = pow(texelFetch(u_colors, place(color), 0).rgb, vec3(2.2));
        // The middle of the cloth sees little light.
        v_shade = 0.45 + 0.55 * min(abs(p0.z) / (2.2 * radius), 1.0);
        v_twist = float(i) + a_at.x + a_at.y;
    }
    vec2 uv = u_flat ? a_at : vec2(0.5 + p.x / u_threads.x, 0.5 - p.y / u_threads.y);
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
        right[0],
        up[0],
        back[0],
        0.0,
        right[1],
        up[1],
        back[1],
        0.0,
        right[2],
        up[2],
        back[2],
        0.0,
        -f.slide[0],
        -f.slide[1],
        -d,
        1.0,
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
    (
        mul(&lens, &view),
        std::array::from_fn(|i| back[i] * d + right[i] * f.slide[0] + up[i] * f.slide[1]),
    )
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
    // SAFETY: used only with `f32`, `u32`, `u8` and arrays of them, which have
    // no padding.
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
                Cloth::Yarn(m) => (0, [m.ends as f32, m.picks as f32]),
                Cloth::Picture(_) => (1, [1.0, 1.0]),
            };
            gl.uniform_matrix_4_f32_slice(at("u_camera").as_ref(), false, &matrix);
            gl.uniform_3_f32(at("u_eye").as_ref(), eye[0], eye[1], eye[2]);
            gl.uniform_2_f32(at("u_threads").as_ref(), threads[0], threads[1]);
            gl.uniform_2_f32(at("u_size").as_ref(), f.size[0], f.size[1]);
            gl.uniform_2_f32(at("u_yarn").as_ref(), f.yarn.warp, f.yarn.weft);
            gl.uniform_1_f32(at("u_wash").as_ref(), f.wash);
            gl.uniform_1_i32(at("u_flat").as_ref(), flat);
            gl.uniform_1_i32(at("u_sheet").as_ref(), 0);
            // Units 1 and 2 hold a picture, 3 to 5 threads.
            let names = ["u_front", "u_back", "u_washed", "u_up", "u_colors"];
            let first = if flat == 1 { 0 } else { 2 };
            for (i, name) in names.into_iter().enumerate() {
                gl.uniform_1_i32(at(name).as_ref(), i as i32 + 1);
                gl.active_texture(glow::TEXTURE1 + i as u32);
                let t = i.checked_sub(first).and_then(|i| self.textures.get(i));
                gl.bind_texture(glow::TEXTURE_2D, t.copied());
            }
            gl.bind_vertex_array(Some(shape.array));
            gl.draw_elements_instanced(
                glow::TRIANGLES,
                shape.count,
                glow::UNSIGNED_INT,
                0,
                shape.copies,
            );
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
            self.textures.drain(..).for_each(|t| gl.delete_texture(t));
            match &f.cloth {
                Cloth::Yarn(t) => {
                    let pieces = t.ends * (t.picks + 3) + t.picks * (t.ends + 3);
                    let (parts, sides) = detail(pieces);
                    self.shape = Some(shape(gl, grid(parts, sides), pieces)?);
                    let colors = (glow::RGBA8, glow::RGBA, glow::UNSIGNED_BYTE);
                    let places = (glow::RGBA32F, glow::RGBA, glow::FLOAT);
                    let sides = (glow::R8, glow::RED, glow::UNSIGNED_BYTE);
                    self.textures.push(list(gl, &t.washed, places)?);
                    self.textures.push(list(gl, &t.up, sides)?);
                    self.textures.push(list(gl, &t.colors, colors)?);
                }
                Cloth::Picture(p) => {
                    self.shape = Some(shape(gl, grid(160, 160), 1)?);
                    for face in &p.faces {
                        self.textures.push(texture(gl, p.width, p.height, face)?);
                    }
                }
            }
            Ok(())
        }
    }
}

/// How finely to draw each piece of yarn, along and around it, so that the
/// whole stays quick to draw.
fn detail(pieces: usize) -> (usize, usize) {
    const VERTICES: usize = 3_200_000;
    [(3, 7), (2, 5), (1, 4)]
        .into_iter()
        .find(|(parts, sides)| pieces * (parts + 1) * (sides + 1) <= VERTICES)
        .unwrap_or((1, 3))
}

/// A grid from 0 to 1 both ways, as points and triangles.
fn grid(w: usize, h: usize) -> (Vec<[f32; 2]>, Vec<u32>) {
    let row = h + 1;
    let points = (0..(w + 1) * row)
        .map(|k| [(k / row) as f32 / w as f32, (k % row) as f32 / h as f32])
        .collect();
    let triangles = (0..w * h)
        .flat_map(|q| {
            let k = q / h * row + q % h;
            [k, k + 1, k + row, k + 1, k + row + 1, k + row].map(|i| i as u32)
        })
        .collect();
    (points, triangles)
}

unsafe fn shape(
    gl: &glow::Context,
    (points, triangles): (Vec<[f32; 2]>, Vec<u32>),
    copies: usize,
) -> Result<Shape, String> {
    unsafe {
        let array = gl.create_vertex_array()?;
        let buffers = [gl.create_buffer()?, gl.create_buffer()?];
        gl.bind_vertex_array(Some(array));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffers[0]));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&points), glow::STATIC_DRAW);
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(buffers[1]));
        gl.buffer_data_u8_slice(
            glow::ELEMENT_ARRAY_BUFFER,
            bytes(&triangles),
            glow::STATIC_DRAW,
        );
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 8, 0);
        gl.bind_vertex_array(None);
        Ok(Shape {
            array,
            buffers,
            count: triangles.len() as i32,
            copies: copies as i32,
        })
    }
}

/// A list the shader can look things up in, in rows of 2048.
unsafe fn list<T: Copy + Default>(
    gl: &glow::Context,
    items: &[T],
    (inside, format, kind): (u32, u32, u32),
) -> Result<glow::Texture, String> {
    const ROW: usize = 2048;
    let mut items = items.to_vec();
    items.resize(items.len().next_multiple_of(ROW), T::default());
    unsafe {
        let t = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            inside as i32,
            ROW as i32,
            (items.len() / ROW) as i32,
            0,
            format,
            kind,
            glow::PixelUnpackData::Slice(Some(bytes(&items))),
        );
        for p in [glow::TEXTURE_MIN_FILTER, glow::TEXTURE_MAG_FILTER] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, p, glow::NEAREST as i32);
        }
        Ok(t)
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
    fn small_cloth_is_fine_and_the_largest_stays_drawable() {
        assert_eq!(detail(2 * 96 * 99), (3, 7));
        let (parts, sides) = detail(2 * weftover_core::yarn::MAX_CROSSINGS);
        assert!((parts + 1) * (sides + 1) <= 8);
        let (points, triangles) = grid(3, 7);
        assert_eq!((points.len(), triangles.len()), (32, 126));
        assert!(triangles.iter().all(|i| (*i as usize) < points.len()));
    }
}
