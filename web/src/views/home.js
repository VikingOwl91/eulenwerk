import { createProject, deleteProject, duplicateProject, listProjects, saveProject } from '../storage.js';
import { goProject } from '../router.js';
import { decodeSourceBytes } from '../wasm.js';

function formatDate(ts) {
  if (!ts) return '';
  return new Date(ts).toLocaleString('de-DE', {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

function downloadEos(name, source) {
  const filename = name.toLowerCase().endsWith('.eos') ? name : `${name}.eos`;
  const blob = new Blob([source], { type: 'text/plain;charset=utf-8' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
}

export function createHomeView(rootEl, { providers, setStatus }) {
  let starterEntries = [];
  let filterText = '';

  async function loadStarterManifest() {
    try {
      const res = await fetch('packages/starter-eos/manifest.json');
      if (!res.ok) return;
      const manifest = await res.json();
      starterEntries = (manifest.entries || []).map((e) => ({
        title: e.title || e.file,
        file: e.file,
        provider: e.provider || manifest.provider || 'eos3',
      }));
    } catch {
      starterEntries = [];
    }
  }

  async function openStarter(entry) {
    try {
      const res = await fetch(`packages/starter-eos/${entry.file}`);
      if (!res.ok) throw new Error('HTTP ' + res.status);
      const source = decodeSourceBytes(await res.arrayBuffer());
      const proj = await createProject({
        name: entry.title,
        provider: entry.provider,
        source,
      });
      goProject(proj.id);
    } catch (err) {
      setStatus(`Beispiel konnte nicht geladen werden: ${err.message}`, true);
    }
  }

  async function importFiles(files) {
    if (!files || files.length === 0) return;
    const list = Array.from(files);
    const byName = new Map(list.map((f) => [f.name, f]));
    let lastCreated = null;
    let count = 0;

    for (const file of list) {
      if (file.name.toLowerCase().endsWith('.json')) {
        try {
          const manifest = JSON.parse(await file.text());
          for (const entry of manifest.entries || []) {
            const target = byName.get(entry.file);
            if (!target) continue;
            const source = decodeSourceBytes(await target.arrayBuffer());
            lastCreated = await createProject({
              name: entry.title || entry.file.replace(/\.eos$/i, ''),
              provider: entry.provider || manifest.provider || 'eos3',
              source,
            });
            count += 1;
          }
        } catch (err) {
          setStatus(`Paket fehlerhaft: ${err.message}`, true);
        }
      } else if (/\.(eos|txt)$/i.test(file.name)) {
        const source = decodeSourceBytes(await file.arrayBuffer());
        lastCreated = await createProject({
          name: file.name.replace(/\.(eos|txt)$/i, ''),
          provider: 'eos3',
          source,
        });
        count += 1;
      }
    }

    if (count === 1 && lastCreated) {
      goProject(lastCreated.id);
    } else if (count > 1) {
      setStatus(`${count} Projekte importiert.`);
      await render();
    }
  }

  async function render() {
    const projects = await listProjects();
    const q = filterText.trim().toLowerCase();
    const visible = q
      ? projects.filter((p) => p.name.toLowerCase().includes(q) || p.provider.toLowerCase().includes(q))
      : projects;

    rootEl.replaceChildren();

    const grid = document.createElement('div');
    grid.className = 'home-grid';

    // Karte 1: Neues Projekt
    const newCard = document.createElement('article');
    newCard.className = 'card';
    const newH = document.createElement('h2');
    newH.textContent = 'Neues Projekt';
    const newP = document.createElement('p');
    newP.textContent = 'Legt ein leeres Projekt lokal im Browser an.';
    const form = document.createElement('form');
    form.className = 'form-row';

    const nameInput = document.createElement('input');
    nameInput.type = 'text';
    nameInput.placeholder = 'Projektname (z. B. Mein Auto)';
    nameInput.setAttribute('aria-label', 'Projektname');

    const provSel = document.createElement('select');
    provSel.setAttribute('aria-label', 'Sprache');
    for (const p of providers) {
      const opt = document.createElement('option');
      opt.value = p.id;
      opt.textContent = p.name;
      if (p.id === 'eos3') opt.selected = true;
      provSel.appendChild(opt);
    }

    const createBtn = document.createElement('button');
    createBtn.type = 'submit';
    createBtn.className = 'primary';
    createBtn.textContent = 'Erstellen';

    form.addEventListener('submit', async (e) => {
      e.preventDefault();
      const proj = await createProject({
        name: nameInput.value || 'Neues Projekt',
        provider: provSel.value,
        source: '// Neues Programm\n',
      });
      goProject(proj.id);
    });

    form.append(nameInput, provSel, createBtn);
    newCard.append(newH, newP, form);

    // Karte 2: Importieren
    const impCard = document.createElement('article');
    impCard.className = 'card';
    const impH = document.createElement('h2');
    impH.textContent = 'Importieren';
    const impP = document.createElement('p');
    impP.textContent = 'Importiert .eos-Dateien (UTF-8 oder Windows-1252) oder ein Paket (manifest.json + Dateien).';
    const impRow = document.createElement('div');
    impRow.className = 'group';
    const impLabel = document.createElement('label');
    impLabel.htmlFor = 'home-import-input';
    impLabel.className = 'button';
    impLabel.textContent = 'Dateien wählen ...';
    const impInput = document.createElement('input');
    impInput.id = 'home-import-input';
    impInput.type = 'file';
    impInput.multiple = true;
    impInput.accept = '.eos,.json,.txt';
    impInput.className = 'visually-hidden-input';
    impInput.addEventListener('change', (e) => {
      importFiles(e.target.files);
      e.target.value = '';
    });
    impRow.append(impLabel, impInput);
    impCard.append(impH, impP, impRow);

    grid.append(newCard, impCard);
    rootEl.appendChild(grid);

    // Karte 3: Gespeicherte Projekte im Browser
    const projCard = document.createElement('section');
    projCard.className = 'card';
    projCard.setAttribute('aria-labelledby', 'home-projects-h');
    const projHead = document.createElement('div');
    projHead.className = 'form-row';
    const projH = document.createElement('h2');
    projH.id = 'home-projects-h';
    projH.textContent = `Meine Projekte (${projects.length})`;
    projH.style.margin = '0';
    projH.style.marginRight = 'auto';

    const search = document.createElement('input');
    search.type = 'search';
    search.placeholder = 'Suchen ...';
    search.value = filterText;
    search.setAttribute('aria-label', 'Projekte filtern');
    search.addEventListener('input', () => {
      filterText = search.value;
      render();
    });
    projHead.append(projH, search);
    projCard.appendChild(projHead);

    if (visible.length === 0) {
      const empty = document.createElement('p');
      empty.className = 'empty';
      empty.textContent = projects.length === 0
        ? 'Noch keine eigenen Projekte im Browser gespeichert. Erstelle oben eins oder starte mit einem Beispiel.'
        : 'Keine passenden Projekte gefunden.';
      projCard.appendChild(empty);
    } else {
      const ul = document.createElement('ul');
      ul.className = 'project-list';
      for (const p of visible) {
        const li = document.createElement('li');
        li.className = 'project-item';

        const meta = document.createElement('div');
        meta.className = 'project-meta';
        const nm = document.createElement('span');
        nm.className = 'project-name';
        nm.textContent = p.name;
        const sub = document.createElement('span');
        sub.className = 'project-sub';
        sub.textContent = `${p.provider.toUpperCase()} · ${formatDate(p.updatedAt)}`;
        meta.append(nm, sub);

        const acts = document.createElement('div');
        acts.className = 'project-actions';

        const openBtn = document.createElement('button');
        openBtn.type = 'button';
        openBtn.className = 'primary';
        openBtn.textContent = 'Öffnen';
        openBtn.addEventListener('click', () => goProject(p.id));

        const renBtn = document.createElement('button');
        renBtn.type = 'button';
        renBtn.textContent = 'Umbenennen';
        renBtn.addEventListener('click', async () => {
          const next = window.prompt('Neuer Projektname:', p.name);
          if (next && next.trim()) {
            await saveProject({ ...p, name: next.trim() });
            await render();
          }
        });

        const dupBtn = document.createElement('button');
        dupBtn.type = 'button';
        dupBtn.textContent = 'Duplizieren';
        dupBtn.addEventListener('click', async () => {
          await duplicateProject(p.id);
          await render();
        });

        const expBtn = document.createElement('button');
        expBtn.type = 'button';
        expBtn.textContent = '.eos';
        expBtn.title = 'Als .eos speichern';
        expBtn.addEventListener('click', () => downloadEos(p.name, p.source));

        const delBtn = document.createElement('button');
        delBtn.type = 'button';
        delBtn.className = 'danger';
        delBtn.textContent = 'Löschen';
        delBtn.addEventListener('click', async () => {
          if (window.confirm(`Projekt "${p.name}" wirklich löschen?`)) {
            await deleteProject(p.id);
            await render();
          }
        });

        acts.append(openBtn, renBtn, dupBtn, expBtn, delBtn);
        li.append(meta, acts);
        ul.appendChild(li);
      }
      projCard.appendChild(ul);
    }
    rootEl.appendChild(projCard);

    // Karte 4: Starterpakete
    if (starterEntries.length > 0) {
      const stCard = document.createElement('section');
      stCard.className = 'card';
      stCard.setAttribute('aria-labelledby', 'home-starter-h');
      const stH = document.createElement('h2');
      stH.id = 'home-starter-h';
      stH.textContent = 'Starterpaket (Clean-Room-Beispiele)';
      const stP = document.createElement('p');
      stP.textContent = 'Ein Klick legt eine eigene, editierbare Kopie in deinem Browser-Storage an.';
      const ul = document.createElement('ul');
      ul.className = 'starter-list';
      for (const entry of starterEntries) {
        const li = document.createElement('li');
        li.className = 'project-item';
        const meta = document.createElement('div');
        meta.className = 'project-meta';
        const nm = document.createElement('span');
        nm.className = 'project-name';
        nm.textContent = entry.title;
        const sub = document.createElement('span');
        sub.className = 'project-sub';
        sub.textContent = `${entry.provider.toUpperCase()} · ${entry.file}`;
        meta.append(nm, sub);

        const btn = document.createElement('button');
        btn.type = 'button';
        btn.textContent = 'Als Projekt öffnen';
        btn.addEventListener('click', () => openStarter(entry));

        li.append(meta, btn);
        ul.appendChild(li);
      }
      stCard.append(stH, stP, ul);
      rootEl.appendChild(stCard);
    }

    setStatus('Startseite bereit.');
  }

  return {
    async show() {
      document.title = 'Startseite | Eulenwerk';
      if (starterEntries.length === 0) await loadStarterManifest();
      rootEl.hidden = false;
      await render();
    },
    hide() {
      rootEl.hidden = true;
    },
  };
}
