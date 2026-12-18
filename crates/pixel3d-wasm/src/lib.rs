use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::TAU;
use wasm_bindgen::prelude::*;
use web_sys::{
    HtmlCanvasElement, WebGlBuffer, WebGlProgram, WebGlRenderingContext as GL, WebGlShader,
    WebGlUniformLocation,
};

mod shaders;
mod sprites;

use shaders::{FRAGMENT_SHADER, VERTEX_SHADER};
use sprites::{build_sphere_cloud, build_sprite, palette_for, sprite_id, Palette, Rng, SpriteBuffers};

struct Layer {
    n: i32,
    a: Vec<f32>,
    b: Vec<f32>,
    r: Vec<f32>,
    g: Vec<f32>,
    t0: f64,
    dur: f64,
    ba: WebGlBuffer,
    bb: WebGlBuffer,
    br: WebGlBuffer,
    bg: WebGlBuffer,
}

impl Layer {
    fn k_now(&self, tm: f64) -> f32 {
        if self.dur <= 0.0 {
            1.0
        } else {
            (((tm - self.t0) / self.dur) as f32).clamp(0.0, 1.0)
        }
    }
}

struct Uniforms {
    k: WebGlUniformLocation,
    t: WebGlUniformLocation,
    rot: WebGlUniformLocation,
    tl: WebGlUniformLocation,
    m: WebGlUniformLocation,
    ps: WebGlUniformLocation,
    al: WebGlUniformLocation,
    sprite_id: WebGlUniformLocation,
    anim_mix: WebGlUniformLocation,
    c: WebGlUniformLocation,
    res: WebGlUniformLocation,
    cn: WebGlUniformLocation,
    cf: WebGlUniformLocation,
}

struct Attribs {
    a: u32,
    b: u32,
    r: u32,
    g: u32,
}

#[wasm_bindgen]
pub struct PixelStage {
    gl: GL,
    _program: WebGlProgram,
    u: Uniforms,
    at: Attribs,
    main_layer: Layer,
    stars_layer: Layer,
    np: usize,
    is_small: bool,
    w: f32,
    h: f32,
    dpr: f32,
    pt_x: f32,
    pt_y: f32,
    px: f32,
    py: f32,
    scroll_y: f32,
    y_ant: f32,
    t_ant: f32,
    giro: f32,
    cor_n: [f32; 3],
    cor_f: [f32; 3],
    alvo_cor: Palette,
    sprite_atual: String,
    reduced_motion: bool,
    cache: RefCell<HashMap<String, SpriteBuffers>>,
}

fn compile_shader(gl: &GL, kind: u32, src: &str) -> Result<WebGlShader, JsValue> {
    let shader = gl
        .create_shader(kind)
        .ok_or_else(|| JsValue::from_str("Falha ao criar shader"))?;
    gl.shader_source(&shader, src);
    gl.compile_shader(&shader);
    if gl
        .get_shader_parameter(&shader, GL::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(shader)
    } else {
        let log = gl.get_shader_info_log(&shader).unwrap_or_default();
        Err(JsValue::from_str(&format!("Erro de shader: {log}")))
    }
}

fn upload_f32(gl: &GL, buf: &WebGlBuffer, data: &[f32]) {
    gl.bind_buffer(GL::ARRAY_BUFFER, Some(buf));
    unsafe {
        let view = js_sys::Float32Array::view(data);
        gl.buffer_data_with_array_buffer_view(GL::ARRAY_BUFFER, &view, GL::DYNAMIC_DRAW);
    }
}

