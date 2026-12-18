import init, { PixelStage, filter_catalog } from "./pkg/pixel3d_wasm.js";

const $ = (sel) => document.querySelector(sel);
const app = $("#app");
const cv = $("#gl");
const dots = $("#dots");
const cnt = $("#cnt");
const pb = $("#pb");
const toast = $("#toast");
const dtDlg = $("#detalhes");
const rkDlg = $("#ranking-modal");

const RM = matchMedia("(prefers-reduced-motion: reduce)").matches;
const SMALL = innerWidth < 700 || (navigator.hardwareConcurrency || 8) <= 4;

const esc = (v) =>
  String(v ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));

let catalogRaw = "";
let catalog = null;
let stage = null;
let raf = 0;
let tops = [];
let idx = -1;
let currentFilter = "top15";
let visibleItems = [];
let detailItem = null;

function showToast(msg) {
  toast.textContent = msg;
  toast.hidden = false;
  clearTimeout(showToast._t);
  showToast._t = setTimeout(() => {
    toast.hidden = true;
  }, 2200);
}

async function copyText(text) {
  try {
    await navigator.clipboard.writeText(text);
    showToast(`Copiado: ${text}`);
  } catch {
    showToast(text);
  }
}

function measureCanvas() {
  if (!stage) return;
  const r = cv.getBoundingClientRect();
  const w = r.width || innerWidth;
  const h = r.height || innerHeight;
  const dpr = Math.min(2, devicePixelRatio || 1);
  cv.width = Math.round(w * dpr);
  cv.height = Math.round(h * dpr);
  stage.resize(w, h, dpr);
}

function renderLoop(tm) {
  raf = 0;
  if (document.hidden || dtDlg.open || rkDlg.open || !stage) return;
  stage.render(tm);
  if (!RM) {
    raf = requestAnimationFrame(renderLoop);
  }
}

function kickRender() {
  if (!stage) return;
  if (RM) {
    stage.render(performance.now());
    return;
  }
  if (!raf) {
    raf = requestAnimationFrame(renderLoop);
  }
}

function hashSeed(s) {
  let h = 5381;
  for (const ch of String(s)) {
    h = (h * 33 + ch.charCodeAt(0)) >>> 0;
  }
  return h || 1;
}

function markScenes() {
  tops = [...app.querySelectorAll(".cena")].map((el) => el.offsetTop);
  onScroll();
}

function onScroll() {
  if (stage) stage.set_scroll(scrollY);
  const y = scrollY + innerHeight * 0.48;
  let i = 0;
  while (i + 1 < tops.length && tops[i + 1] <= y) i++;
  if (i !== idx) {
    setSceneIndex(i);
  }
}

function setSceneIndex(i) {
  idx = i;
  const scenes = app.querySelectorAll(".cena");
  const cur = scenes[i];
  if (!cur) return;

  dots.querySelectorAll("button").forEach((b, j) => {
    b.setAttribute("aria-current", String(j === i));
  });

  cnt.textContent = scenes.length > 2 ? `${i + 1}/${scenes.length}` : "";
  pb.style.width = scenes.length > 1 ? `${(i / (scenes.length - 1)) * 100}%` : "0%";

  if (stage) {
    const sprite = cur.dataset.sprite || "clawd";
    const seed = Number(cur.dataset.seed) || 7;
    stage.set_sprite(sprite, seed, performance.now());
    kickRender();
  }
}

function goScene(i) {
  const sc = app.querySelectorAll(".cena")[i];
  if (sc) {
    sc.scrollIntoView({ behavior: RM ? "auto" : "smooth", block: "start" });
  }
}

function itemsForFilter(filterKey) {
  if (!catalog) return [];
  if (filterKey === "top15") return catalog.items.slice(0, 15);
  if (filterKey === "tierS") return catalog.items.filter((x) => x.tier === "S");
  return catalog.items.filter((x) => x.category === filterKey);
}

