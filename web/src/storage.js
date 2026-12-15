const DB_NAME = 'eulenwerk-db';
const DB_VERSION = 1;
const STORE = 'projects';
const LS_KEY = 'eulenwerk.projects';

function newId() {
  if (crypto && crypto.randomUUID) return crypto.randomUUID();
  return 'p-' + Date.now().toString(36) + '-' + Math.random().toString(36).slice(2, 8);
}

function openDb() {
  return new Promise((resolve, reject) => {
    if (!('indexedDB' in window)) {
      reject(new Error('IndexedDB unavailable'));
      return;
    }
    const req = indexedDB.open(DB_NAME, DB_VERSION);
    req.onupgradeneeded = () => {
      const db = req.result;
      if (!db.objectStoreNames.contains(STORE)) {
        db.createObjectStore(STORE, { keyPath: 'id' });
      }
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

function lsReadAll() {
  try {
    return JSON.parse(localStorage.getItem(LS_KEY) || '[]');
  } catch {
    return [];
  }
}

function lsWriteAll(list) {
  localStorage.setItem(LS_KEY, JSON.stringify(list));
}

async function withStore(mode, fn) {
  const db = await openDb();
  return new Promise((resolve, reject) => {
    const tx = db.transaction(STORE, mode);
    const store = tx.objectStore(STORE);
    const res = fn(store);
    tx.oncomplete = () => {
      db.close();
      resolve(res.result);
    };
    tx.onerror = () => {
      db.close();
      reject(tx.error);
    };
  });
}

export async function listProjects() {
  try {
    const list = await withStore('readonly', (s) => s.getAll());
    return list.sort((a, b) => (b.updatedAt || 0) - (a.updatedAt || 0));
  } catch {
    return lsReadAll().sort((a, b) => (b.updatedAt || 0) - (a.updatedAt || 0));
  }
}

export async function getProject(id) {
  try {
    return (await withStore('readonly', (s) => s.get(id))) || null;
  } catch {
    return lsReadAll().find((p) => p.id === id) || null;
  }
}

export async function saveProject(project) {
  const now = Date.now();
  const item = {
    id: project.id || newId(),
    name: (project.name || 'Unbenannt').trim() || 'Unbenannt',
    provider: project.provider || 'eos3',
    source: project.source ?? '',
    createdAt: project.createdAt || now,
    updatedAt: now,
  };
  try {
    await withStore('readwrite', (s) => s.put(item));
  } catch {
    const list = lsReadAll().filter((p) => p.id !== item.id);
    list.push(item);
    lsWriteAll(list);
  }
  return item;
}

export async function createProject({ name, provider, source }) {
  return saveProject({ id: newId(), name, provider, source });
}

export async function duplicateProject(id) {
  const orig = await getProject(id);
  if (!orig) return null;
  return createProject({
    name: `${orig.name} (Kopie)`,
    provider: orig.provider,
    source: orig.source,
  });
}

export async function deleteProject(id) {
  try {
    await withStore('readwrite', (s) => s.delete(id));
  } catch {
    lsWriteAll(lsReadAll().filter((p) => p.id !== id));
  }
}