fn create_layer(
    gl: &GL,
    n: usize,
    a: Vec<f32>,
    b: Vec<f32>,
    g: Vec<f32>,
    dur: f64,
    now_ms: f64,
) -> Result<Layer, JsValue> {
    let ba = gl.create_buffer().ok_or_else(|| JsValue::from_str("buf a"))?;
    let bb = gl.create_buffer().ok_or_else(|| JsValue::from_str("buf b"))?;
    let br = gl.create_buffer().ok_or_else(|| JsValue::from_str("buf r"))?;
    let bg = gl.create_buffer().ok_or_else(|| JsValue::from_str("buf g"))?;

    let mut rng = Rng::new(99);
    let mut r = vec![0.0; n];
    for val in &mut r {
        *val = rng.next_f32();
    }

    upload_f32(gl, &ba, &a);
    upload_f32(gl, &bb, &b);
    upload_f32(gl, &br, &r);
    upload_f32(gl, &bg, &g);

    Ok(Layer {
        n: n as i32,
        a,
        b,
        r,
        g,
        t0: now_ms,
        dur,
        ba,
        bb,
        br,
        bg,
    })
}

fn loc(gl: &GL, p: &WebGlProgram, name: &str) -> Result<WebGlUniformLocation, JsValue> {
    gl.get_uniform_location(p, name)
        .ok_or_else(|| JsValue::from_str(&format!("Uniform '{name}' não encontrado")))
}

#[wasm_bindgen]
impl PixelStage {
    #[wasm_bindgen(constructor)]
    pub fn new(
        canvas: HtmlCanvasElement,
        is_small: bool,
        reduced_motion: bool,
        now_ms: f64,
    ) -> Result<PixelStage, JsValue> {
        let opts = js_sys::Object::new();
        js_sys::Reflect::set(&opts, &"alpha".into(), &false.into())?;
        js_sys::Reflect::set(&opts, &"antialias".into(), &false.into())?;
        js_sys::Reflect::set(&opts, &"depth".into(), &false.into())?;
        js_sys::Reflect::set(&opts, &"powerPreference".into(), &"high-performance".into())?;

        let ctx = canvas
            .get_context_with_context_options("webgl", &opts)?
            .ok_or_else(|| JsValue::from_str("WebGL indisponível"))?;
        let gl: GL = ctx.dyn_into()?;

        let vs = compile_shader(&gl, GL::VERTEX_SHADER, VERTEX_SHADER)?;
        let fs = compile_shader(&gl, GL::FRAGMENT_SHADER, FRAGMENT_SHADER)?;
        let program = gl
            .create_program()
            .ok_or_else(|| JsValue::from_str("Falha ao criar WebGlProgram"))?;
        gl.attach_shader(&program, &vs);
        gl.attach_shader(&program, &fs);
        gl.link_program(&program);

        if !gl
            .get_program_parameter(&program, GL::LINK_STATUS)
            .as_bool()
            .unwrap_or(false)
        {
            let log = gl.get_program_info_log(&program).unwrap_or_default();
            return Err(JsValue::from_str(&format!("Link shader falhou: {log}")));
        }

        gl.use_program(Some(&program));

        let u = Uniforms {
            k: loc(&gl, &program, "k")?,
            t: loc(&gl, &program, "t")?,
            rot: loc(&gl, &program, "rot")?,
            tl: loc(&gl, &program, "tl")?,
            m: loc(&gl, &program, "m")?,
            ps: loc(&gl, &program, "ps")?,
            al: loc(&gl, &program, "al")?,
            sprite_id: loc(&gl, &program, "sprite_id")?,
            anim_mix: loc(&gl, &program, "anim_mix")?,
            c: loc(&gl, &program, "c")?,
            res: loc(&gl, &program, "res")?,
            cn: loc(&gl, &program, "cn")?,
            cf: loc(&gl, &program, "cf")?,
        };

        let at = Attribs {
            a: gl.get_attrib_location(&program, "a") as u32,
            b: gl.get_attrib_location(&program, "b") as u32,
            r: gl.get_attrib_location(&program, "r") as u32,
            g: gl.get_attrib_location(&program, "g") as u32,
        };
        gl.enable_vertex_attrib_array(at.a);
        gl.enable_vertex_attrib_array(at.b);
        gl.enable_vertex_attrib_array(at.r);
        gl.enable_vertex_attrib_array(at.g);

        gl.enable(GL::BLEND);
        gl.blend_func(GL::ONE, GL::ONE);
        gl.clear_color(11.0 / 255.0, 12.0 / 255.0, 15.0 / 255.0, 1.0);

        let np = if is_small { 14_000 } else { 32_000 };
        let ns = if is_small { 900 } else { 1_800 };

        let cloud = build_sphere_cloud(np, 3, 2.6, 4.8);
        let initial = build_sprite("clawd", np, 7);
        let dur_init = if reduced_motion { 0.0 } else { 2200.0 };
        let main_layer = create_layer(
            &gl,
            np,
            cloud,
            initial.positions,
            initial.groups,
            dur_init,
            now_ms,
        )?;

        let stars_pos = build_sphere_cloud(ns, 11, 2.4, 4.0);
        let stars_layer = create_layer(
            &gl,
            ns,
            stars_pos.clone(),
            stars_pos,
            vec![0.0; ns],
            0.0,
            now_ms,
        )?;

        let pal = palette_for("clawd");
        Ok(Self {
            gl,
            _program: program,
            u,
            at,
            main_layer,
            stars_layer,
            np,
            is_small,
            w: 1.0,
            h: 1.0,
            dpr: 1.0,
            pt_x: 0.0,
            pt_y: 0.0,
            px: 0.0,
            py: 0.0,
            scroll_y: 0.0,
            y_ant: 0.0,
            t_ant: 0.0,
            giro: 0.0,
            cor_n: pal.near,
            cor_f: pal.far,
            alvo_cor: pal,
            sprite_atual: "clawd".to_string(),
            reduced_motion,
            cache: RefCell::new(HashMap::new()),
        })
    }