function renderScenes(filterKey, extraItem = null) {
  currentFilter = filterKey;
  document.querySelectorAll("#filtros-bar .chip").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.cat === filterKey);
  });

  let list = itemsForFilter(filterKey);
  if (extraItem && !list.some((x) => x.id === extraItem.id)) {
    list = [extraItem, ...list];
  }
  visibleItems = list;

  const { meta, stats } = catalog;
  let html = `
    <section class="cena capa" id="topo" data-sprite="clawd" data-seed="7" data-nome="Capa">
      <div class="tx">
        <p class="px-badge">RUST + WASM + WEBGL · PIXEL ART 3D</p>
        <h1 class="mast">${esc(meta.titulo)}</h1>
        <p class="abre">${esc(meta.subtitulo)}</p>
        <div class="nums">
          <div><b>${stats.total}</b><span>Ranqueadas</span></div>
          <div><b>${stats.tier_s}</b><span>Tier S</span></div>
          <div><b>${stats.skills}</b><span>Skills</span></div>
          <div><b>${stats.plugins}</b><span>Plugins</span></div>
        </div>
        <div class="acts">
          <button class="cta" data-ir="1">Explorar Ranking (${list.length})</button>
          <button id="hero-abrir-lista">Ver lista completa (${stats.total})</button>
        </div>
      </div>
    </section>
  `;

  html += list
    .map(
      (item, j) => `
    <section class="cena" id="item-${esc(item.id)}" data-sprite="${esc(item.sprite)}" data-seed="${hashSeed(item.id)}" data-nome="#${item.rank} ${esc(item.name)}">
      <div class="tx">
        <p class="px-badge">
          <span class="tier-pill tier-${esc(item.tier)}">#${String(item.rank).padStart(2, "0")} · TIER ${esc(item.tier)} · ${item.score} PTS</span>
          <span>${esc(item.category_label)}</span>
          ${item.publico ? "" : '<span class="priv-pill">PRIVADO</span>'}
        </p>
        <h2>${esc(item.name)}</h2>
        <p class="lf">${esc(item.tagline)}</p>
        <ul class="pts">
          ${item.bullets.slice(0, 3).map((b) => `<li>${esc(b)}</li>`).join("")}
        </ul>
        <div class="bars">
          <div class="bar-item">
            <div class="bar-top"><span>Uso</span><strong>${item.uso}</strong></div>
            <div class="bar-track"><div class="bar-fill" style="width:${item.uso}%"></div></div>
          </div>
          <div class="bar-item">
            <div class="bar-top"><span>Impacto</span><strong>${item.impacto}</strong></div>
            <div class="bar-track"><div class="bar-fill" style="width:${item.impacto}%"></div></div>
          </div>
          <div class="bar-item">
            <div class="bar-top"><span>Maturidade</span><strong>${item.maturidade}</strong></div>
            <div class="bar-track"><div class="bar-fill" style="width:${item.maturidade}%"></div></div>
          </div>
        </div>
        <div class="acts">
          <button class="cta" data-detalhe="${j}">Detalhes &amp; uso</button>
          <button data-copiar="${esc(item.comando)}">Copiar comando</button>
          <code class="cmd-chip">${esc(item.comando)}</code>
        </div>
      </div>
    </section>
  `
    )
    .join("");

  html += `
    <section class="cena fim" data-sprite="starburst" data-seed="19" data-nome="Metodologia">
      <div class="tx">
        <p class="px-badge">METODOLOGIA &amp; CÓDIGO ABERTO</p>
        <h2>Como o ranking é calculado</h2>
        <p class="lf">${esc(meta.metodologia)}</p>
        <div class="acts">
          <button class="cta" data-ir="0">Voltar ao início</button>
          <button id="fim-abrir-lista">Buscar nas ${stats.total} ferramentas</button>
          <a href="${esc(meta.repo)}" target="_blank" rel="noopener"><button type="button">Código Rust no GitHub</button></a>
        </div>
        <p class="como">Compilado em Rust para WebAssembly (<code>pixel3d-wasm</code>) + validador estático anti-vazamento (<code>catalog-gen</code>) publicado automaticamente via GitHub Actions.</p>
      </div>
    </section>
  `;

  app.innerHTML = html;
  const scenes = [...app.querySelectorAll(".cena")];
  dots.innerHTML = scenes
    .map((c, i) => `<button data-ir="${i}" aria-label="${esc(c.dataset.nome)}"></button>`)
    .join("");
  dots.classList.toggle("ok", scenes.length > 2 && scenes.length <= 20);

  idx = -1;
  markScenes();
}

