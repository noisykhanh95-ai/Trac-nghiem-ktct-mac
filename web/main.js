// Lớp keo mỏng giữa trình duyệt và Rust/WebAssembly.
// Mọi trạng thái, chấm điểm và HTML giao diện đều do Rust (src/) tạo ra;
// tệp này chỉ: nạp app.wasm, chuyển thao tác (click/phím) vào Rust, gắn HTML ra trang,
// và lưu dữ liệu vào localStorage.
(function () {
  "use strict";
  const STORAGE_KEY = "trac-nghiem-ktct-mac:v1";
  const root = document.getElementById("app");
  const enc = new TextEncoder();
  const dec = new TextDecoder();
  let w = null;

  function send(str) {
    const bytes = enc.encode(str);
    const ptr = w.alloc(bytes.length);
    new Uint8Array(w.memory.buffer, ptr, bytes.length).set(bytes);
    return [ptr, bytes.length];
  }

  function readOut() {
    return dec.decode(new Uint8Array(w.memory.buffer, w.out_ptr(), w.out_len()));
  }

  function load() {
    try { return localStorage.getItem(STORAGE_KEY) || ""; } catch (e) { return ""; }
  }

  function persist() {
    if (w.app_storage()) {
      try { localStorage.setItem(STORAGE_KEY, readOut()); } catch (e) { /* chế độ riêng tư */ }
    }
  }

  function render(scrollTop) {
    w.app_view();
    root.innerHTML = readOut();
    persist();
    if (scrollTop) window.scrollTo(0, 0);
  }

  function dispatch(action) {
    const [ptr, len] = send(action);
    const r = w.app_dispatch(ptr, len, Date.now());
    if (r !== 0) render(r === 3);
    return r;
  }

  root.addEventListener("click", function (e) {
    const el = e.target.closest("[data-act]");
    if (!el || el.disabled || !root.contains(el)) return;
    e.preventDefault();
    dispatch(el.getAttribute("data-act"));
  });

  document.addEventListener("keydown", function (e) {
    if (!w || e.ctrlKey || e.metaKey || e.altKey) return;
    const t = e.target;
    if (t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA")) return;
    // Để Enter/Space hoạt động bình thường khi đang focus vào một nút.
    if ((e.key === "Enter" || e.key === " ") && t && t.tagName === "BUTTON") return;
    const [ptr, len] = send("key:" + e.key);
    const r = w.app_dispatch(ptr, len, Date.now());
    if (r !== 0) { e.preventDefault(); render(r === 3); }
  });

  function tick() {
    const r = w.app_tick(Date.now());
    if (r === 2) { render(true); return; }
    if (r === 1) {
      const el = document.getElementById("timer");
      if (el) { w.app_timer_text(); el.textContent = readOut(); }
    }
  }

  async function start() {
    const url = "app.wasm?v=__BUILD__";
    let instance;
    try {
      if (WebAssembly.instantiateStreaming) {
        ({ instance } = await WebAssembly.instantiateStreaming(fetch(url), {}));
      } else {
        throw new Error("no streaming");
      }
    } catch (err) {
      const buf = await (await fetch(url)).arrayBuffer();
      ({ instance } = await WebAssembly.instantiate(buf, {}));
    }
    w = instance.exports;
    const [ptr, len] = send(load());
    const n = w.app_init(ptr, len, Date.now(), -new Date().getTimezoneOffset());
    if (n === 0) {
      root.innerHTML = '<p class="wrap error">Lỗi ngân hàng câu hỏi: ' + readOut().replace(/</g, "&lt;") + "</p>";
      return;
    }
    render(false);
    setInterval(tick, 1000);
  }

  start().catch(function (err) {
    root.innerHTML = '<div class="wrap error"><p>Không tải được ứng dụng WebAssembly.</p><pre>' +
      String(err).replace(/</g, "&lt;") + "</pre></div>";
  });
})();
