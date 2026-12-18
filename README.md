<div align="center">

# Skills Rank

### O Pódio 3D das Melhores Skills e Plugins de IA

[![Live Demo](https://img.shields.io/badge/Live_Demo-GitHub_Pages-D97757?style=for-the-badge&logo=githubpages&logoColor=white)](https://luizfabritavares-ai.github.io/skills-rank/)
[![Rust](https://img.shields.io/badge/Rust-1.100+-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![WebAssembly](https://img.shields.io/badge/WebAssembly-143KB-654FF0?style=for-the-badge&logo=webassembly&logoColor=white)](https://webassembly.org/)
[![WebGL](https://img.shields.io/badge/WebGL-32k_Particles-990000?style=for-the-badge&logo=webgl&logoColor=white)](https://get.webgl.org/)
[![Deploy Pages](https://img.shields.io/github/actions/workflow/status/luizfabritavares-ai/skills-rank/pages.yml?branch=main&style=for-the-badge&label=Deploy)](https://github.com/luizfabritavares-ai/skills-rank/actions/workflows/pages.yml)
[![Stars](https://img.shields.io/github/stars/luizfabritavares-ai/skills-rank?style=for-the-badge&color=F5B942)](https://github.com/luizfabritavares-ai/skills-rank/stargazers)
[![License: MIT](https://img.shields.io/badge/License-MIT-34D399?style=for-the-badge)](./LICENSE)

**67 skills e plugins públicos de IA ranqueados por uso real em produção — renderizados em Pixel Art 3D com Rust + WebAssembly + WebGL direto no navegador.**

[Explorar o Pódio ao Vivo →](https://luizfabritavares-ai.github.io/skills-rank/)

</div>

---

## Preview

<div align="center">
  <img src="./docs/preview-hero.png" alt="Skills Rank — Capa com mascote Pixel Art 3D em Rust e WebAssembly" width="88%">
</div>

<br>

<div align="center">
  <img src="./docs/preview-top1.png" alt="Skills Rank — #01 HyperFrames com troféu dourado 3D" width="72%">
</div>

---

## Destaques Técnicos

- **100% Rust ponta a ponta:** CLI estático (`catalog-gen`) para pontuação/validação + motor WebGL (`pixel3d-wasm`) compilado para WebAssembly (`~143 KB` otimizados com `wasm-opt`).
- **Palco WebGL em Pixel Art 3D:** até **32.000 partículas** no desktop (**14.000** no mobile) + campo estelar de **1.800 estrelas**, com morph orgânico de 1,8s entre cenas e animações dedicadas direto no Vertex Shader.
- **Busca e filtro instantâneos em WASM:** o modal de ranking completo (`/` no teclado) filtra os **67 itens** por texto, Tier, tipo e categoria dentro do módulo WebAssembly.
- **Trava anti-vazamento em build:** antes de gerar `web/catalogo.json`, o `catalog-gen` rejeita automaticamente qualquer item com `publico: false`, caminhos locais, tokens ou identificadores sensíveis.
- **Zero backend e custo R$ 0:** compilação automática via GitHub Actions e publicação estática no GitHub Pages.

---

## Arquitetura

```mermaid
flowchart LR
    A["data/catalog.json<br/>(67 itens curados)"] --> B["catalog-gen (Rust CLI)<br/>Score 45/35/20 + Anti-vazamento"]
    B --> C["web/catalogo.json"]
    D["crates/pixel3d-wasm<br/>(Rust + WebGL + GLSL)"] --> E["wasm-pack --target web<br/>(pixel3d_wasm_bg.wasm)"]
    C --> F["GitHub Actions<br/>(cargo test + build)"]
    E --> F
    F --> G["GitHub Pages<br/>(HTML + CSS + JS + WASM)"]
```

---

## Top 10 Atual

| # | Tier | Nota | Ferramenta | Tipo | Categoria | Comando |
|---:|:---:|---:|---|---|---|---|
| **#01** | `S` | **98** | **HyperFrames** | Skill | Vídeo & Motion | `npx hyperframes render` |
| **#02** | `S` | **96** | **Caveman** | Skill | Agentes & Fluxo | `/caveman` |
| **#03** | `S` | **95** | **Ponytail Security** | Plugin | Plugins & MCP | `claude plugin enable ponytail` |
| **#04** | `S` | **94** | **Chrome DevTools MCP** | Plugin | Plugins & MCP | `chrome-devtools MCP` |
| **#05** | `S` | **93** | **Playwright CLI** | Skill | Código & UI | `playwright-cli open` |
| **#06** | `S` | **92** | **HyperFrames Registry** | Skill | Vídeo & Motion | `npx hyperframes catalog` |
| **#07** | `S` | **91** | **UI Skills CLI** | Skill | Código & UI | `npx ui-skills` |
| **#08** | `S` | **90** | **Media Use** | Skill | Vídeo & Motion | `/media-use` |
| **#09** | `S` | **89** | **Meta Ads MCP** | Plugin | Plugins & MCP | `meta-ads MCP` |
| **#10** | `S` | **88** | **Cavecrew** | Skill | Agentes & Fluxo | `/cavecrew` |

> Veja a lista completa com **67 ferramentas ranqueadas** (`12 Tier S`, `34 Tier A`, `21 Tier B`) no [site ao vivo](https://luizfabritavares-ai.github.io/skills-rank/).

---

## Metodologia de Pontuação

Cada ferramenta recebe notas de `0` a `100` em três eixos objetivos:

| Critério | Peso | O que avalia |
|---|---:|---|
| **Uso real** | `45%` | Frequência no fluxo diário de produção |
| **Ganho prático** | `35%` | Economia real de tempo, tokens ou salto de qualidade |
| **Maturidade** | `20%` | Estabilidade, previsibilidade e baixa taxa de retrabalho |

- **Tier S (`>= 86 pts`):** indispensáveis — formam a espinha dorsal do fluxo.
- **Tier A (`75–85 pts`):** alto retorno para missões específicas (motion, pricing, CRO, code review).
- **Tier B (`< 75 pts`):** especialistas e utilitários situacionais.

---

## Esculturas Pixel Art 3D

Cada categoria e marco do ranking morfa as partículas para uma escultura voxelizada em 3D definida em [`crates/pixel3d-wasm/src/sprites.rs`](./crates/pixel3d-wasm/src/sprites.rs):

| Sprite | Onde aparece | Animação no Shader |
|---|---|---|
| `clawd` | Capa + Agentes & Fluxo | Anda no lugar, acena, pisca e solta poeira estelar |
| `trophy` | `#01` do Ranking | Flutuação dourada com faíscas ascendentes |
| `clapper` | Vídeo & Motion | Barra superior bate periodicamente como claquete |
| `terminal` | Código & UI | Cursor piscando em ritmo de terminal |
| `plug` | Plugins & MCP | Núcleo e pinos pulsando energia |
| `rocket` | Negócio & Founder | Vibração suave com exaustão de partículas |
| `megaphone` | Marketing & Copy | Ondas sonoras propagando para a direita |
| `starburst` | Encerramento / Metodologia | Respiração radial e brilho em órbita |

---

## Atalhos no Site

| Tecla | Ação |
|---|---|
| `j` ou `↓` | Próxima ferramenta do pódio |
| `k` ou `↑` | Ferramenta anterior |
| `/` | Abrir busca e ranking completo (WASM) |
| `Esc` | Fechar modal aberto |

---

## Como Rodar Localmente

### Pré-requisitos
- [Rust](https://rustup.rs/) com target `wasm32-unknown-unknown`
- [`wasm-pack`](https://rustwasm.github.io/wasm-pack/installer/)
- Python 3 (ou qualquer servidor HTTP estático)

```bash
# 1. Instalar o target WebAssembly (uma única vez)
rustup target add wasm32-unknown-unknown

# 2. Rodar testes unitários (cálculo de score, filtros WASM e trava anti-vazamento)
cargo test --workspace

# 3. Gerar web/catalogo.json a partir de data/catalog.json
cargo run --release -p catalog-gen

# 4. Compilar o motor Pixel Art 3D para WebAssembly
wasm-pack build crates/pixel3d-wasm --target web --release --out-dir ../../web/pkg

# 5. Subir servidor local e abrir http://127.0.0.1:8765/
python -m http.server 8765 -d web
```

> **Windows sem Visual Studio/MSVC:** instale o Rust com `--default-host x86_64-pc-windows-gnu` (que já traz o linker MinGW embutido).

---

## Como Adaptar para a Sua Stack (Fork)

1. Faça um fork deste repositório.
2. Edite `data/catalog.json` com as suas próprias skills, plugins e notas.
3. Rode `cargo test --workspace` e faça push na branch `main`.
4. Em **Settings → Pages**, selecione **GitHub Actions** como fonte — o workflow [`.github/workflows/pages.yml`](./.github/workflows/pages.yml) compila e publica automaticamente.

---

## Estrutura do Repositório

```text
skills-rank/
├── .github/workflows/pages.yml   # CI: testes + catalog-gen + wasm-pack + deploy Pages
├── crates/
│   ├── catalog-gen/              # CLI Rust: pontuação, ordenação, stats e anti-vazamento
│   └── pixel3d-wasm/             # Motor WebGL/GLSL + sprites 3D + busca em Rust/WASM
├── data/
│   └── catalog.json              # Fonte curada das 67 skills e plugins públicos
├── docs/
│   ├── preview-hero.png          # Preview da capa 3D
│   └── preview-top1.png          # Preview do #01 com troféu 3D
├── web/
│   ├── index.html                # Shell semântico + modais
│   ├── styles.css                # Tema escuro editorial + tipografia pixel/serif/mono
│   ├── app.js                    # Integração WebAssembly + scroll-snap + atalhos
│   └── catalogo.json             # Saída gerada pelo catalog-gen
├── Cargo.toml
├── LICENSE
└── README.md
```

---

## Licença

Distribuído sob a licença **MIT**. Veja [`LICENSE`](./LICENSE) para mais detalhes.