function openDetails(item) {
  detailItem = item;
  $("#dt-badge").innerHTML = `<span class="tier-pill tier-${esc(item.tier)}">#${String(item.rank).padStart(2, "0")} · TIER ${esc(item.tier)} · ${item.score} PTS</span> <span>${esc(item.category_label)}</span>`;
  $("#dt-titulo").textContent = item.name;
  $("#dt-tagline").textContent = item.tagline;
  $("#dt-scores").innerHTML = [
    ["Uso real (45%)", item.uso],
    ["Ganho prático (35%)", item.impacto],
    ["Maturidade (20%)", item.maturidade],
  ]
    .map(
      ([lbl, val]) => `
    <div class="bar-item">
      <div class="bar-top"><span>${lbl}</span><strong>${val}/100</strong></div>
      <div class="bar-track"><div class="bar-fill" style="width:${val}%"></div></div>
    </div>`
    )
    .join("");
  $("#dt-bullets").innerHTML = item.bullets.map((b) => `<li>${esc(b)}</li>`).join("");
  $("#dt-quando").innerHTML = `<b>Quando usar</b>${esc(item.quando_usar)}`;
  $("#dt-cmd").textContent = item.comando;
  $("#dt-origem").textContent = `${item.origem}${item.publico ? "" : " · Privado"}`;
  dtDlg.showModal();
}

function refreshRankingModal() {
  if (!catalogRaw) return;
  const q = $("#rk-busca").value;
  const tier = $("#rk-tier").value;
  const kind = $("#rk-kind").value;
  const cat = $("#rk-cat").value;

  const filtered = JSON.parse(filter_catalog(catalogRaw, q, cat, tier, kind));
  $("#rk-count").textContent = `${filtered.length} de ${catalog.stats.total} itens exibidos`;
  $("#rk-list").innerHTML = filtered
    .map(
      (item) => `
    <button class="rk-row" data-jump="${esc(item.id)}">
      <span class="rk-pos">#${String(item.rank).padStart(2, "0")}</span>
      <span>
        <span class="rk-title">${esc(item.name)}</span>
        <span class="rk-sub">${esc(item.tagline)}</span>
      </span>
      <span class="rk-meta">
        <span class="tier-pill tier-${esc(item.tier)}">${esc(item.tier)} · ${item.score}</span>
        <span>${esc(item.category_label)}</span>
      </span>
    </button>
  `
    )
    .join("");
}

function jumpToItem(id) {
  const item = catalog.items.find((x) => x.id === id);
  if (!item) return;
  rkDlg.close();

  const alreadyVisible = visibleItems.findIndex((x) => x.id === id);
  if (alreadyVisible >= 0) {
    goScene(alreadyVisible + 1);
    return;
  }

  renderScenes(item.category, item);
  const newPos = visibleItems.findIndex((x) => x.id === id);
  setTimeout(() => goScene(newPos >= 0 ? newPos + 1 : 1), 30);
}

function formatStars(count) {
  if (count >= 1000) return `${(count / 1000).toFixed(1).replace(/\.0$/, "")}k`;
  return String(count);
}

async function loadGitHubStars() {
  const el = $("#gh-stars");
  if (!el) return;
  const cacheKey = "skills_rank_gh_stars";
  try {
    const raw = sessionStorage.getItem(cacheKey);
    if (raw) {
      const parsed = JSON.parse(raw);
      if (Date.now() - parsed.ts < 600_000 && typeof parsed.count === "number") {
        el.textContent = formatStars(parsed.count);
        return;
      }
    }
  } catch {}

  try {
    const res = await fetch("https://api.github.com/repos/luizfabritavares-ai/skills-rank", {
      headers: { Accept: "application/vnd.github+json" },
    });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const data = await res.json();
    const count = Number(data.stargazers_count ?? 0);
    el.textContent = formatStars(count);
    try {
      sessionStorage.setItem(cacheKey, JSON.stringify({ count, ts: Date.now() }));
    } catch {}
  } catch {
    el.textContent = "Star";
  }
}

