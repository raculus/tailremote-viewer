/// JavaScript snippets injected into the viewer page via WebView2.
/// They mirror the macOS WKWebView bridge using `window.chrome.webview.postMessage`.

pub const DISPATCH_FUNCTION: &str = r#"(function(p){var s=document.getElementById('stage'),a=document.activeElement,t;if(s){if(!(a&&s.contains(a))){try{s.focus({preventScroll:true});}catch(e){}a=document.activeElement;}t=(a&&s.contains(a))?a:s;}else{t=a||document.body;}if(!t)return;t.dispatchEvent(new KeyboardEvent(p.type,{code:p.code,key:p.key,keyCode:p.keyCode,which:p.keyCode,location:p.location,repeat:p.repeat,metaKey:p.meta,ctrlKey:p.ctrl,altKey:p.alt,shiftKey:p.shift,modifierCapsLock:p.caps,bubbles:true,cancelable:true,composed:true}));})"#;

pub const FOCUS_LOGIN_SCRIPT: &str = r#"
(function () {
  var f = document.getElementById('authToken');
  if (!f) return 'no field';
  f.focus();
  var a = document.activeElement, style = getComputedStyle(f);
  return 'active=' + (a ? (a.id || a.tagName) : 'none') + ' hasFocus=' + document.hasFocus() +
    ' disabled=' + f.disabled + ' readOnly=' + f.readOnly + ' inert=' + !!f.closest('[inert]') +
    ' pointerEvents=' + style.pointerEvents;
})()
"#;

pub const BLUR_LOGIN_SCRIPT: &str = r#"
(function () {
  var f = document.getElementById('authToken');
  if (f && document.activeElement === f) f.blur();
})()
"#;

/// Bridges `navigator.clipboard.writeText` and `readText` through the host app
/// using `window.chrome.webview.postMessage`.
pub const CLIPBOARD_SCRIPT: &str = r#"
(function () {
  var wv = window.chrome && window.chrome.webview;
  if (!wv) return;
  var pending = Object.create(null);
  var nextId = 1;
  wv.addEventListener('message', function (ev) {
    var msg = ev.data;
    if (!msg || msg.kind !== 'clipboardReadReply') return;
    var entry = pending[msg.id];
    if (!entry) return;
    delete pending[msg.id];
    if (msg.error) entry.reject(new DOMException(msg.error, 'NotAllowedError'));
    else entry.resolve(typeof msg.text === 'string' ? msg.text : '');
  });
  var writeText = function (text) {
    try { wv.postMessage({ kind: 'clipboardWrite', text: String(text) }); } catch (e) {}
    return Promise.resolve();
  };
  var readText = function () {
    return new Promise(function (resolve, reject) {
      var id = nextId++;
      pending[id] = { resolve: resolve, reject: reject };
      try {
        wv.postMessage({ kind: 'clipboardRead', id: id });
      } catch (e) {
        delete pending[id];
        reject(new DOMException('Clipboard read failed', 'NotAllowedError'));
      }
      setTimeout(function () {
        if (pending[id]) {
          delete pending[id];
          reject(new DOMException('Clipboard read timed out', 'NotAllowedError'));
        }
      }, 3000);
    });
  };
  try {
    if (navigator.clipboard) {
      Object.defineProperty(navigator.clipboard, 'writeText', { value: writeText, configurable: true });
      Object.defineProperty(navigator.clipboard, 'readText', { value: readText, configurable: true });
      Object.defineProperty(navigator.clipboard, 'read', { value: undefined, configurable: true });
    } else {
      Object.defineProperty(navigator, 'clipboard', { value: { writeText: writeText, readText: readText }, configurable: true });
    }
  } catch (e) {}
})();
"#;

/// Reports whether the remote screen or sign-in form is shown.
pub const STATE_SCRIPT: &str = r#"
(function () {
  var wv = window.chrome && window.chrome.webview;
  if (!wv) return;
  var last = null;
  function shown(el) { return !!el && !el.hidden; }
  function report() {
    var viewer = document.getElementById('viewer');
    var connection = document.getElementById('connection');
    var auth = document.getElementById('authForm');
    var login = shown(connection) && shown(auth);
    var remote = shown(viewer) && !login;
    var state = remote + ':' + login;
    if (state === last) return;
    last = state;
    try { wv.postMessage({ kind: 'state', remote: remote, login: login }); } catch (e) {}
  }
  // Same #softKeyboard guard as macOS so hidden field cannot steal focus from login.
  function guardSoftKeyboard() {
    var field = document.getElementById('softKeyboard');
    if (!field || field.__trvGuarded || typeof field.setSelectionRange !== 'function') return;
    field.__trvGuarded = true;
    var original = field.setSelectionRange;
    field.setSelectionRange = function () {
      if (document.activeElement !== field) return;
      return original.apply(field, arguments);
    };
  }
  function init() {
    guardSoftKeyboard();
    report();
    if (document.documentElement) {
      new MutationObserver(function () {
        guardSoftKeyboard();
        report();
      }).observe(document.documentElement, {
        subtree: true, attributes: true, attributeFilter: ['hidden', 'id']
      });
    }
  }
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init, { once: true });
  } else {
    init();
  }
})();
"#;

