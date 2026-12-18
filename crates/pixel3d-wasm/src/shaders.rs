pub const VERTEX_SHADER: &str = r#"
attribute vec3 a, b;
attribute float r, g;

uniform float k, t, rot, tl, m, ps, al, sprite_id, anim_mix;
uniform vec2 c, res;

varying float vd, va;

void main() {
  float q = clamp((k - r * 0.35) / 0.65, 0.0, 1.0);
  q = q * q * (3.0 - 2.0 * q);

  vec3 p = mix(a, b, q)
    + sin(q * 3.14159) * 0.38 * vec3(sin(r * 40.0 + t * 0.7), cos(r * 23.0 + t * 0.5), sin(r * 17.0 - t * 0.6))
    + 0.012 * vec3(sin(t * 1.3 + r * 90.0), cos(t * 1.1 + r * 70.0), sin(t * 0.9 + r * 50.0));

  float w = anim_mix;
  float v = 1.0;

  if (w > 0.01) {
    vec3 o = vec3(0.0);
    // sprite_id: 0=clawd, 1=trophy, 2=clapper, 3=terminal, 4=plug, 5=rocket, 6=megaphone, 7=starburst
    if (sprite_id < 0.5) {
      // clawd: anda no lugar, acena braço esq, pisca olho (g=5), poeira sobe (g=6)
      float pa = sin(t * 4.8);
      float f = fract(t * 0.18 + r * 7.0);
      o = vec3(0.0, 0.03 * sin(t * 2.4), 0.0);
      if (g < 0.5) {
      } else if (g < 1.5) {
        o.y += 0.07 * max(0.0, pa);
      } else if (g < 2.5) {
        o.y += 0.07 * max(0.0, -pa);
      } else if (g < 3.5) {
        o.y += pow(max(0.0, sin(t * 0.8)), 6.0) * (0.10 + 0.07 * sin(t * 14.0));
      } else if (g < 4.5) {
        o.y += 0.03 * sin(t * 2.4 + 1.5);
      } else if (g < 5.5) {
        v = step(0.93, fract(t * 0.27 + 0.5));
      } else {
        o += f * vec3(sin(r * 91.0) * 0.5, 0.5 + 0.8 * fract(r * 13.0), cos(r * 57.0) * 0.4);
        v = (1.0 - f) * min(1.0, f * 10.0);
      }
      v = mix(1.0, 1.65 * v * (0.78 + 0.22 * sin(t * 2.7 + r * 60.0)), w);
    } else if (sprite_id < 1.5) {
      // trophy: flutuação dourada + faíscas subindo (g=6)
      o.y += 0.04 * sin(t * 2.0);
      if (g > 5.5) {
        float f = fract(t * 0.24 + r * 9.0);
        o += f * vec3(sin(r * 67.0) * 0.55, 0.65 + 0.6 * fract(r * 19.0), cos(r * 43.0) * 0.35);
        v = (1.0 - f) * min(1.0, f * 8.0) * 1.8;
      }
    } else if (sprite_id < 2.5) {
      // clapper: barra superior (g=3) bate periodicamente
      if (g > 2.5 && g < 3.5) {
        float snap = pow(max(0.0, sin(t * 1.4)), 10.0);
        o.y += 0.14 * snap;
        o.x -= 0.05 * snap;
      } else if (g > 5.5) {
        float f = fract(t * 0.22 + r * 5.0);
        o += f * vec3(sin(r * 41.0) * 0.4, 0.45 + 0.5 * fract(r * 11.0), 0.0);
        v = (1.0 - f) * min(1.0, f * 8.0);
      }
    } else if (sprite_id < 3.5) {
      // terminal: cursor (g=5) pisca firme
      if (g > 4.5 && g < 5.5) {
        v = 0.25 + 1.25 * step(0.45, fract(t * 1.1));
      } else if (g > 5.5) {
        float f = fract(t * 0.25 + r * 11.0);
        o += f * vec3(0.4 * sin(r * 73.0), 0.45 * fract(r * 17.0), 0.3 * cos(r * 31.0));
        v = (1.0 - f) * min(1.0, f * 8.0);
      }
    } else if (sprite_id < 4.5) {
      // plug: núcleo e pinos pulsam energia
      if (g > 2.5 && g < 3.5) {
        v = 0.9 + 0.7 * sin(t * 3.8 + r * 6.0);
      } else if (g > 5.5) {
        float f = fract(t * 0.3 + r * 7.0);
        o += f * vec3(sin(r * 53.0) * 0.5, cos(r * 37.0) * 0.5, sin(r * 19.0) * 0.3);
        v = (1.0 - f) * min(1.0, f * 9.0);
      }
    } else if (sprite_id < 5.5) {
      // rocket: vibra suave + chama desce (g=6)
      o.y += 0.04 * sin(t * 3.2);
      if (g > 5.5) {
        float f = fract(t * 0.42 + r * 13.0);
        o += f * vec3(sin(r * 83.0) * 0.22, -0.85 - 0.6 * fract(r * 7.0), cos(r * 29.0) * 0.22);
        v = (1.0 - f) * min(1.0, f * 9.0) * 1.7;
      }
    } else if (sprite_id < 6.5) {
      // megaphone: ondas sonoras (g=3) pulsam pra direita
      if (g > 2.5 && g < 3.5) {
        float wave = fract(t * 0.8 + r * 0.5);
        o.x += wave * 0.22;
        v = 0.7 + 0.9 * (1.0 - wave);
      } else if (g > 5.5) {
        float f = fract(t * 0.26 + r * 9.0);
        o += f * vec3(0.75 * fract(r * 11.0), sin(r * 47.0) * 0.45, 0.2 * cos(r * 31.0));
        v = (1.0 - f) * min(1.0, f * 8.0);
      }
    } else {
      // starburst: respira e brilha
      float pulse = 1.0 + 0.07 * sin(t * 2.2 + r * 3.0);
      o += (pulse - 1.0) * p;
      if (g > 5.5) {
        float f = fract(t * 0.22 + r * 11.0);
        o += f * normalize(p + vec3(0.001)) * 0.55;
        v = (1.0 - f) * min(1.0, f * 8.0) * 1.5;
      }
    }
    p += o * w;
  }

  float ca = cos(rot), sa = sin(rot), ct = cos(tl), st = sin(tl);
  p = vec3(p.x * ca + p.z * sa, p.y, p.z * ca - p.x * sa);
  p = vec3(p.x, p.y * ct - p.z * st, p.y * st + p.z * ct);

  float s = 5.0 / max(5.0 + p.z, 0.6);
  vec2 px = c + vec2(p.x, -p.y) * s * m;
  gl_Position = vec4(px.x / res.x * 2.0 - 1.0, 1.0 - px.y / res.y * 2.0, 0.0, 1.0);
  gl_PointSize = ps * s * (0.62 + 0.85 * fract(r * 7.31));
  vd = clamp((p.z + 1.4) / 2.8, 0.0, 1.0);
  va = al * clamp(1.15 - vd, 0.12, 1.0) * v;
}
"#;

pub const FRAGMENT_SHADER: &str = r#"
precision mediump float;
varying float vd, va;
uniform vec3 cn, cf;

void main() {
  // Estética voxel/pixel-stardust: mistura brilho circular suave com núcleo nítido quadrado
  vec2 d = gl_PointCoord - 0.5;
  float r2 = dot(d, d) * 4.0;
  float box = max(abs(d.x), abs(d.y)) * 2.0;
  if (r2 > 1.0 && box > 0.92) discard;
  float core = smoothstep(0.68, 0.2, box) * 0.72;
  float halo = exp(-r2 * 5.2) * 0.45;
  float g = core + halo;
  gl_FragColor = vec4(mix(cn, cf, vd) * g * va, 1.0);
}
"#;
