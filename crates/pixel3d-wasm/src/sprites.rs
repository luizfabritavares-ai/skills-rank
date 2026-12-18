use std::f32::consts::TAU;

pub struct SpriteBuffers {
    pub positions: Vec<f32>,
    pub groups: Vec<f32>,
}

pub struct Palette {
    pub near: [f32; 3],
    pub far: [f32; 3],
}

/// PRNG determinístico Mulberry32 igual ao da A Inferência para nuvem e partículas consistentes.
pub struct Rng {
    state: u32,
}

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self {
            state: if seed == 0 { 1 } else { seed },
        }
    }

    pub fn next_f32(&mut self) -> f32 {
        self.state = self.state.wrapping_add(0x6D2B_79F5);
        let mut t = (self.state ^ (self.state >> 15)).wrapping_mul(1 | self.state);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t));
        ((t ^ (t >> 14)) as f32) / 4_294_967_296.0
    }
}

pub fn sprite_id(name: &str) -> f32 {
    match name {
        "clawd" => 0.0,
        "trophy" => 1.0,
        "clapper" => 2.0,
        "terminal" => 3.0,
        "plug" => 4.0,
        "rocket" => 5.0,
        "megaphone" => 6.0,
        _ => 7.0,
    }
}

pub fn palette_for(name: &str) -> Palette {
    match name {
        // Coral Anthropic clássico (#D97757)
        "clawd" => Palette {
            near: [0.96, 0.72, 0.62],
            far: [0.85, 0.46, 0.34],
        },
        // Ouro Troféu (#F5B942)
        "trophy" => Palette {
            near: [1.00, 0.92, 0.68],
            far: [0.96, 0.70, 0.22],
        },
        // Laranja/Âmbar Vídeo (#FF7A59)
        "clapper" => Palette {
            near: [1.00, 0.78, 0.62],
            far: [0.98, 0.44, 0.30],
        },
        // Ciano Terminal (#38BDF8)
        "terminal" => Palette {
            near: [0.74, 0.95, 1.00],
            far: [0.22, 0.74, 0.97],
        },
        // Violeta Plugins/MCP (#A78BFA)
        "plug" => Palette {
            near: [0.90, 0.84, 1.00],
            far: [0.65, 0.54, 0.98],
        },
        // Esmeralda Negócio/Founder (#34D399)
        "rocket" => Palette {
            near: [0.70, 0.98, 0.86],
            far: [0.20, 0.82, 0.60],
        },
        // Rosa Marketing (#F472B6)
        "megaphone" => Palette {
            near: [0.99, 0.82, 0.92],
            far: [0.95, 0.45, 0.71],
        },
        // Starburst Anthropic + Azul
        _ => Palette {
            near: [0.96, 0.82, 0.76],
            far: [0.58, 0.71, 1.00],
        },
    }
}

fn voxelize_grid(
    grid: &[&str],
    n: usize,
    seed: u32,
    y_aspect: f32,
    depth_core: f32,
    depth_acc: f32,
    dust_chance: f32,
) -> SpriteBuffers {
    let rows = grid.len() as f32;
    let cols = grid.iter().map(|l| l.chars().count()).max().unwrap_or(1) as f32;
    let mut cells: Vec<(f32, f32, u8)> = Vec::new();

    for (y, line) in grid.iter().enumerate() {
        for (x, ch) in line.chars().enumerate() {
            if ch != '.' && ch != ' ' {
                let grp = match ch {
                    '#' => 0,
                    'A' => 1,
                    'B' => 2,
                    'L' => 3,
                    'R' => 4,
                    'e' => 5,
                    'S' => 6,
                    _ => 0,
                };
                cells.push((x as f32, y as f32, grp));
            }
        }
    }

    let mut rng = Rng::new(seed);
    let mut positions = vec![0.0; n * 3];
    let mut groups = vec![0.0; n];

    if cells.is_empty() {
        return SpriteBuffers { positions, groups };
    }

    let scale = 2.3 / cols.max(rows * y_aspect);
    let m = cells.len();

    for i in 0..n {
        let q = (rng.next_f32() * (m as f32)) as usize % m;
        let (cx, cy, c) = cells[q];
        let j = i * 3;
        positions[j] = (cx + rng.next_f32() - cols * 0.5) * scale;
        positions[j + 1] = (rows * 0.5 - cy - rng.next_f32()) * y_aspect * scale;
        let dz = if c > 0 && c < 5 { depth_acc } else { depth_core };
        positions[j + 2] = (rng.next_f32() - 0.5) * dz;

        groups[i] = if c == 0 && rng.next_f32() < dust_chance {
            6.0
        } else {
            c as f32
        };
    }

    SpriteBuffers { positions, groups }
}

