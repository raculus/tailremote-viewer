/// Built-in dark minimal launcher UI displayed via WebView2 `NavigateToString`.
/// Visual style: frameless dark surface, status pill, rounded host/device cards,
/// blue monitor icon badge, amber action link, and compact footer bar.
pub const LAUNCHER_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>TailRemote Viewer</title>
<style>
  :root {
    --bg: #1e1e1e;
    --surface: #262626;
    --surface-hover: #2d2d2d;
    --border: #3a3a3a;
    --border-strong: #4a4a4a;
    --text: #f0f0f0;
    --text-muted: #9a9a9a;
    --text-dim: #737373;
    --pill-bg: #2a3441;
    --pill-text: #8ea6c1;
    --pill-dot: #6f86a0;
    --pill-ok-bg: #1d352a;
    --pill-ok-text: #6fd39e;
    --pill-ok-dot: #38b778;
    --pill-err-bg: #3b2424;
    --pill-err-text: #e89090;
    --pill-err-dot: #e05a5a;
    --accent-bg: #243b5a;
    --accent-fg: #4da6ff;
    --blue: #3b82f6;
    --blue-hover: #2563eb;
    --amber: #f59e0b;
    --divider: #2e2e2e;
  }

  * { box-sizing: border-box; margin: 0; padding: 0; }

  html, body {
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: var(--bg);
    color: var(--text);
    font-family: "Segoe UI Variable", "Segoe UI", "Malgun Gothic", sans-serif;
    font-size: 13px;
    user-select: none;
    -webkit-font-smoothing: antialiased;
  }

  .app {
    display: flex;
    flex-direction: column;
    height: 100vh;
    background: var(--bg);
    border: 1px solid #303030;
  }

  /* Custom draggable titlebar */
  .titlebar {
    height: 46px;
    padding: 0 12px 0 18px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-shrink: 0;
  }

  .drag-region {
    flex: 1;
    height: 100%;
    display: flex;
    align-items: center;
    cursor: default;
  }

  .win-controls {
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .win-btn {
    width: 34px;
    height: 30px;
    border: none;
    background: transparent;
    color: #b5b5b5;
    border-radius: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: background 120ms ease, color 120ms ease;
  }

  .win-btn:hover { background: rgba(255, 255, 255, 0.08); color: #ffffff; }
  .win-btn.close:hover { background: #c42b1c; color: #ffffff; }

  /* Main content */
  .content {
    flex: 1;
    min-height: 0;
    padding: 4px 20px 16px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    overflow: hidden;
  }

  .section-label {
    font-size: 12px;
    color: var(--text-muted);
    margin-bottom: 8px;
    padding-left: 2px;
    font-weight: 500;
  }

  .card {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 14px 16px;
  }

  .connect-card {
    display: flex;
    align-items: center;
    gap: 14px;
  }

  .icon-badge {
    width: 40px;
    height: 40px;
    border-radius: 10px;
    background: var(--accent-bg);
    color: var(--accent-fg);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .connect-fields {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .connect-title {
    font-size: 14px;
    font-weight: 600;
    color: var(--text);
    line-height: 1.2;
  }

  .input-row {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  .host-input {
    flex: 1;
    min-width: 0;
    height: 30px;
    padding: 0 10px;
    border-radius: 7px;
    border: 1px solid #3c3c3c;
    background: #1b1b1b;
    color: var(--text);
    font-family: inherit;
    font-size: 12.5px;
    outline: none;
    user-select: text;
    transition: border-color 120ms ease;
  }

  .host-input::placeholder { color: var(--text-dim); }
  .host-input:focus { border-color: var(--blue); }

  .connect-btn {
    height: 30px;
    padding: 0 14px;
    border: none;
    border-radius: 7px;
    background: var(--blue);
    color: #ffffff;
    font-family: inherit;
    font-size: 12.5px;
    font-weight: 600;
    cursor: pointer;
    flex-shrink: 0;
    transition: background 120ms ease;
  }

  .connect-btn:hover { background: var(--blue-hover); }

  .devices-card {
    padding: 8px;
    flex: 1;
    min-height: 84px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .devices-card::-webkit-scrollbar { width: 6px; }
  .devices-card::-webkit-scrollbar-thumb { background: #3f3f3f; border-radius: 999px; }

  .empty-state {
    flex: 1;
    min-height: 58px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
    font-size: 12.5px;
    line-height: 1.5;
    word-break: keep-all;
    text-align: center;
    padding: 12px 16px;
  }

  .error-banner {
    display: none;
    margin-top: 6px;
    font-size: 11.5px;
    color: var(--pill-err-text);
    line-height: 1.35;
  }
  .error-banner.show { display: block; }

  .device-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 9px 11px;
    border-radius: 8px;
    cursor: pointer;
    transition: background 120ms ease;
  }

  .device-row:hover { background: var(--surface-hover); }

  .device-info {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    flex: 1;
  }

  .device-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #55687d;
    flex-shrink: 0;
  }

  .device-host {
    font-size: 13px;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .device-meta {
    font-size: 11.5px;
    color: var(--text-dim);
    flex-shrink: 0;
  }

  .remove-btn {
    width: 22px;
    height: 22px;
    border: none;
    border-radius: 5px;
    background: transparent;
    color: var(--text-dim);
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    opacity: 0;
    transition: opacity 120ms ease, background 120ms ease, color 120ms ease;
  }

  .device-row:hover .remove-btn { opacity: 1; }
  .remove-btn:hover { background: rgba(255, 255, 255, 0.1); color: #f0f0f0; }

  /* Footer */
  .footer {
    height: 46px;
    padding: 0 20px;
    border-top: 1px solid var(--divider);
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-shrink: 0;
    font-size: 12px;
  }

  .footer-left {
    display: flex;
    align-items: center;
    gap: 16px;
  }

  .version {
    color: var(--text-dim);
    font-variant-numeric: tabular-nums;
  }

  .link-btn {
    border: none;
    background: transparent;
    color: var(--amber);
    font-family: inherit;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    padding: 2px 0;
  }
  .link-btn:hover { text-decoration: underline; }

  .lang-select {
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text-muted);
    font-family: inherit;
    font-size: 11px;
    font-weight: 500;
    padding: 3px 8px;
    border-radius: 6px;
    cursor: pointer;
    outline: none;
    transition: background 120ms ease, color 120ms ease, border-color 120ms ease;
  }
  .lang-select:hover, .lang-select:focus {
    background: var(--surface-hover);
    color: var(--text);
    border-color: var(--border-strong);
  }

  /* Invisible frameless resize handles */
  .resize-handle { position: fixed; z-index: 50; }
  .resize-n  { top: 0; left: 8px; right: 8px; height: 5px; cursor: ns-resize; }
  .resize-s  { bottom: 0; left: 8px; right: 8px; height: 5px; cursor: ns-resize; }
  .resize-w  { top: 8px; bottom: 8px; left: 0; width: 5px; cursor: ew-resize; }
  .resize-e  { top: 8px; bottom: 8px; right: 0; width: 5px; cursor: ew-resize; }
  .resize-nw { top: 0; left: 0; width: 10px; height: 10px; cursor: nwse-resize; }
  .resize-ne { top: 0; right: 0; width: 10px; height: 10px; cursor: nesw-resize; }
  .resize-sw { bottom: 0; left: 0; width: 10px; height: 10px; cursor: nesw-resize; }
  .resize-se { bottom: 0; right: 0; width: 10px; height: 10px; cursor: nwse-resize; }
</style>
</head>
<body>
<div class="resize-handle resize-n" data-edge="top"></div>
<div class="resize-handle resize-s" data-edge="bottom"></div>
<div class="resize-handle resize-w" data-edge="left"></div>
<div class="resize-handle resize-e" data-edge="right"></div>
<div class="resize-handle resize-nw" data-edge="topLeft"></div>
<div class="resize-handle resize-ne" data-edge="topRight"></div>
<div class="resize-handle resize-sw" data-edge="bottomLeft"></div>
<div class="resize-handle resize-se" data-edge="bottomRight"></div>
<div class="app">
  <div class="titlebar">
    <div class="drag-region" id="dragRegion"></div>
    <div class="win-controls">
      <button class="win-btn" id="minBtn" title="Minimize" aria-label="Minimize">
        <svg width="11" height="11" viewBox="0 0 11 11"><path d="M1 5.5h9" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/></svg>
      </button>
      <button class="win-btn close" id="closeBtn" title="Close" aria-label="Close">
        <svg width="11" height="11" viewBox="0 0 11 11"><path d="M1.5 1.5l8 8M9.5 1.5l-8 8" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/></svg>
      </button>
    </div>
  </div>

  <div class="content">
    <div>
      <div class="section-label" id="sectionConnectLabel">Connect to Host</div>
      <div class="card connect-card">
        <div class="icon-badge" aria-hidden="true">
          <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <rect x="2" y="3" width="20" height="14" rx="2" ry="2"></rect>
            <line x1="8" y1="21" x2="16" y2="21"></line>
            <line x1="12" y1="17" x2="12" y2="21"></line>
          </svg>
        </div>
        <div class="connect-fields">
          <div class="connect-title" id="remoteComputerTitle">Remote Computer</div>
          <div class="input-row">
            <input id="hostInput" class="host-input" type="text" placeholder="device.your-tailnet.ts.net" spellcheck="false" autocomplete="off" />
            <button id="connectBtn" class="connect-btn" type="button">Connect</button>
          </div>
          <div id="errorBanner" class="error-banner"></div>
        </div>
      </div>
    </div>

    <div style="display:flex;flex-direction:column;flex:1;min-height:0;">
      <div class="section-label" id="sectionDevicesLabel">My Devices</div>
      <div class="card devices-card" id="devicesList">
        <div class="empty-state">No recent devices. Enter a host address above.</div>
      </div>
    </div>
  </div>

  <div class="footer">
    <div class="footer-left">
      <span class="version" id="versionText">v0.1.0</span>
      <button class="link-btn" id="logsBtn" type="button">Logs folder</button>
    </div>
    <select class="lang-select" id="langSelect" aria-label="Language"></select>
  </div>
</div>

<script>
(function () {
  const wv = window.chrome && window.chrome.webview;
  const post = (msg) => { if (wv) wv.postMessage(msg); };

  const dragRegion = document.getElementById('dragRegion');
  const minBtn = document.getElementById('minBtn');
  const closeBtn = document.getElementById('closeBtn');
  const sectionConnectLabel = document.getElementById('sectionConnectLabel');
  const remoteComputerTitle = document.getElementById('remoteComputerTitle');
  const hostInput = document.getElementById('hostInput');
  const connectBtn = document.getElementById('connectBtn');
  const sectionDevicesLabel = document.getElementById('sectionDevicesLabel');
  const devicesList = document.getElementById('devicesList');
  const versionText = document.getElementById('versionText');
  const logsBtn = document.getElementById('logsBtn');
  const langSelect = document.getElementById('langSelect');
  const errorBanner = document.getElementById('errorBanner');

  let strings = {
    minimize: 'Minimize',
    close: 'Close',
    sectionConnect: 'Connect to Host',
    remoteComputer: 'Remote Computer',
    connect: 'Connect',
    sectionDevices: 'My Devices',
    emptyDevices: 'No recent devices. Enter a host address above.',
    logsFolder: 'Logs folder',
    enterHost: 'Enter a host address.',
    removeFromList: 'Remove from list',
    languageLabel: 'Language',
  };

  function applyStrings(lang, next, languages) {
    if (lang) document.documentElement.lang = lang;
    if (next) strings = next;
    minBtn.title = strings.minimize;
    minBtn.setAttribute('aria-label', strings.minimize);
    closeBtn.title = strings.close;
    closeBtn.setAttribute('aria-label', strings.close);
    sectionConnectLabel.textContent = strings.sectionConnect;
    remoteComputerTitle.textContent = strings.remoteComputer;
    connectBtn.textContent = strings.connect;
    sectionDevicesLabel.textContent = strings.sectionDevices;
    logsBtn.textContent = strings.logsFolder;
    langSelect.setAttribute('aria-label', strings.languageLabel || 'Language');
    if (Array.isArray(languages) && languages.length > 0) {
      langSelect.innerHTML = '';
      languages.forEach((opt) => {
        const el = document.createElement('option');
        el.value = opt.code;
        el.textContent = opt.name;
        if (opt.code === lang) el.selected = true;
        langSelect.appendChild(el);
      });
    }
  }

  dragRegion.addEventListener('mousedown', (e) => {
    if (e.button === 0) post({ kind: 'launcherDrag' });
  });
  document.querySelectorAll('.resize-handle').forEach((el) => {
    el.addEventListener('mousedown', (e) => {
      if (e.button !== 0) return;
      e.preventDefault();
      post({ kind: 'launcherResize', edge: el.dataset.edge });
    });
  });
  minBtn.addEventListener('click', () => post({ kind: 'launcherMinimize' }));
  closeBtn.addEventListener('click', () => post({ kind: 'launcherClose' }));
  logsBtn.addEventListener('click', () => post({ kind: 'launcherOpenLogs' }));
  langSelect.addEventListener('change', () => {
    post({ kind: 'launcherSetLanguage', lang: langSelect.value });
  });

  function submit() {
    const raw = hostInput.value.trim();
    if (!raw) {
      showError(strings.enterHost);
      hostInput.focus();
      return;
    }
    showError('');
    post({ kind: 'launcherConnect', url: raw });
  }

  connectBtn.addEventListener('click', submit);
  hostInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') submit();
  });

  function showError(msg) {
    if (msg) {
      errorBanner.textContent = msg;
      errorBanner.classList.add('show');
    } else {
      errorBanner.textContent = '';
      errorBanner.classList.remove('show');
    }
  }

  function formatHost(origin) {
    try {
      const u = new URL(origin);
      return u.port && u.port !== '7443' ? `${u.hostname}:${u.port}` : u.hostname;
    } catch {
      return origin;
    }
  }

  function renderDevices(hosts) {
    devicesList.innerHTML = '';
    if (!hosts || hosts.length === 0) {
      const empty = document.createElement('div');
      empty.className = 'empty-state';
      empty.textContent = strings.emptyDevices;
      devicesList.appendChild(empty);
      return;
    }
    hosts.forEach((origin) => {
      const row = document.createElement('div');
      row.className = 'device-row';

      const info = document.createElement('div');
      info.className = 'device-info';

      const dot = document.createElement('span');
      dot.className = 'device-dot';

      const host = document.createElement('span');
      host.className = 'device-host';
      host.textContent = formatHost(origin);

      info.appendChild(dot);
      info.appendChild(host);

      const meta = document.createElement('span');
      meta.className = 'device-meta';
      meta.textContent = strings.connect;

      const rm = document.createElement('button');
      rm.className = 'remove-btn';
      rm.type = 'button';
      rm.title = strings.removeFromList;
      rm.innerHTML = '<svg width="10" height="10" viewBox="0 0 11 11"><path d="M2 2l7 7M9 2l-7 7" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/></svg>';
      rm.addEventListener('click', (e) => {
        e.stopPropagation();
        post({ kind: 'launcherRemoveRecent', origin });
      });

      row.addEventListener('click', () => {
        hostInput.value = origin;
        post({ kind: 'launcherConnect', url: origin });
      });

      row.appendChild(info);
      row.appendChild(meta);
      row.appendChild(rm);
      devicesList.appendChild(row);
    });
  }

  if (wv) {
    wv.addEventListener('message', (ev) => {
      const msg = ev.data;
      if (!msg || msg.kind !== 'launcherInit') return;
      applyStrings(msg.lang, msg.strings, msg.languages);
      if (msg.version) versionText.textContent = 'v' + msg.version;
      if (typeof msg.lastInput === 'string' && !hostInput.value) {
        hostInput.value = msg.lastInput;
      }
      renderDevices(msg.recentHosts || []);
      if (msg.error) {
        showError(msg.error);
      } else {
        showError('');
      }
      hostInput.focus();
    });
  }

  post({ kind: 'launcherReady' });
})();
</script>
</body>
</html>
"##;
