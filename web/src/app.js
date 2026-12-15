import { initTheme } from './theme.js';
import { parseRoute } from './router.js';
import { listProviders, loadWasm } from './wasm.js';
import { createHomeView } from './views/home.js';
import { createWorkspaceView } from './views/workspace.js';

const statusEl = document.getElementById('status');
const themeSelect = document.getElementById('theme-select');
const homeEl = document.getElementById('view-home');
const wsEl = document.getElementById('view-workspace');
const wsControlsEl = document.getElementById('workspace-controls');

function setStatus(text, isError = false) {
  statusEl.textContent = text;
  statusEl.classList.toggle('error', isError);
}

async function init() {
  initTheme(themeSelect);

  try {
    await loadWasm();
    const providers = listProviders();
    const home = createHomeView(homeEl, { providers, setStatus });
    const workspace = createWorkspaceView(wsEl, { controlsEl: wsControlsEl, providers, setStatus });

    async function route() {
      const r = parseRoute();
      if (r.view === 'workspace') {
        home.hide();
        await workspace.open(r.id);
      } else {
        workspace.hide();
        await home.show();
      }
    }

    window.addEventListener('hashchange', route);
    await route();
  } catch (err) {
    setStatus(`Start fehlgeschlagen: ${err.message}`, true);
  }
}

init();