pub fn build_sprite(name: &str, n: usize, seed: u32) -> SpriteBuffers {
    match name {
        // Mascote oficial do Claude Code (células 1x2 estilo terminal da A Inferência)
        "clawd" => {
            const GRID: &[&str] = &[
                "...############...",
                "...##e######e##...",
                ".LL############RR.",
                "...############...",
                "....A.B....A.B....",
            ];
            voxelize_grid(GRID, n, seed, 2.0, 0.26, 0.18, 0.13)
        }
        // Troféu Pixel Art 3D (#1 Top Ranking)
        "trophy" => {
            const GRID: &[&str] = &[
                "...############...",
                ".LL############RR.",
                ".L.############.R.",
                ".LL############RR.",
                "...############...",
                "....##########....",
                ".....########.....",
                ".......####.......",
                ".......####.......",
                ".....########.....",
                "....##########....",
            ];
            voxelize_grid(GRID, n, seed, 1.05, 0.28, 0.20, 0.14)
        }
        // Claquete Pixel Art 3D (Vídeo & Motion)
        "clapper" => {
            const GRID: &[&str] = &[
                "..LLL..LLL..LLL...",
                ".LLLLLLLLLLLLLLL..",
                "..................",
                ".###############..",
                ".#..#########..#..",
                ".#..#########..#..",
                ".###############..",
                ".###############..",
                ".###############..",
                ".###############..",
            ];
            voxelize_grid(GRID, n, seed, 1.05, 0.26, 0.22, 0.10)
        }
        // Terminal `>_` Pixel Art 3D (Código & UI)
        "terminal" => {
            const GRID: &[&str] = &[
                ".################.",
                ".#..............#.",
                ".#..##..........#.",
                ".#...##.........#.",
                ".#....##........#.",
                ".#...##.........#.",
                ".#..##...eeeee..#.",
                ".#..............#.",
                ".################.",
            ];
            voxelize_grid(GRID, n, seed, 1.15, 0.24, 0.22, 0.10)
        }
        // Conector / Chip MCP Pixel Art 3D (Plugins & MCP)
        "plug" => {
            const GRID: &[&str] = &[
                ".....##....##.....",
                ".....##....##.....",
                ".....##....##.....",
                "...############...",
                "...##LLLLLLLL##...",
                "...##LLLLLLLL##...",
                "...############...",
                "....##########....",
                ".....########.....",
                ".......####.......",
                ".......####.......",
                ".......####.......",
            ];
            voxelize_grid(GRID, n, seed, 1.0, 0.26, 0.22, 0.12)
        }
        // Foguete Pixel Art 3D (Negócio & Founder)
        "rocket" => {
            const GRID: &[&str] = &[
                ".......####.......",
                "......######......",
                ".....########.....",
                ".....###ee###.....",
                ".....###ee###.....",
                ".....########.....",
                "...############...",
                "..LL##########RR..",
                ".LL..########..RR.",
                "......##..##......",
                ".....SSSSSSSS.....",
            ];
            voxelize_grid(GRID, n, seed, 1.05, 0.28, 0.20, 0.10)
        }
        // Megafone Pixel Art 3D (Marketing & Copy)
        "megaphone" => {
            const GRID: &[&str] = &[
                "..........##...L..",
                "........####....L.",
                "......######..L..L",
                "..##########..L..L",
                ".###########..L..L",
                "..##########..L..L",
                "....########....L.",
                "....##....##...L..",
                "....##............",
                "....##............",
            ];
            voxelize_grid(GRID, n, seed, 1.05, 0.26, 0.20, 0.10)
        }
        // Estrela / Spark Pixel Art da Anthropic (Final / Metodologia)
        _ => {
            const GRID: &[&str] = &[
                ".......##.......",
                ".......##.......",
                "..LL...##...RR..",
                "...LL..##..RR...",
                "....LL####RR....",
                ".##############.",
                ".##############.",
                "....LL####RR....",
                "...LL..##..RR...",
                "..LL...##...RR..",
                ".......##.......",
                ".......##.......",
            ];
            voxelize_grid(GRID, n, seed, 1.05, 0.30, 0.24, 0.16)
        }
    }
}

pub fn build_sphere_cloud(n: usize, seed: u32, min_r: f32, max_r: f32) -> Vec<f32> {
    let mut rng = Rng::new(seed);
    let mut p = vec![0.0; n * 3];
    for i in 0..n {
        let u = rng.next_f32() * 2.0 - 1.0;
        let a = rng.next_f32() * TAU;
        let s = (1.0 - u * u).max(0.0).sqrt();
        let r = min_r + rng.next_f32() * (max_r - min_r);
        let j = i * 3;
        p[j] = r * s * a.cos();
        p[j + 1] = r * u;
        p[j + 2] = r * s * a.sin();
    }
    p
}