/// Monitors WebRTC inbound video stats, logs progress, and triggers keyframe/play recovery.
pub const STREAM_MONITOR_SCRIPT: &str = r#"
(() => {
  const wv = window.chrome?.webview;
  const proto = window.RTCPeerConnection?.prototype;
  if (!wv || !proto) return;
  const log = line => { try { wv.postMessage({ kind: 'stats', line }); } catch {} };
  const fmt = (n, scale = 1) => Number.isFinite(n) ? Math.round(n * scale) / scale : '-';
  const delta = (a, b) => Number.isFinite(a) && Number.isFinite(b) && a >= b ? a - b : null;
  let active = null, serial = 0, lastTick = performance.now();

  function input(event) {
    const stage = document.getElementById('stage');
    if (active && stage?.contains(event.target)) active.inputAt = performance.now();
  }
  for (const name of ['keydown', 'pointerdown', 'wheel']) {
    window.addEventListener(name, input, {capture: true, passive: true});
  }

  function reset(s, why) {
    if (s.gap) s.log('reset reason=' + why + ' gap=' + s.gap);
    s.prev = null;
    s.gap = '';
    s.inputAt = -Infinity;
    s.epoch++;
  }
  function unwatch(s) {
    if (s.callback != null) s.el.cancelVideoFrameCallback?.(s.callback);
    s.callback = null;
    s.events?.abort();
    s.events = null;
    s.el = s.stream = s.track = null;
  }
  function watch(s, el, stream, track) {
    unwatch(s);
    reset(s, 'track-change');
    s.el = el;
    s.stream = stream;
    s.track = track;
    s.started = false;
    s.clockMoved = false;
    s.nextPlay = 0;
    s.nextKey = 0;
    if (!track) return;
    const events = s.events = new AbortController();
    const observe = event => {
      s.log('event=' + event.type + ' ready=' + el.readyState + ' paused=' + el.paused +
            ' mutedTrack=' + track.muted + ' state=' + track.readyState);
    };
    for (const name of ['playing', 'waiting', 'stalled', 'pause', 'emptied', 'error', 'resize']) {
      el.addEventListener(name, observe, {signal: events.signal});
    }
    for (const name of ['mute', 'unmute', 'ended']) {
      track.addEventListener(name, observe, {signal: events.signal});
    }
    watchFrames(s);
    s.log('attached rvfc=' + (s.callback != null) + ' audioTracks=' + stream.getAudioTracks().length);
  }

  function watchFrames(s) {
    const {el, events} = s;
    if (s.callback != null) el.cancelVideoFrameCallback?.(s.callback);
    s.frames = s.lastFrame = s.callback = s.mediaTime = s.rtp = null;
    if (typeof el.requestVideoFrameCallback === 'function') {
      const onFrame = (time, meta) => {
        if (s.events !== events) return;
        s.lastFrame = time;
        s.mediaTime = meta.mediaTime;
        s.rtp = meta.rtpTimestamp;
        s.frames = meta.presentedFrames > 0 ? meta.presentedFrames : (s.frames ?? 0) + 1;
        s.callback = el.requestVideoFrameCallback(onFrame);
      };
      s.callback = el.requestVideoFrameCallback(onFrame);
    }
  }

  function valid(s) {
    return active === s && s.pc.connectionState === 'connected' && !document.hidden &&
      s.track?.readyState === 'live' && s.el.srcObject === s.stream &&
      s.stream.getVideoTracks()[0] === s.track && document.getElementById('screen') === s.el &&
      document.getElementById('connection')?.hidden === true;
  }

  function keyframe(s, now, reason) {
    if (now < s.nextKey) return;
    if (s.channel.readyState !== 'open' || s.channel.bufferedAmount > 65536) {
      s.log('keyframe deferred input=' + s.channel.readyState + ' buffered=' + s.channel.bufferedAmount);
      return;
    }
    s.nextKey = now + 5000;
    try {
      s.channel.send('request-keyframe');
      s.log('ACTION request-keyframe reason=' + reason);
    } catch (e) { s.log('keyframe error=' + e.name); }
  }

  function resumePaused(s, now) {
    if (!s.el.paused || now < s.nextPlay) return;
    s.nextPlay = now + 5000;
    s.log('ACTION play reason=' + s.gap);
    s.el.play().catch(e => s.log('play error=' + e.name));
  }

  function check(s, now, prev, dd, df, db, dp) {
    const recentInput = s.inputAt > now - 3500;
    let gap = '';
    if (s.el.currentTime > prev.clock) s.clockMoved = true;
    if (s.el.paused) gap = 'PAUSED';
    else if (dp > 0) gap = '';
    else if (dd > 0 && dp === 0) gap = 'PRESENT-GAP';
    else if (dd > 0 && s.frames == null && s.clockMoved && s.el.currentTime === prev.clock) gap = 'CLOCK-GAP';
    else if (dd === 0 && df > 0) gap = 'DECODE-GAP';
    else if (dd === 0 && db > 0) gap = 'FRAME-GAP';
    else if (dd === 0 && db === 0 && recentInput) gap = 'NO-MEDIA';

    if (!gap) {
      if (s.gap && (dp > 0 || (s.callback == null && dd > 0))) {
        s.log('RESUMED after=' + s.gap + ' ms=' + Math.round(now - s.since) +
              ' evidence=' + (dp > 0 ? 'presentation' : 'decode'));
        s.gap = '';
      } else if (s.gap && db === 0 && !recentInput) {
        s.log('quiet after=' + s.gap + ' recovery=unconfirmed');
        s.gap = '';
      }
      return;
    }
    if (gap !== s.gap) {
      s.gap = gap;
      s.since = prev.time;
      s.log('GAP ' + gap + ' recentInput=' + recentInput);
    }
    if (now - s.since < 1500 || !valid(s)) return;
    if (gap === 'PAUSED') {
      resumePaused(s, now);
    } else if (gap !== 'PRESENT-GAP' && gap !== 'CLOCK-GAP') {
      keyframe(s, now, gap);
    }
  }

  function sample(s, report) {
    const now = performance.now();
    const {pc, channel, el, track} = s;
    let v, pair, audio;
    report.forEach(r => {
      if (r.type === 'inbound-rtp' && (r.kind || r.mediaType) === 'video' &&
          (!r.trackIdentifier || r.trackIdentifier === track.id)) v = r;
      if (r.type === 'inbound-rtp' && (r.kind || r.mediaType) === 'audio') audio = r;
      if (r.type === 'candidate-pair' && r.state === 'succeeded' && (r.nominated || r.selected)) pair = r;
    });
    if (!v) {
      s.log('no inbound video stats');
      reset(s, 'no-stats');
      return;
    }
    const prev = s.prev;
    if (prev && prev.id === v.id && v.timestamp <= prev.stamp) {
      s.log('stale stats ageMs=' + fmt(now - prev.time));
      return;
    }
    const current = {id:v.id, stamp:v.timestamp, time:now, d:v.framesDecoded,
                     f:v.framesReceived, b:v.bytesReceived, p:s.frames, clock:el.currentTime};
    const dt = now - prev?.time;
    const dd = delta(current.d, prev?.d), df = delta(current.f, prev?.f);
    const db = delta(current.b, prev?.b), dp = delta(current.p, prev?.p);
    const rate = n => n == null ? '-' : fmt(n * 1000 / dt, 10);
    const candidate = id => report.get(id)?.candidateType || '?';
    const quality = el.getVideoPlaybackQuality?.();
    const receiver = pc.getReceivers().find(r => r.track === track);
    const target = receiver?.jitterBufferTarget;
    const targetMs = target === null ? 'auto' : fmt(target);
    s.log(pc.connectionState + ' ice=' + pc.iceConnectionState + ' input=' + channel.readyState +
      ' buffered=' + channel.bufferedAmount + ' recentInput=' + (now - s.inputAt < 3500) +
      ' codec=' + (report.get(v.codecId)?.mimeType || '?') + ' size=' + el.videoWidth + 'x' + el.videoHeight +
      ' jitterTargetMs=' + targetMs + ' dtMs=' + fmt(dt) + ' fps=' + rate(dd) + ' shown=' + rate(dp) +
      ' bytes=' + fmt(current.b) + ' deltaBytes=' + fmt(db) + ' received=' + fmt(current.f) +
      ' decoded=' + fmt(current.d) + ' keyframes=' + fmt(v.keyFramesDecoded) +
      ' dropped=' + fmt(v.framesDropped) + ' presented=' + fmt(s.frames) +
      ' frameAgeMs=' + (s.lastFrame == null ? '-' : fmt(now - s.lastFrame)) +
      ' playerFrames=' + fmt(quality?.totalVideoFrames) + ' playerDrops=' + fmt(quality?.droppedVideoFrames) +
      ' rendered=' + fmt(v.framesRendered) + ' emitted=' + fmt(v.jitterBufferEmittedCount) +
      ' audioEmitted=' + fmt(audio?.jitterBufferEmittedCount) + ' audioSamples=' + fmt(audio?.totalSamplesReceived) +
      ' frameTime=' + fmt(s.mediaTime,1000) + ' frameRtp=' + fmt(s.rtp) +
      ' clock=' + fmt(el.currentTime,1000) + ' ready=' + el.readyState + ' paused=' + el.paused +
      ' trackMuted=' + track.muted + ' audioMuted=' + el.muted +
      ' freezes=' + fmt(v.freezeCount) + '/' + fmt(v.totalFreezesDuration,100) + 's' +
      ' lost=' + fmt(v.packetsLost) + ' jitter=' + fmt(v.jitter,1000) +
      ' nack=' + fmt(v.nackCount) + ' pli=' + fmt(v.pliCount) + ' fir=' + fmt(v.firCount) +
      ' rtt=' + fmt(pair?.currentRoundTripTime,1000) +
      ' path=' + (pair ? candidate(pair.localCandidateId) + '>' + candidate(pair.remoteCandidateId) : '-') +
      ' hidden=' + document.hidden + ' focus=' + document.hasFocus());
    if (!s.started && el.readyState >= 2 && el.videoWidth && !el.paused) s.started = true;
    if (s.started && prev && prev.id === v.id && dt < 2500 && valid(s)) {
      check(s, now, prev, dd, df, db, dp);
      if (dd > 0) s.inputAt = -Infinity;
    } else if (s.gap) reset(s, 'baseline');
    s.prev = current;
  }

  async function tick(s) {
    const now = performance.now();
    if (now - lastTick > 2500) s.log('timer gapMs=' + fmt(now - lastTick));
    lastTick = now;
    if (s.pc.connectionState !== 'connected' || document.hidden) return;
    const el = document.getElementById('screen');
    const stream = el?.srcObject;
    const track = stream?.getVideoTracks?.()[0];
    if (track !== s.track || stream !== s.stream || el !== s.el) {
      if (track && !s.pc.getReceivers().some(r => r.track === track)) {
        if (!s.waitingForReceiver) s.log('waiting for matching video receiver');
        s.waitingForReceiver = true;
        return;
      }
      s.waitingForReceiver = false;
      watch(s, el, stream, track);
    }
    if (!valid(s)) {
      if (s.prev) reset(s, 'inactive');
      return;
    }
    if (s.pending && now - s.pending.time < 3000) return;
    if (s.pending) s.log('stats timeout');
    const pending = s.pending = {time: now, epoch: s.epoch};
    try {
      const report = await s.pc.getStats();
      if (s.pending === pending && s.epoch === pending.epoch && valid(s)) sample(s, report);
    } finally {
      if (s.pending === pending) s.pending = null;
    }
  }

  window.addEventListener('trv-refresh-video', () => {
    const s = active;
    if (!s || !valid(s)) { log('manual refresh skipped: no active video'); return; }
    const now = performance.now();
    s.log('manual refresh previousGap=' + (s.gap || 'none'));
    s.gap = 'MANUAL';
    s.since = now;
    resumePaused(s, now);
    keyframe(s, now, 'MANUAL');
  });

  const create = proto.createDataChannel;
  proto.createDataChannel = function (...args) {
    const channel = create.apply(this, args);
    if (channel.label !== 'input') return channel;
    if (active) unwatch(active);
    const id = ++serial;
    const s = active = {pc:this, channel, epoch:0, log:line => log('pc' + id + ' ' + line)};
    reset(s, 'open');
    s.log('monitor started');
    this.addEventListener('connectionstatechange', () => {
      if (active !== s) return;
      s.log('state=' + this.connectionState + ' ice=' + this.iceConnectionState);
      reset(s, 'connection');
    });
    return channel;
  };
  document.addEventListener('visibilitychange', () => {
    if (!active) return;
    active.log('visibility=' + document.visibilityState);
    reset(active, 'visibility');
  });
  setInterval(() => {
    if (!active) { lastTick = performance.now(); return; }
    if (active.pc.connectionState === 'closed') {
      active.log('closed');
      unwatch(active);
      active = null;
      return;
    }
    tick(active).catch(e => log('monitor error=' + e.name));
  }, 1000);
  log('monitor ready intervalMs=1000 policy=chromium-webview2 keepSource=true');
})();
"#;