    pub fn resize(&mut self, width: f32, height: f32, dpr: f32) {
        self.w = width.max(1.0);
        self.h = height.max(1.0);
        self.dpr = dpr.clamp(1.0, 2.0);
    }

    pub fn set_pointer(&mut self, nx: f32, ny: f32) {
        self.pt_x = nx.clamp(-0.5, 0.5);
        self.pt_y = ny.clamp(-0.5, 0.5);
    }

    pub fn set_scroll(&mut self, y: f32) {
        self.scroll_y = y;
    }

    pub fn set_reduced_motion(&mut self, reduced: bool) {
        self.reduced_motion = reduced;
    }

    pub fn set_sprite(&mut self, name: &str, seed: u32, now_ms: f64) {
        if self.sprite_atual == name {
            return;
        }
        self.sprite_atual = name.to_string();
        self.alvo_cor = palette_for(name);

        let key = format!("{name}:{seed}");
        let mut cache = self.cache.borrow_mut();
        if !cache.contains_key(&key) {
            if cache.len() > 24 {
                cache.clear();
            }
            cache.insert(key.clone(), build_sprite(name, self.np, seed));
        }
        let target = cache.get(&key).expect("cached sprite");

        let k = self.main_layer.k_now(now_ms);
        let t = (now_ms / 1000.0) as f32;
        if k < 1.0 {
            for i in 0..self.np {
                let r = self.main_layer.r[i];
                let mut q = ((k - r * 0.35) / 0.65).clamp(0.0, 1.0);
                q = q * q * (3.0 - 2.0 * q);
                let s = (q * std::f32::consts::PI).sin() * 0.38;
                let j = i * 3;
                self.main_layer.a[j] +=
                    (self.main_layer.b[j] - self.main_layer.a[j]) * q + s * (r * 40.0 + t * 0.7).sin();
                self.main_layer.a[j + 1] +=
                    (self.main_layer.b[j + 1] - self.main_layer.a[j + 1]) * q + s * (r * 23.0 + t * 0.5).cos();
                self.main_layer.a[j + 2] +=
                    (self.main_layer.b[j + 2] - self.main_layer.a[j + 2]) * q + s * (r * 17.0 - t * 0.6).sin();
            }
        } else {
            self.main_layer.a.copy_from_slice(&self.main_layer.b);
        }

        self.main_layer.b.copy_from_slice(&target.positions);
        self.main_layer.g.copy_from_slice(&target.groups);
        self.main_layer.t0 = now_ms;
        self.main_layer.dur = if self.reduced_motion { 0.0 } else { 1800.0 };

        upload_f32(&self.gl, &self.main_layer.ba, &self.main_layer.a);
        upload_f32(&self.gl, &self.main_layer.bb, &self.main_layer.b);
        upload_f32(&self.gl, &self.main_layer.bg, &self.main_layer.g);
    }

