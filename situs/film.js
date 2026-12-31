// Gulir menjadi waktu: siang, memilih, menyimpan, malam, lalu pagi.
const $ = (s, root = document) => root.querySelector(s);
const $$ = (s, root = document) => [...root.querySelectorAll(s)];
const still = matchMedia("(prefers-reduced-motion: reduce)");

const film = $("#film"), stage = $(".stage"), hero = $(".hero"), fox = $(".big"), face = $(".face", fox);
const wins = $$(".win"), caps = $$(".caps li"), kept = wins.filter((w) => "keep" in w.dataset);
const shy = $(".shy"), paws = $$(".paw", shy), rises = $$("[data-rise]");

const clamp = (v) => Math.min(1, Math.max(0, v));
const seg = (p, a, b) => clamp((p - a) / (b - a));
const inOut = (t) => t * t * (3 - 2 * t);
const out = (t) => 1 - (1 - t) ** 3;
const back = (t) => 1 + 2.2 * (t - 1) ** 3 + 1.2 * (t - 1) ** 2;
const mix = (a, b, t) => a + (b - a) * t;

// Posisi dari pusat layar dalam bagian lebar dan tinggi, lalu putaran.
const messy = {
  wide: [[-0.33, -0.07, -5], [-0.12, -0.1, 4], [0.31, -0.08, 5], [-0.36, 0.24, 6], [0.36, 0.23, -5], [0.1, -0.06, -4], [-0.18, 0.13, -6]],
  tall: [[-0.24, -0.08, -5], [0.23, -0.07, 4], [0.25, 0.07, -4], [-0.26, 0.2, 5], [-0.25, 0.06, 4], [0.24, 0.2, 5], [0, 0.0, -6]],
};
const tidy = { wide: [[-0.33, 0], [-0.11, -0.07], [0.11, -0.07], [0.33, 0]], tall: [[-0.23, -0.07], [0.23, -0.07], [-0.23, 0.1], [0.23, 0.1]] };
const scenes = [[0.1, 0.27], [0.3, 0.44], [0.47, 0.6], [0.64, 0.77], [0.82, 2]];
const look = { x: 0, y: 0 };

