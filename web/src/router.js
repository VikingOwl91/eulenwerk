export function parseRoute() {
  const h = window.location.hash || '#/';
  const m = h.match(/^#\/p\/([^/?#]+)$/);
  if (m) {
    return { view: 'workspace', id: decodeURIComponent(m[1]) };
  }
  return { view: 'home', id: null };
}

export function goHome() {
  if (window.location.hash !== '#/') {
    window.location.hash = '#/';
  } else {
    window.dispatchEvent(new HashChangeEvent('hashchange'));
  }
}

export function goProject(id) {
  window.location.hash = `#/p/${encodeURIComponent(id)}`;
}