    pub fn render(&mut self, now_ms: f64) {
        let t = (now_ms / 1000.0) as f32;
        let wide = self.w >= 900.0;
        self.px += (self.pt_x - self.px) * 0.05;
        self.py += (self.pt_y - self.py) * 0.05;

        let _dt = if self.t_ant > 0.0 {
            (t - self.t_ant).min(0.1)
        } else {
            0.0
        };
        let _dy = self.scroll_y - self.y_ant;
        self.t_ant = t;
        self.y_ant = self.scroll_y;

        // Sprites pixel art 3D balançam de frente (de lado viram risco fino)
        let base = (self.giro / TAU).round() * TAU;
        let target_giro = base + 0.38 * (t * 0.5).sin();
        self.giro += (target_giro - self.giro) * if self.reduced_motion { 1.0 } else { 0.045 };

        let f = if self.reduced_motion { 1.0 } else { 0.055 };
        for i in 0..3 {
            self.cor_n[i] += (self.alvo_cor.near[i] - self.cor_n[i]) * f;
            self.cor_f[i] += (self.alvo_cor.far[i] - self.cor_f[i]) * f;
        }

        let cx = if wide { self.w * 0.69 } else { self.w * 0.5 };
        let cy = if wide { self.h * 0.5 } else { self.h * 0.19 };
        let m = if wide {
            self.w.min(self.h) * 0.31
        } else {
            (self.w * 0.24).min(self.h * 0.115)
        };
        let rot = self.giro + self.px * 0.6;
        let tl = -0.26 + self.py * 0.35;

        let gl = &self.gl;
        gl.viewport(
            0,
            0,
            (self.w * self.dpr).round() as i32,
            (self.h * self.dpr).round() as i32,
        );
        gl.clear(GL::COLOR_BUFFER_BIT);

        gl.uniform2f(Some(&self.u.res), self.w * self.dpr, self.h * self.dpr);
        gl.uniform2f(Some(&self.u.c), cx * self.dpr, cy * self.dpr);
        gl.uniform1f(Some(&self.u.m), m * self.dpr);
        gl.uniform1f(Some(&self.u.t), t);
        gl.uniform1f(Some(&self.u.tl), tl);

        // 1) Starfield de fundo
        gl.uniform3f(Some(&self.u.cn), 0.96, 0.94, 0.90);
        gl.uniform3f(Some(&self.u.cf), 0.55, 0.68, 1.00);
        self.draw_layer(
            &self.stars_layer,
            (m * 0.022).max(3.0),
            0.48,
            t * 0.012 + self.scroll_y * 0.0002,
            7.0,
            0.0,
            now_ms,
        );

        // 2) Escultura Pixel Art 3D principal
        gl.uniform3f(Some(&self.u.cn), self.cor_n[0], self.cor_n[1], self.cor_n[2]);
        gl.uniform3f(Some(&self.u.cf), self.cor_f[0], self.cor_f[1], self.cor_f[2]);
        let sid = sprite_id(&self.sprite_atual);
        let ps = (m * 0.032).max(3.4);
        let al = if self.is_small { 0.36 } else { 0.27 };
        self.draw_layer(&self.main_layer, ps, al, rot, sid, 1.0, now_ms);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_layer(
        &self,
        l: &Layer,
        ps: f32,
        al: f32,
        rot: f32,
        sid: f32,
        anim_mix: f32,
        now_ms: f64,
    ) {
        let gl = &self.gl;
        gl.bind_buffer(GL::ARRAY_BUFFER, Some(&l.ba));
        gl.vertex_attrib_pointer_with_i32(self.at.a, 3, GL::FLOAT, false, 0, 0);
        gl.bind_buffer(GL::ARRAY_BUFFER, Some(&l.bb));
        gl.vertex_attrib_pointer_with_i32(self.at.b, 3, GL::FLOAT, false, 0, 0);
        gl.bind_buffer(GL::ARRAY_BUFFER, Some(&l.br));
        gl.vertex_attrib_pointer_with_i32(self.at.r, 1, GL::FLOAT, false, 0, 0);
        gl.bind_buffer(GL::ARRAY_BUFFER, Some(&l.bg));
        gl.vertex_attrib_pointer_with_i32(self.at.g, 1, GL::FLOAT, false, 0, 0);

        gl.uniform1f(Some(&self.u.sprite_id), sid);
        gl.uniform1f(Some(&self.u.anim_mix), anim_mix);
        gl.uniform1f(Some(&self.u.k), l.k_now(now_ms));
        gl.uniform1f(Some(&self.u.ps), ps * self.dpr);
        gl.uniform1f(Some(&self.u.al), al);
        gl.uniform1f(Some(&self.u.rot), rot);
        gl.draw_arrays(GL::POINTS, 0, l.n);
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct FilterableItem {
    rank: usize,
    id: String,
    name: String,
    kind: String,
    category: String,
    category_label: String,
    sprite: String,
    score: u8,
    tier: String,
    uso: u8,
    impacto: u8,
    maturidade: u8,
    tagline: String,
    bullets: Vec<String>,
    quando_usar: String,
    origem: String,
    publico: bool,
    comando: String,
}

#[derive(Debug, Deserialize)]
struct CatalogWrapper {
    items: Vec<FilterableItem>,
}

/// Filtra e busca itens do catálogo diretamente em Rust/WASM preservando o ranking.
#[wasm_bindgen]
pub fn filter_catalog(
    catalog_json: &str,
    query: &str,
    category: &str,
    tier: &str,
    kind: &str,
) -> String {
    let parsed: CatalogWrapper = match serde_json::from_str(catalog_json) {
        Ok(c) => c,
        Err(_) => return "[]".to_string(),
    };

    let q = query.trim().to_lowercase();
    let filtered: Vec<FilterableItem> = parsed
        .items
        .into_iter()
        .filter(|item| {
            if !category.is_empty() && category != "all" && item.category != category {
                return false;
            }
            if !tier.is_empty() && tier != "all" && item.tier != tier {
                return false;
            }
            if !kind.is_empty() && kind != "all" && item.kind != kind {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            item.name.to_lowercase().contains(&q)
                || item.id.to_lowercase().contains(&q)
                || item.tagline.to_lowercase().contains(&q)
                || item.category_label.to_lowercase().contains(&q)
                || item.quando_usar.to_lowercase().contains(&q)
        })
        .collect();

    serde_json::to_string(&filtered).unwrap_or_else(|_| "[]".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprites_have_expected_dimensions() {
        for name in [
            "clawd",
            "trophy",
            "clapper",
            "terminal",
            "plug",
            "rocket",
            "megaphone",
            "starburst",
        ] {
            let s = build_sprite(name, 1000, 7);
            assert_eq!(s.positions.len(), 3000);
            assert_eq!(s.groups.len(), 1000);
        }
    }

    #[test]
    fn filter_catalog_filters_by_query_and_tier() {
        let json = r#"{"items":[
            {"rank":1,"id":"hyperframes","name":"HyperFrames","kind":"skill","category":"video","category_label":"Vídeo & Motion","sprite":"trophy","score":98,"tier":"S","uso":99,"impacto":99,"maturidade":95,"tagline":"Render de vídeo HTML","bullets":[],"quando_usar":"Vídeos","origem":"Claude / Agents","publico":true,"comando":"npx hyperframes"},
            {"rank":2,"id":"caveman","name":"Caveman","kind":"skill","category":"agentes","category_label":"Agentes & Fluxo","sprite":"clawd","score":96,"tier":"S","uso":99,"impacto":95,"maturidade":92,"tagline":"Economia de tokens","bullets":[],"quando_usar":"Sempre","origem":"Claude / Agents","publico":true,"comando":"/caveman"}
        ]}"#;
        let out = filter_catalog(json, "hyper", "all", "S", "skill");
        assert!(out.contains("hyperframes"));
        assert!(!out.contains("caveman"));
    }
}