function drawFilm(p) {
  const W = stage.clientWidth, H = stage.clientHeight, shape = W < H ? "tall" : "wide";

  const leave = inOut(seg(p, 0.02, 0.09));
  hero.style.transform = `translateY(${-leave * H * 0.25}px)`;
  hero.style.opacity = 1 - leave;
  hero.inert = leave > 0.9;

  const dark = inOut(seg(p, 0.6, 0.67)) * (1 - inOut(seg(p, 0.77, 0.83)));
  $(".night").style.opacity = dark;
  $(".dawn").style.opacity = inOut(seg(p, 0.76, 0.82));
  stage.style.setProperty("--fg", dark > 0.5 ? "#fff" : "");

  const down = seg(p, 0.08, 0.64), up = inOut(seg(p, 0.77, 0.9));
  const sunX = p < 0.7 ? mix(0.4, 0.52, down) : mix(-0.52, -0.42, up), sunY = p < 0.7 ? mix(shape === "tall" ? 0.13 : -0.16, 0.7, down ** 2) : mix(0.62, 0.17, up);
  $(".sun").style.transform = `translate(-50%, -50%) translate(${sunX * W}px, ${sunY * H}px)`;
  const moon = mix(0.7, 0.02, inOut(seg(p, 0.61, 0.7))) + inOut(seg(p, 0.76, 0.84)) * 0.7;
  $(".moon").style.transform = `translate(-50%, -50%) translate(${0.3 * W}px, ${moon * H}px)`;

  let gulp = 0;
  wins.forEach((win, i) => {
    const k = kept.indexOf(win), [mx, my, mr] = messy[shape][i], side = Math.sign(mx) || 1;
    const enter = back(seg(p, 0.08 + i * 0.012, 0.17 + i * 0.012));
    let x = mix(mx + side * 0.75, mx, enter), y = my, r = mix(mr * 5, mr, enter), s = 1, o = seg(p, 0.08, 0.1);
    y += Math.sin(p * 40 + i * 2) * 0.008;
    if (k < 0) {
      const gone = inOut(seg(p, 0.37 + i * 0.008, 0.46 + i * 0.008));
      x += side * gone * 0.8; y += gone * 0.12; r += side * gone * 30; o *= 1 - gone;
    } else {
      win.style.setProperty("--c", back(seg(p, 0.29 + k * 0.022, 0.32 + k * 0.022)));
      const t = seg(p, 0.47 + k * 0.022, 0.55 + k * 0.022), hide = inOut(t), show = out(seg(p, 0.81 + k * 0.018, 0.9 + k * 0.018));
      gulp += Math.sin(Math.PI * seg(p, 0.535 + k * 0.022, 0.57 + k * 0.022)) + Math.sin(Math.PI * seg(p, 0.805 + k * 0.018, 0.84 + k * 0.018));
      const [tx, ty] = tidy[shape][k];
      x = mix(mix(x, 0, hide), tx, show); y = mix(mix(y, 0.44, hide) - Math.sin(Math.PI * t) * 0.12, ty, show);
      r = mix(mix(r, 0, hide), 0, show); s = mix(mix(1, 0.35, hide), 1, show);
      if (t === 1 && !show) o = 0;
    }
    win.style.opacity = o;
    win.style.transform = `translate(${x * W}px, ${y * H}px) rotate(${r}deg) scale(${s})`;
  });

  const size = mix(1, 0.66, inOut(seg(p, 0.05, 0.14)));
  fox.style.transform = `scale(${size * (1 + gulp * 0.03)}, ${size * (1 - gulp * 0.05)})`;
  const sleep = inOut(seg(p, 0.61, 0.65)) * (1 - seg(p, 0.79, 0.81));
  const blink = Math.max(gulp * 0.9, Math.sin(Math.PI * seg(p, 0.28, 0.3)));
  $$(".lid", fox).forEach((l) => (l.style.transform = `scaleY(${clamp(1 - blink) * 0.94 + 0.06})`));
  $(".eyes", fox).style.opacity = 1 - Math.round(sleep);
  $(".asleep", fox).style.opacity = Math.round(sleep);
  // Selagi kartu berdatangan rubah melirik kiri dan kanan, lalu ke atas.
  const watch = seg(p, 0.08, 0.14) * (1 - seg(p, 0.58, 0.61)) + seg(p, 0.82, 0.86);
  gaze(fox, mix(look.x, Math.sin(p * 55), watch), mix(look.y, -1, watch));
  $(".brows", fox).style.transform = `translateY(${-watch * 5 + sleep * 5}px)`;
  face.style.transform = `translateY(${sleep * 9}px)`;

  caps.forEach((cap, i) => {
    const [a, b] = scenes[i], inn = out(seg(p, a, a + 0.03)), away = inOut(seg(p, b - 0.025, b));
    cap.style.opacity = inn * (1 - away);
    cap.style.transform = `translateY(${(1 - inn) * 48 - away * 32}px)`;
  });
}

const gaze = (svg, x, y) => ($(".eyes", svg).style.transform = `translate(${x * 7}px, ${y * 6}px)`);

function drawRest() {
  const seen = (el, from, to) => seg(innerHeight - el.getBoundingClientRect().top, innerHeight * from, innerHeight * to);
  rises.forEach((img) => (img.style.transform = `translateY(${(1 - out(seen(img.parentElement, 0.1, 0.95))) * 180}px)`));
  paws.forEach((paw, i) => (paw.style.transform = `translateY(${(1 - back(seen(shy, 0.38 + i * 0.07, 0.62 + i * 0.07))) * 190}px)`));
  gaze($(".peek"), look.x, look.y);
}

let now = 0, frame = 0;
const goal = () => clamp(-film.getBoundingClientRect().top / (film.offsetHeight - innerHeight));
function tick() {
  frame = 0;
  const g = goal();
  now += (g - now) * 0.16;
  if (Math.abs(g - now) < 0.0003) now = g;
  drawFilm(now);
  drawRest();
  if (now !== g) wake();
}
const wake = () => (frame ||= requestAnimationFrame(tick));

function setup() {
  document.documentElement.classList.toggle("on", !still.matches);
  if (still.matches) $$("[style]").forEach((el) => el.removeAttribute("style"));
  hero.inert = false;
  now = goal();
  if (!still.matches) wake();
}
const onMove = () => still.matches || wake();
addEventListener("scroll", onMove, { passive: true });
addEventListener("resize", onMove);
addEventListener("pointermove", (e) => {
  if (e.pointerType !== "mouse") return;
  look.x = (e.clientX / innerWidth) * 2 - 1;
  look.y = (e.clientY / innerHeight) * 2 - 1;
  onMove();
}, { passive: true });
still.addEventListener("change", setup);
setup();
