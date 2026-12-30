(function () {
  var d = document.documentElement;
  d.setAttribute("data-parsing", "");
  var started = false;
  document.addEventListener("readystatechange", function () {
    if (document.readyState === "loading" || started) return;
    started = true;
    var inter = null;
    if (document.fonts) {
      document.fonts.forEach(function (face) {
        if (face.family.replace(/"/g, "") === "Inter") inter = face;
      });
    }
    var done = false;
    var show = function () {
      if (done) return;
      done = true;
      if (!inter || inter.status !== "loaded") d.setAttribute("data-font", "fallback");
      d.removeAttribute("data-parsing");
    };
    if (!inter || inter.status === "loaded" || inter.status === "error") return show();
    inter.load().then(show, show);
    setTimeout(show, 100);
  });
  try {
    var mode = localStorage.getItem("formportal-theme");
    var sys = window.matchMedia && window.matchMedia("(prefers-color-scheme: light)").matches;
    var look = /^look:([a-z-]+)$/.exec(mode || "");
    if (look) d.setAttribute("data-look", look[1]);
    if (mode === "light" || (mode === "system" && sys) || (look && /^(light|sand|paper|mist|sage|blossom)$/.test(look[1]))) d.setAttribute("data-theme", "light");
    else if (mode === "amoled" || (look && /^(form-dark|amoled)$/.test(look[1]))) d.setAttribute("data-oled", "");
  } catch (e) {}
  var spectrum = true;
  try {
    var shared = JSON.parse(localStorage.getItem("nodemode_ui_settings") || "null");
    var tint = shared && typeof shared.accentColor === "string" ? shared.accentColor.toLowerCase() : "";
    if (localStorage.getItem("formportal-accent") !== "spectrum" && /^#[0-9a-f]{6}$/.test(tint)) {
      var n = parseInt(tint.slice(1), 16);
      var lin = function (c) {
        var s = c / 255;
        return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
      };
      var lum = 0.2126 * lin((n >> 16) & 255) + 0.7152 * lin((n >> 8) & 255) + 0.0722 * lin(n & 255);
      d.style.setProperty("--accent-color", tint);
      d.style.setProperty("--accent-color-dim", tint + "33");
      d.style.setProperty("--accent-color-hover", "color-mix(in srgb, " + tint + " 82%, #ffffff)");
      d.style.setProperty("--text-on-accent", (lum + 0.05) / 0.05 >= 1.05 / (lum + 0.05) ? "#000000" : "#ffffff");
      spectrum = false;
    }
  } catch (e) {}
  if (spectrum) d.setAttribute("data-accent", "spectrum");
  if ("__TAURI_INTERNALS__" in window && navigator.userAgent.indexOf("Mac") >= 0) d.classList.add("has-overlay-titlebar");
  try {
    var zoom = Number(localStorage.getItem("formai.uiScale"));
    if (!("__TAURI_INTERNALS__" in window) && zoom >= 0.5 && zoom <= 2 && zoom !== 1) d.style.setProperty("zoom", String(Math.round(zoom * 100) / 100));
  } catch (e) {}
  try {
    var side = Number(localStorage.getItem("formportal.side"));
    if (side >= 180 && side <= 360) d.style.setProperty("--side-w", Math.round(side) + "px");
    if (localStorage.getItem("formportal.rail") === "mini") d.setAttribute("data-rail", "mini");
  } catch (e) {}
  try {
    var last = localStorage.getItem("formportal-last");
    var places = ["apps", "updates", "files", "fonts", "stock", "extensions", "benchmarks", "learn"];
    if (localStorage.getItem("formportal-open") === "last" && places.indexOf(last) >= 0 && !/[?&]link=/.test(location.search)) d.setAttribute("data-launch", last);
  } catch (e) {}
})();