async function boot() {
  loadGitHubStars();
  try {
    await init("./pkg/pixel3d_wasm_bg.wasm");
  } catch (err) {
    console.warn("WASM fallback / erro ao iniciar:", err);
  }

  try {
    const res = await fetch("./catalogo.json", { cache: "no-store" });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    catalogRaw = await res.text();
    catalog = JSON.parse(catalogRaw);
  } catch (err) {
    app.innerHTML = `<section class="cena capa"><div class="tx"><h1 class="mast">Erro</h1><p class="abre">Não foi possível carregar <code>catalogo.json</code> (${esc(err.message)}).</p></div></section>`;
    return;
  }

  try {
    stage = new PixelStage(cv, SMALL, RM, performance.now());
    measureCanvas();
    const ro = new ResizeObserver(() => {
      measureCanvas();
      markScenes();
      kickRender();
    });
    ro.observe(cv);

    if (matchMedia("(pointer: fine)").matches) {
      addEventListener(
        "pointermove",
        (e) => {
          if (stage) stage.set_pointer(e.clientX / innerWidth - 0.5, e.clientY / innerHeight - 0.5);
        },
        { passive: true }
      );
    }

    cv.addEventListener("webglcontextlost", (e) => {
      e.preventDefault();
      cancelAnimationFrame(raf);
      raf = 0;
    });
  } catch (err) {
    console.warn("WebGL indisponível, seguindo sem canvas 3D:", err);
  }

  renderScenes("top15");
  kickRender();
}

addEventListener("scroll", onScroll, { passive: true });
document.addEventListener("visibilitychange", kickRender);

document.addEventListener("click", (e) => {
  const chip = e.target.closest("#filtros-bar .chip");
  if (chip) {
    renderScenes(chip.dataset.cat);
    scrollTo({ top: 0, behavior: RM ? "auto" : "smooth" });
    return;
  }

  const irBtn = e.target.closest("[data-ir]");
  if (irBtn) {
    goScene(Number(irBtn.dataset.ir));
    return;
  }

  const detBtn = e.target.closest("[data-detalhe]");
  if (detBtn) {
    const item = visibleItems[Number(detBtn.dataset.detalhe)];
    if (item) openDetails(item);
    return;
  }

  const copyBtn = e.target.closest("[data-copiar]");
  if (copyBtn) {
    copyText(copyBtn.dataset.copiar);
    return;
  }

  const jumpBtn = e.target.closest("[data-jump]");
  if (jumpBtn) {
    jumpToItem(jumpBtn.dataset.jump);
    return;
  }

  if (e.target.closest("#abrir-ranking, #hero-abrir-lista, #fim-abrir-lista")) {
    refreshRankingModal();
    rkDlg.showModal();
    $("#rk-busca").focus();
  }
});

$("#btn-topo").addEventListener("click", (e) => {
  e.preventDefault();
  goScene(0);
});

$("#dt-fechar").addEventListener("click", () => dtDlg.close());
$("#dt-copiar").addEventListener("click", () => detailItem && copyText(detailItem.comando));
dtDlg.addEventListener("click", (e) => {
  if (e.target === dtDlg) dtDlg.close();
});
dtDlg.addEventListener("close", kickRender);

$("#rk-fechar").addEventListener("click", () => rkDlg.close());
rkDlg.addEventListener("click", (e) => {
  if (e.target === rkDlg) rkDlg.close();
});
rkDlg.addEventListener("close", kickRender);

["#rk-busca", "#rk-tier", "#rk-kind", "#rk-cat"].forEach((sel) => {
  $(sel).addEventListener("input", refreshRankingModal);
  $(sel).addEventListener("change", refreshRankingModal);
});

addEventListener("keydown", (e) => {
  if (e.key === "/" && !dtDlg.open && !rkDlg.open && !/^(INPUT|SELECT|TEXTAREA)$/.test(e.target.tagName)) {
    e.preventDefault();
    refreshRankingModal();
    rkDlg.showModal();
    $("#rk-busca").focus();
    return;
  }
  if (dtDlg.open || rkDlg.open || e.altKey || e.ctrlKey || e.metaKey || /^(SELECT|INPUT|TEXTAREA)$/.test(e.target.tagName)) {
    return;
  }
  if (e.key === "j" || e.key === "ArrowDown") {
    e.preventDefault();
    goScene(Math.min(tops.length - 1, idx + 1));
  } else if (e.key === "k" || e.key === "ArrowUp") {
    e.preventDefault();
    goScene(Math.max(0, idx - 1));
  }
});

boot();
