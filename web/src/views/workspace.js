import { getProject, saveProject } from '../storage.js';
import { goHome } from '../router.js';
import { createCanvasController } from '../canvas2d.js';
import {
  completeSource,
  createSession,
  destroySession,
  getCatalog,
  getDocs,
  lintSource,
  stepSession,
} from '../wasm.js';

const SPEEDS = [
  { steps: 1, delayMs: 250, label: 'Zeitlupe (4/s)' },
  { steps: 1, delayMs: 100, label: 'Langsam (10/s)' },
  { steps: 1, delayMs: 40, label: 'Gemütlich (25/s)' },
  { steps: 1, delayMs: 0, label: '1 Schritt / Bild' },
  { steps: 3, delayMs: 0, label: '3 Schritte / Bild' },
  { steps: 8, delayMs: 0, label: '8 Schritte / Bild' },
  { steps: 20, delayMs: 0, label: '20 Schritte / Bild' },
  { steps: 60, delayMs: 0, label: '60 Schritte / Bild' },
  { steps: 200, delayMs: 0, label: '200 Schritte / Bild' },
  { steps: 600, delayMs: 0, label: '600 Schritte / Bild' },
];

export function createWorkspaceView(rootEl, { controlsEl, providers, setStatus }) {
  const el = {
    titleBtn: document.getElementById('project-title-btn'),
    provider: document.getElementById('provider'),
    run: document.getElementById('run'),
    step: document.getElementById('step'),
    reset: document.getElementById('reset'),
    speed: document.getElementById('speed'),
    speedOut: document.getElementById('speed-out'),
    exportBtn: document.getElementById('export-eos'),
    gutter: document.getElementById('gutter'),
    editor: document.getElementById('editor'),
    acPopup: document.getElementById('ac-popup'),
    diagnostics: document.getElementById('diagnostics'),
    zoomOut: document.getElementById('zoom-out'),
    zoomIn: document.getElementById('zoom-in'),
    zoomReset: document.getElementById('zoom-reset'),
    counter: document.getElementById('counter'),
    canvas: document.getElementById('canvas'),
    tabObjects: document.getElementById('tab-objects'),
    tabCatalog: document.getElementById('tab-catalog'),
    tabDocs: document.getElementById('tab-docs'),
    panelObjects: document.getElementById('panel-objects'),
    panelCatalog: document.getElementById('panel-catalog'),
    panelDocs: document.getElementById('panel-docs'),
  };

  for (const p of providers) {
    const opt = document.createElement('option');
    opt.value = p.id;
    opt.textContent = p.name;
    el.provider.appendChild(opt);
  }

  const canvasCtrl = createCanvasController(el.canvas, {
    zoomInBtn: el.zoomIn,
    zoomOutBtn: el.zoomOut,
    zoomResetBtn: el.zoomReset,
  });

  let project = null;
  let sessionHandle = 0;
  let playing = false;
  let rafId = 0;
  let lastTickAt = 0;
  let lastState = null;
  let liveDiags = null;
  let saveTimer = 0;
  let lintTimer = 0;
  let acItems = [];
  let acIndex = 0;
  let editorEscape = false;

  function stopPlay() {
    playing = false;
    if (rafId) {
      cancelAnimationFrame(rafId);
      rafId = 0;
    }
    el.run.textContent = 'Start';
    el.run.setAttribute('aria-pressed', 'false');
  }

  function closeSession() {
    if (sessionHandle) {
      destroySession(sessionHandle);
      sessionHandle = 0;
    }
  }

  function renderGutter() {
    const lines = el.editor.value.split('\n').length;
    const curLine = lastState && lastState.line ? lastState.line : null;
    const diags = liveDiags ?? (lastState ? lastState.diagnostics : []);
    const diagByLine = new Map();
    for (const d of diags || []) {
      const prev = diagByLine.get(d.line);
      if (prev !== 'error') diagByLine.set(d.line, d.severity);
    }
    const frag = document.createDocumentFragment();
    for (let i = 1; i <= lines; i++) {
      const span = document.createElement('span');
      span.className = 'ln';
      if (i === curLine) span.classList.add('current');
      const sev = diagByLine.get(i);
      if (sev === 'error') span.classList.add('err');
      else if (sev === 'warning') span.classList.add('warn');
      span.textContent = String(i);
      frag.appendChild(span);
    }
    el.gutter.replaceChildren(frag);
    el.gutter.scrollTop = el.editor.scrollTop;
  }

  function jumpToLine(line) {
    const lines = el.editor.value.split('\n');
    let offset = 0;
    for (let i = 0; i < Math.min(line - 1, lines.length); i++) {
      offset += lines[i].length + 1;
    }
    el.editor.focus();
    el.editor.setSelectionRange(offset, offset + (lines[line - 1] || '').length);
    el.editor.scrollTop = Math.max(0, (line - 4) * 21);
    el.gutter.scrollTop = el.editor.scrollTop;
  }

  function renderDiagnostics(diags) {
    el.diagnostics.replaceChildren();
    if (!diags || diags.length === 0) {
      const li = document.createElement('li');
      li.className = 'none';
      li.textContent = 'Keine Meldungen.';
      el.diagnostics.appendChild(li);
      return;
    }
    for (const d of diags) {
      const li = document.createElement('li');
      li.className = d.severity === 'error' ? 'error' : 'warning';
      const btn = document.createElement('button');
      btn.type = 'button';
      const label = d.severity === 'error' ? 'Fehler' : 'Warnung';
      btn.textContent = `${label} Zeile ${d.line}: ${d.message}`;
      btn.addEventListener('click', () => jumpToLine(d.line));
      li.appendChild(btn);
      el.diagnostics.appendChild(li);
    }
  }

  function renderObjects(objects) {
    el.panelObjects.replaceChildren();
    if (!objects || objects.length === 0) {
      const p = document.createElement('p');
      p.className = 'empty';
      p.textContent = 'Noch keine Objekte angelegt.';
      el.panelObjects.appendChild(p);
      return;
    }
    for (const obj of objects) {
      const det = document.createElement('details');
      det.className = 'obj';
      det.open = true;
      const sum = document.createElement('summary');
      const strong = document.createElement('strong');
      strong.textContent = obj.name;
      const cls = document.createElement('span');
      cls.className = 'cls';
      cls.textContent = obj.class;
      sum.append(strong, cls);
      det.appendChild(sum);

      const dl = document.createElement('dl');
      for (const [k, v] of obj.properties) {
        const dt = document.createElement('dt');
        dt.textContent = k;
        const dd = document.createElement('dd');
        dd.textContent = v;
        dl.append(dt, dd);
      }
      det.appendChild(dl);
      el.panelObjects.appendChild(det);
    }
  }

  function renderCatalog(providerId) {
    const classes = getCatalog(providerId);
    el.panelCatalog.replaceChildren();
    const wrap = document.createElement('div');
    wrap.className = 'cat';
    for (const c of classes) {
      const det = document.createElement('details');
      const sum = document.createElement('summary');
      sum.textContent = c.parent ? `${c.name} (erbt von ${c.parent})` : c.name;
      det.appendChild(sum);

      const doc = document.createElement('p');
      doc.className = 'doc';
      doc.textContent = c.doc;
      det.appendChild(doc);

      if (c.methods.length > 0) {
        const h = document.createElement('h4');
        h.textContent = 'Methoden';
        h.style.margin = '0.3rem 0 0.15rem';
        h.style.fontSize = '0.85rem';
        det.appendChild(h);
        const ul = document.createElement('ul');
        for (const m of c.methods) {
          const li = document.createElement('li');
          const code = document.createElement('code');
          code.textContent = m.signature;
          li.append(code, document.createTextNode(`: ${m.doc}`));
          ul.appendChild(li);
        }
        det.appendChild(ul);
      }
      if (c.properties.length > 0) {
        const h = document.createElement('h4');
        h.textContent = 'Eigenschaften';
        h.style.margin = '0.3rem 0 0.15rem';
        h.style.fontSize = '0.85rem';
        det.appendChild(h);
        const ul = document.createElement('ul');
        for (const p of c.properties) {
          const li = document.createElement('li');
          const code = document.createElement('code');
          code.textContent = p.name;
          li.append(code, document.createTextNode(` (${p.signature}): ${p.doc}`));
          ul.appendChild(li);
        }
        det.appendChild(ul);
      }
      wrap.appendChild(det);
    }
    el.panelCatalog.appendChild(wrap);
  }

  function renderDocs(providerId) {
    const doc = getDocs(providerId);
    el.panelDocs.replaceChildren();
    const wrap = document.createElement('div');
    wrap.className = 'docs';

    const h = document.createElement('h3');
    h.textContent = doc.title;
    h.style.marginTop = '0';
    const sum = document.createElement('p');
    sum.textContent = doc.summary;
    wrap.append(h, sum);

    for (const sec of doc.sections || []) {
      const s = document.createElement('section');
      const sh = document.createElement('h4');
      sh.textContent = sec.title;
      const sb = document.createElement('p');
      sb.textContent = sec.body;
      s.append(sh, sb);
      for (const ex of sec.examples || []) {
        const pre = document.createElement('pre');
        pre.textContent = ex.code;
        pre.title = ex.title;
        s.appendChild(pre);
      }
      wrap.appendChild(s);
    }
    el.panelDocs.appendChild(wrap);
  }

  function applyState(state) {
    lastState = state;
    liveDiags = null;
    el.counter.textContent = `Schritte: ${state.steps}`;
    renderGutter();
    renderDiagnostics(state.diagnostics);
    renderObjects(state.objects);
    canvasCtrl.render(state.scene);

    if (state.status === 'error') {
      setStatus(state.error || 'Fehler bei der Ausführung.', true);
      stopPlay();
    } else if (state.status === 'finished') {
      setStatus(`Fertig nach ${state.steps} Schritten.`);
      stopPlay();
    } else if (state.status === 'running') {
      setStatus(`Läuft (Schritt ${state.steps}).`);
    } else {
      setStatus('Bereit.');
    }
  }

  function resetProgram() {
    if (!project) return;
    stopPlay();
    closeSession();
    try {
      const res = createSession(el.provider.value, el.editor.value);
      sessionHandle = res.handle;
      applyState(res.state);
    } catch (err) {
      setStatus(err.message, true);
    }
  }

  function tick(now) {
    if (!playing) return;
    try {
      const cfg = SPEEDS[Number(el.speed.value)] || SPEEDS[4];
      if (cfg.delayMs > 0 && now - lastTickAt < cfg.delayMs) {
        rafId = requestAnimationFrame(tick);
        return;
      }
      lastTickAt = now;
      if (!sessionHandle) {
        const res = createSession(el.provider.value, el.editor.value);
        sessionHandle = res.handle;
      }
      const state = stepSession(sessionHandle, cfg.steps);
      applyState(state);
      if (playing && state.status === 'running') {
        rafId = requestAnimationFrame(tick);
      }
    } catch (err) {
      setStatus(err.message, true);
      stopPlay();
    }
  }

  function startOrPause() {
    if (!project) return;
    if (playing) {
      stopPlay();
      setStatus(`Angehalten bei Schritt ${lastState ? lastState.steps : 0}.`);
      return;
    }
    try {
      if (!sessionHandle || !lastState || lastState.status === 'finished' || lastState.status === 'error') {
        closeSession();
        const res = createSession(el.provider.value, el.editor.value);
        sessionHandle = res.handle;
        lastState = res.state;
      }
      playing = true;
      lastTickAt = 0;
      el.run.textContent = 'Pause';
      el.run.setAttribute('aria-pressed', 'true');
      rafId = requestAnimationFrame(tick);
    } catch (err) {
      setStatus(err.message, true);
      stopPlay();
    }
  }

  function stepOnce() {
    if (!project) return;
    stopPlay();
    try {
      if (!sessionHandle) {
        const res = createSession(el.provider.value, el.editor.value);
        sessionHandle = res.handle;
      }
      applyState(stepSession(sessionHandle, 1));
    } catch (err) {
      setStatus(err.message, true);
    }
  }

  // ---------- Autovervollständigung ----------

  function cursorLineCol() {
    const pos = el.editor.selectionStart;
    const before = el.editor.value.slice(0, pos);
    const lines = before.split('\n');
    return { line: lines.length, col: lines[lines.length - 1].length + 1 };
  }

  function hideAutocomplete() {
    acItems = [];
    el.acPopup.hidden = true;
    el.acPopup.replaceChildren();
    el.editor.setAttribute('aria-expanded', 'false');
    el.editor.removeAttribute('aria-activedescendant');
  }

  function insertCompletion(item) {
    const pos = el.editor.selectionStart;
    const before = el.editor.value.slice(0, pos);
    const m = before.match(/[A-Za-zÄÖÜäöüß0-9_]+$/);
    const start = m ? pos - m[0].length : pos;
    el.editor.setRangeText(item.insertText, start, pos, 'end');
    hideAutocomplete();
    el.editor.focus();
    el.editor.dispatchEvent(new Event('input'));
  }

  function renderAutocomplete() {
    if (acItems.length === 0) {
      hideAutocomplete();
      return;
    }
    el.acPopup.replaceChildren();
    acItems.forEach((item, idx) => {
      const li = document.createElement('li');
      li.id = `ac-opt-${idx}`;
      li.role = 'option';
      li.setAttribute('aria-selected', String(idx === acIndex));
      const left = document.createElement('span');
      left.textContent = item.label;
      const right = document.createElement('span');
      right.className = 'ac-detail';
      right.textContent = item.detail;
      li.append(left, right);
      li.addEventListener('mousedown', (e) => {
        e.preventDefault();
        insertCompletion(item);
      });
      el.acPopup.appendChild(li);
    });
    el.acPopup.hidden = false;
    el.editor.setAttribute('aria-expanded', 'true');
    el.editor.setAttribute('aria-activedescendant', `ac-opt-${acIndex}`);
  }

  function triggerAutocomplete(explicit = false) {
    const { line, col } = cursorLineCol();
    const before = el.editor.value.slice(0, el.editor.selectionStart);
    const lastChar = before.slice(-1);
    const hasWord = /[A-Za-zÄÖÜäöüß_]$/.test(before);
    if (!explicit && lastChar !== '.' && lastChar !== ':' && !hasWord) {
      hideAutocomplete();
      return;
    }
    try {
      acItems = completeSource(el.provider.value, el.editor.value, line, col);
      acIndex = 0;
      renderAutocomplete();
    } catch {
      hideAutocomplete();
    }
  }

  // ---------- Persistenz & Live-Lint ----------

  function scheduleSave() {
    clearTimeout(saveTimer);
    saveTimer = setTimeout(async () => {
      if (!project) return;
      project = await saveProject({
        ...project,
        provider: el.provider.value,
        source: el.editor.value,
      });
    }, 250);
  }

  function scheduleLint() {
    clearTimeout(lintTimer);
    lintTimer = setTimeout(() => {
      try {
        liveDiags = lintSource(el.provider.value, el.editor.value);
        renderGutter();
        renderDiagnostics(liveDiags);
      } catch {
        // Ignorieren
      }
    }, 180);
  }

  // ---------- Tabs ----------

  const tabs = [
    { btn: el.tabObjects, panel: el.panelObjects },
    { btn: el.tabCatalog, panel: el.panelCatalog },
    { btn: el.tabDocs, panel: el.panelDocs },
  ];

  function switchTab(idx) {
    tabs.forEach((t, i) => {
      const active = i === idx;
      t.btn.setAttribute('aria-selected', String(active));
      t.btn.tabIndex = active ? 0 : -1;
      t.panel.hidden = !active;
    });
  }

  tabs.forEach((t, idx) => {
    t.btn.addEventListener('click', () => switchTab(idx));
    t.btn.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowRight') {
        const next = (idx + 1) % tabs.length;
        switchTab(next);
        tabs[next].btn.focus();
      } else if (e.key === 'ArrowLeft') {
        const prev = (idx + tabs.length - 1) % tabs.length;
        switchTab(prev);
        tabs[prev].btn.focus();
      }
    });
  });

  // ---------- Events ----------

  el.run.addEventListener('click', startOrPause);
  el.step.addEventListener('click', stepOnce);
  el.reset.addEventListener('click', resetProgram);

  el.speed.addEventListener('input', () => {
    const cfg = SPEEDS[Number(el.speed.value)] || SPEEDS[4];
    el.speedOut.textContent = cfg.label;
  });

  el.provider.addEventListener('change', () => {
    renderCatalog(el.provider.value);
    renderDocs(el.provider.value);
    scheduleSave();
    resetProgram();
  });

  el.titleBtn.addEventListener('click', async () => {
    if (!project) return;
    const next = window.prompt('Neuer Projektname:', project.name);
    if (next && next.trim()) {
      project = await saveProject({ ...project, name: next.trim() });
      el.titleBtn.textContent = project.name;
    }
  });

  el.exportBtn.addEventListener('click', () => {
    if (!project) return;
    const filename = project.name.toLowerCase().endsWith('.eos') ? project.name : `${project.name}.eos`;
    const blob = new Blob([el.editor.value], { type: 'text/plain;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = filename;
    document.body.appendChild(a);
    a.click();
    a.remove();
    URL.revokeObjectURL(url);
  });

  el.editor.addEventListener('scroll', () => {
    el.gutter.scrollTop = el.editor.scrollTop;
  });

  el.editor.addEventListener('input', () => {
    stopPlay();
    closeSession();
    lastState = null;
    renderGutter();
    scheduleSave();
    scheduleLint();
    triggerAutocomplete(false);
  });

  el.editor.addEventListener('blur', () => {
    setTimeout(hideAutocomplete, 120);
  });

  el.editor.addEventListener('keydown', (e) => {
    if (!el.acPopup.hidden) {
      if (e.key === 'ArrowDown') {
        e.preventDefault();
        acIndex = (acIndex + 1) % acItems.length;
        renderAutocomplete();
        return;
      }
      if (e.key === 'ArrowUp') {
        e.preventDefault();
        acIndex = (acIndex + acItems.length - 1) % acItems.length;
        renderAutocomplete();
        return;
      }
      if (e.key === 'Enter' || e.key === 'Tab') {
        e.preventDefault();
        insertCompletion(acItems[acIndex]);
        return;
      }
      if (e.key === 'Escape') {
        e.preventDefault();
        hideAutocomplete();
        return;
      }
    }

    if (e.key === 'Escape') {
      editorEscape = true;
      return;
    }
    if (e.key === 'Tab' && !editorEscape) {
      e.preventDefault();
      const s = el.editor.selectionStart;
      const end = el.editor.selectionEnd;
      el.editor.setRangeText('  ', s, end, 'end');
      el.editor.dispatchEvent(new Event('input'));
      return;
    }
    editorEscape = false;

    if ((e.ctrlKey || e.metaKey) && e.code === 'Space') {
      e.preventDefault();
      triggerAutocomplete(true);
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
      e.preventDefault();
      resetProgram();
      startOrPause();
    }
  });

  return {
    async open(id) {
      const loaded = await getProject(id);
      if (!loaded) {
        controlsEl.hidden = true;
        rootEl.hidden = true;
        setStatus(`Projekt "${id}" wurde im Browser nicht gefunden.`, true);
        goHome();
        return;
      }
      project = loaded;
      document.title = `${project.name} | Eulenwerk`;
      controlsEl.hidden = false;
      rootEl.hidden = false;
      el.titleBtn.textContent = project.name;
      el.provider.value = providers.some((p) => p.id === project.provider) ? project.provider : 'eos3';
      el.editor.value = project.source;
      hideAutocomplete();
      canvasCtrl.resetView();
      renderCatalog(el.provider.value);
      renderDocs(el.provider.value);
      resetProgram();
    },
    hide() {
      stopPlay();
      closeSession();
      hideAutocomplete();
      controlsEl.hidden = true;
      rootEl.hidden = true;
    },
  };
}
