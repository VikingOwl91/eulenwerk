const KEY = 'eulenwerk.theme';

export function getTheme() {
  const v = localStorage.getItem(KEY);
  return v === 'light' || v === 'dark' ? v : 'system';
}

export function applyTheme(mode) {
  const root = document.documentElement;
  if (mode === 'light' || mode === 'dark') {
    root.setAttribute('data-theme', mode);
  } else {
    root.removeAttribute('data-theme');
  }
}

export function initTheme(selectEl) {
  const mode = getTheme();
  applyTheme(mode);
  selectEl.value = mode;
  selectEl.addEventListener('change', () => {
    const next = selectEl.value;
    localStorage.setItem(KEY, next);
    applyTheme(next);
  });
}
