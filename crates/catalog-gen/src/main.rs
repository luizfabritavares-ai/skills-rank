use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
struct RawCatalog {
    meta: CatalogMeta,
    items: Vec<RawItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CatalogMeta {
    titulo: String,
    subtitulo: String,
    repo: String,
    metodologia: String,
}

#[derive(Debug, Clone, Deserialize)]
struct RawItem {
    id: String,
    name: String,
    kind: String,
    category: String,
    #[serde(default)]
    sprite: Option<String>,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GeneratedCatalog {
    meta: CatalogMeta,
    stats: CatalogStats,
    categories: Vec<CategorySummary>,
    items: Vec<RankedItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CatalogStats {
    total: usize,
    tier_s: usize,
    tier_a: usize,
    tier_b: usize,
    skills: usize,
    plugins: usize,
    packs: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CategorySummary {
    id: String,
    label: String,
    sprite: String,
    count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RankedItem {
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

fn category_info(cat: &str) -> Result<(&'static str, &'static str), String> {
    match cat {
        "video" => Ok(("Vídeo & Motion", "clapper")),
        "agentes" => Ok(("Agentes & Fluxo", "clawd")),
        "dev" => Ok(("Código & UI", "terminal")),
        "plugins" => Ok(("Plugins & MCP", "plug")),
        "negocio" => Ok(("Negócio & Founder", "rocket")),
        "marketing" => Ok(("Marketing & Copy", "megaphone")),
        other => Err(format!("Categoria desconhecida: {other}")),
    }
}

fn compute_score(uso: u8, impacto: u8, maturidade: u8) -> u8 {
    let raw = (uso as f64) * 0.45 + (impacto as f64) * 0.35 + (maturidade as f64) * 0.20;
    raw.round().clamp(0.0, 100.0) as u8
}

fn assign_tier(score: u8) -> &'static str {
    if score >= 86 {
        "S"
    } else if score >= 75 {
        "A"
    } else {
        "B"
    }
}

const FORBIDDEN_PATTERNS: &[&str] = &[
    "c:\\users",
    "c:/users",
    "/users/",
    "produtor",
    "consinco",
    "lush",
    "faria",
    "soffie",
    "farmahall",
    "raiz latina",
    "vital vitta",
    "santa terezinha",
    "dhermativos",
    "lavoa",
    "farmacia alternativa",
    "farmácia alternativa",
    "capacho",
    "vive luma",
    "plenamente",
    "daniel",
    "robson",
    "tati",
    "cidinha",
    "ribeiro",
    "telma",
    "sk-",
    "gho_",
    "ghp_",
    "aiza",
    "eaa",
    "receptaplus.com",
    ".env",
    "cofre-engenheiro-ia",
    "kit-recepta",
    "receitas-recepta",
];

fn validate_text_no_leaks(field_name: &str, text: &str) -> Result<(), String> {
    let lower = text.to_lowercase();
    for pat in FORBIDDEN_PATTERNS {
        if let Some(pos) = lower.find(pat) {
            // Avoid false positives on ordinary Portuguese words containing short substrings if any
            if *pat == "eaa" {
                let bytes = lower.as_bytes();
                let before_ok = pos == 0 || !bytes[pos - 1].is_ascii_alphanumeric();
                let after_idx = pos + pat.len();
                let after_ok = after_idx >= bytes.len() || bytes[after_idx].is_ascii_alphanumeric();
                if !(before_ok && after_ok && text.contains("EAA")) {
                    continue;
                }
            }
            if *pat == "res" {
                continue;
            }
            return Err(format!(
                "VAZAMENTO DETECTADO em '{field_name}': padrão proibido '{pat}' encontrado em \"{text}\""
            ));
        }
    }
    Ok(())
}

fn validate_no_leaks(raw: &RawCatalog) -> Result<(), String> {
    validate_text_no_leaks("meta.titulo", &raw.meta.titulo)?;
    validate_text_no_leaks("meta.subtitulo", &raw.meta.subtitulo)?;
    validate_text_no_leaks("meta.metodologia", &raw.meta.metodologia)?;

    let mut seen_ids = HashSet::new();
    for item in &raw.items {
        if !item.publico {
            return Err(format!(
                "Item privado não pode entrar no catálogo público: {}",
                item.id
            ));
        }
        if !seen_ids.insert(item.id.as_str()) {
            return Err(format!("ID duplicado no catálogo: {}", item.id));
        }
        if item.uso > 100 || item.impacto > 100 || item.maturidade > 100 {
            return Err(format!("Nota acima de 100 no item '{}'", item.id));
        }
        if !matches!(item.kind.as_str(), "skill" | "plugin" | "pack") {
            return Err(format!("kind inválido '{}' no item '{}'", item.kind, item.id));
        }
        validate_text_no_leaks(&format!("{}.id", item.id), &item.id)?;
        validate_text_no_leaks(&format!("{}.name", item.id), &item.name)?;
        validate_text_no_leaks(&format!("{}.tagline", item.id), &item.tagline)?;
        validate_text_no_leaks(&format!("{}.quando_usar", item.id), &item.quando_usar)?;
        validate_text_no_leaks(&format!("{}.origem", item.id), &item.origem)?;
        validate_text_no_leaks(&format!("{}.comando", item.id), &item.comando)?;
        for (idx, b) in item.bullets.iter().enumerate() {
            validate_text_no_leaks(&format!("{}.bullets[{idx}]", item.id), b)?;
        }
    }
    Ok(())
}

fn build_catalog(raw: RawCatalog) -> Result<GeneratedCatalog, String> {
    validate_no_leaks(&raw)?;

    let mut items: Vec<RankedItem> = Vec::with_capacity(raw.items.len());
    let mut cat_counts: BTreeMap<String, usize> = BTreeMap::new();

    for item in raw.items {
        let (cat_label, default_sprite) = category_info(&item.category)?;
        let score = compute_score(item.uso, item.impacto, item.maturidade);
        let tier = assign_tier(score).to_string();
        let sprite = item
            .sprite
            .unwrap_or_else(|| default_sprite.to_string());
        *cat_counts.entry(item.category.clone()).or_insert(0) += 1;

        items.push(RankedItem {
            rank: 0,
            id: item.id,
            name: item.name,
            kind: item.kind,
            category: item.category,
            category_label: cat_label.to_string(),
            sprite,
            score,
            tier,
            uso: item.uso,
            impacto: item.impacto,
            maturidade: item.maturidade,
            tagline: item.tagline,
            bullets: item.bullets,
            quando_usar: item.quando_usar,
            origem: item.origem,
            publico: item.publico,
            comando: item.comando,
        });
    }

    items.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| b.uso.cmp(&a.uso))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    for (idx, item) in items.iter_mut().enumerate() {
        item.rank = idx + 1;
    }

    let stats = CatalogStats {
        total: items.len(),
        tier_s: items.iter().filter(|i| i.tier == "S").count(),
        tier_a: items.iter().filter(|i| i.tier == "A").count(),
        tier_b: items.iter().filter(|i| i.tier == "B").count(),
        skills: items.iter().filter(|i| i.kind == "skill").count(),
        plugins: items.iter().filter(|i| i.kind == "plugin").count(),
        packs: items.iter().filter(|i| i.kind == "pack").count(),
    };

    let cat_order = ["video", "agentes", "dev", "plugins", "negocio", "marketing"];
    let categories = cat_order
        .iter()
        .filter_map(|&cid| {
            let count = *cat_counts.get(cid)?;
            let (label, sprite) = category_info(cid).ok()?;
            Some(CategorySummary {
                id: cid.to_string(),
                label: label.to_string(),
                sprite: sprite.to_string(),
                count,
            })
        })
        .collect();

    Ok(GeneratedCatalog {
        meta: raw.meta,
        stats,
        categories,
        items,
    })
}

fn find_workspace_root() -> PathBuf {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf()
}

fn main() {
    let root = find_workspace_root();
    let input_path = root.join("data").join("catalog.json");
    let output_path = root.join("web").join("catalogo.json");

    let content = fs::read_to_string(&input_path)
        .unwrap_or_else(|e| panic!("Falha ao ler {}: {e}", input_path.display()));
    let raw: RawCatalog = serde_json::from_str(&content)
        .unwrap_or_else(|e| panic!("JSON inválido em {}: {e}", input_path.display()));

    let generated = match build_catalog(raw) {
        Ok(cat) => cat,
        Err(err) => {
            eprintln!("ERRO DE VALIDAÇÃO: {err}");
            std::process::exit(1);
        }
    };

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).expect("Falha ao criar pasta web/");
    }

    let json_out = serde_json::to_string_pretty(&generated).expect("Falha ao serializar JSON");
    fs::write(&output_path, json_out)
        .unwrap_or_else(|e| panic!("Falha ao gravar {}: {e}", output_path.display()));

    println!(
        "catalog-gen OK: {} itens ranqueados (S: {}, A: {}, B: {}) -> {}",
        generated.stats.total,
        generated.stats.tier_s,
        generated.stats.tier_a,
        generated.stats.tier_b,
        output_path.display()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_item(id: &str, uso: u8, impacto: u8, maturidade: u8) -> RawItem {
        RawItem {
            id: id.to_string(),
            name: id.to_string(),
            kind: "skill".to_string(),
            category: "dev".to_string(),
            sprite: None,
            uso,
            impacto,
            maturidade,
            tagline: "Descrição segura".to_string(),
            bullets: vec!["Ponto 1".to_string(), "Ponto 2".to_string()],
            quando_usar: "Quando programar".to_string(),
            origem: "Claude / Agents".to_string(),
            publico: true,
            comando: "/teste".to_string(),
        }
    }

    fn sample_catalog(items: Vec<RawItem>) -> RawCatalog {
        RawCatalog {
            meta: CatalogMeta {
                titulo: "Skills Rank".to_string(),
                subtitulo: "Subtitulo".to_string(),
                repo: "https://github.com/luizfabritavares-ai/skills-rank".to_string(),
                metodologia: "Pesos 45/35/20".to_string(),
            },
            items,
        }
    }

    #[test]
    fn score_and_tiers_work() {
        assert_eq!(compute_score(99, 99, 95), 98);
        assert_eq!(assign_tier(98), "S");
        assert_eq!(assign_tier(86), "S");
        assert_eq!(assign_tier(85), "A");
        assert_eq!(assign_tier(75), "A");
        assert_eq!(assign_tier(74), "B");
    }

    #[test]
    fn ranking_orders_by_score_desc() {
        let raw = sample_catalog(vec![
            sample_item("low", 60, 60, 60),
            sample_item("top", 99, 99, 95),
            sample_item("mid", 80, 80, 80),
        ]);
        let cat = build_catalog(raw).expect("build ok");
        assert_eq!(cat.items[0].id, "top");
        assert_eq!(cat.items[0].rank, 1);
        assert_eq!(cat.items[1].id, "mid");
        assert_eq!(cat.items[2].id, "low");
    }

    #[test]
    fn rejects_local_paths_clients_and_tokens() {
        let mut bad_path = sample_item("bad1", 80, 80, 80);
        bad_path.tagline = "C:\\Users\\Luiz\\segredo".to_string();
        assert!(build_catalog(sample_catalog(vec![bad_path])).is_err());

        let mut bad_client = sample_item("bad2", 80, 80, 80);
        bad_client.quando_usar = "Para cliente Produtor".to_string();
        assert!(build_catalog(sample_catalog(vec![bad_client])).is_err());

        let mut bad_token = sample_item("bad3", 80, 80, 80);
        bad_token.comando = "gho_1234567890abcdef".to_string();
        assert!(build_catalog(sample_catalog(vec![bad_token])).is_err());

        let mut bad_private = sample_item("bad4", 80, 80, 80);
        bad_private.publico = false;
        assert!(build_catalog(sample_catalog(vec![bad_private])).is_err());
    }

    #[test]
    fn real_catalog_json_passes_validation() {
        let path = find_workspace_root().join("data").join("catalog.json");
        if path.exists() {
            let content = fs::read_to_string(&path).expect("read catalog.json");
            let raw: RawCatalog = serde_json::from_str(&content).expect("valid json");
            let cat = build_catalog(raw).expect("real catalog must pass anti-leak validation");
            assert!(cat.stats.total >= 60);
            assert!(cat.stats.tier_s >= 10);
        }
    }
}
