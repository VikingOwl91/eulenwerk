export function createCanvasController(canvas, { zoomInBtn, zoomOutBtn, zoomResetBtn }) {
  let view = { cx: 0, cy: 0, scale: 1.4 };
  let lastScene = { window: { bg: '#ffffff', grid: true, gridColor: '#d0d7de', title: 'EOS' }, nodes: [] };
  let drag = null;

  function gridStep(scale) {
    const raw = 45 / scale;
    const pow = Math.pow(10, Math.floor(Math.log10(raw)));
    const norm = raw / pow;
    if (norm < 1.5) return pow;
    if (norm < 3.5) return 2 * pow;
    if (norm < 7.5) return 5 * pow;
    return 10 * pow;
  }

  function drawGrid(ctx, w, h, gridColor) {
    const step = gridStep(view.scale);
    const left = view.cx - w / (2 * view.scale);
    const right = view.cx + w / (2 * view.scale);
    const bottom = view.cy - h / (2 * view.scale);
    const top = view.cy + h / (2 * view.scale);

    ctx.save();
    ctx.strokeStyle = gridColor;
    ctx.lineWidth = 1 / view.scale;
    ctx.beginPath();
    for (let x = Math.ceil(left / step) * step; x <= right; x += step) {
      ctx.moveTo(x, bottom);
      ctx.lineTo(x, top);
    }
    for (let y = Math.ceil(bottom / step) * step; y <= top; y += step) {
      ctx.moveTo(left, y);
      ctx.lineTo(right, y);
    }
    ctx.stroke();

    ctx.strokeStyle = '#9aa3af';
    ctx.lineWidth = 1.5 / view.scale;
    ctx.beginPath();
    ctx.moveTo(left, 0);
    ctx.lineTo(right, 0);
    ctx.moveTo(0, bottom);
    ctx.lineTo(0, top);
    ctx.stroke();
    ctx.restore();
  }

  function makePattern(ctx, style, color) {
    const p = document.createElement('canvas');
    const s = 8;
    p.width = s;
    p.height = s;
    const g = p.getContext('2d');
    g.strokeStyle = color;
    g.fillStyle = color;
    if (style === 'hatched') {
      g.lineWidth = 1.2;
      g.beginPath();
      g.moveTo(0, s);
      g.lineTo(s, 0);
      g.moveTo(-s / 2, s / 2);
      g.lineTo(s / 2, -s / 2);
      g.moveTo(s / 2, s * 1.5);
      g.lineTo(s * 1.5, s / 2);
      g.stroke();
    } else {
      g.fillRect(0, 0, s / 2, s / 2);
      g.fillRect(s / 2, s / 2, s / 2, s / 2);
    }
    const pat = ctx.createPattern(p, 'repeat');
    if (pat && pat.setTransform) {
      pat.setTransform(new DOMMatrix().scale(1 / view.scale, -1 / view.scale));
    }
    return pat || color;
  }

  function applyStrokeStyle(ctx, node) {
    if (node.strokeStyle === 'invisible' || node.strokeWidth <= 0) return false;
    ctx.strokeStyle = node.stroke;
    ctx.lineWidth = node.strokeWidth;
    if (node.strokeStyle === 'dashed') ctx.setLineDash([6, 4]);
    else if (node.strokeStyle === 'dotted') ctx.setLineDash([2, 3]);
    else ctx.setLineDash([]);
    return true;
  }

  function fillAndStroke(ctx, node) {
    if (node.fillStyle === 'solid') {
      ctx.fillStyle = node.fill;
      ctx.fill();
    } else if (node.fillStyle === 'hatched' || node.fillStyle === 'checkered') {
      ctx.fillStyle = makePattern(ctx, node.fillStyle, node.fill);
      ctx.fill();
    }
    if (applyStrokeStyle(ctx, node)) ctx.stroke();
  }

  function drawNode(ctx, node) {
    if (!node.visible) return;
    ctx.save();
    const [a, b, c, d, e, f] = node.m;
    ctx.transform(a, b, c, d, e, f);

    switch (node.kind) {
      case 'rect':
        ctx.beginPath();
        ctx.rect(node.l, node.b, node.r - node.l, node.t - node.b);
        fillAndStroke(ctx, node);
        break;
      case 'ellipse':
        ctx.beginPath();
        ctx.ellipse(node.cx, node.cy, Math.max(0, node.rx), Math.max(0, node.ry), 0, 0, Math.PI * 2);
        fillAndStroke(ctx, node);
        break;
      case 'triangle':
        if (node.points && node.points.length === 3) {
          ctx.beginPath();
          ctx.moveTo(node.points[0][0], node.points[0][1]);
          ctx.lineTo(node.points[1][0], node.points[1][1]);
          ctx.lineTo(node.points[2][0], node.points[2][1]);
          ctx.closePath();
          fillAndStroke(ctx, node);
        }
        break;
      case 'line':
        ctx.beginPath();
        ctx.moveTo(node.x1, node.y1);
        ctx.lineTo(node.x2, node.y2);
        if (applyStrokeStyle(ctx, node)) ctx.stroke();
        break;
      case 'text': {
        if (!node.transparentBg) {
          ctx.beginPath();
          ctx.rect(node.l, node.b, node.r - node.l, node.t - node.b);
          fillAndStroke(ctx, node);
        }
        ctx.save();
        ctx.scale(1, -1);
        ctx.fillStyle = node.color || '#000';
        ctx.font = `${node.fontSize || 10}px sans-serif`;
        const cx = (node.l + node.r) / 2;
        const top = -node.t;
        const bottom = -node.b;
        const lineH = (node.fontSize || 10) * 1.25;
        const totalH = (node.lines || []).length * lineH;
        let startY = (top + bottom) / 2 - totalH / 2 + lineH * 0.8;
        if (node.vAlign === 'obenbuendig') startY = top + lineH;
        else if (node.vAlign === 'untenbuendig') startY = bottom - totalH + lineH * 0.8;
        ctx.textAlign = node.hAlign === 'linksbuendig' ? 'left' : node.hAlign === 'rechtsbuendig' ? 'right' : 'center';
        const tx = node.hAlign === 'linksbuendig' ? node.l + 2 : node.hAlign === 'rechtsbuendig' ? node.r - 2 : cx;
        for (let i = 0; i < (node.lines || []).length; i++) {
          ctx.fillText(node.lines[i], tx, startY + i * lineH);
        }
        ctx.restore();
        break;
      }
      case 'turtle':
        for (const poly of node.polygons || []) {
          if (poly.length < 3) continue;
          ctx.beginPath();
          ctx.moveTo(poly[0][0], poly[0][1]);
          for (let i = 1; i < poly.length; i++) ctx.lineTo(poly[i][0], poly[i][1]);
          ctx.closePath();
          ctx.fillStyle = node.fill;
          ctx.fill();
        }
        ctx.lineCap = 'round';
        for (const s of node.strokes || []) {
          ctx.beginPath();
          ctx.moveTo(s[0], s[1]);
          ctx.lineTo(s[2], s[3]);
          ctx.strokeStyle = s[4];
          ctx.lineWidth = s[5];
          ctx.stroke();
        }
        if (node.turtleVisible) {
          ctx.save();
          ctx.translate(node.x, node.y);
          ctx.rotate((node.heading * Math.PI) / 180);
          ctx.beginPath();
          ctx.moveTo(8, 0);
          ctx.lineTo(-5, 5);
          ctx.lineTo(-3, 0);
          ctx.lineTo(-5, -5);
          ctx.closePath();
          ctx.fillStyle = '#1f7a3d';
          ctx.fill();
          ctx.strokeStyle = '#0d3b1c';
          ctx.lineWidth = 1;
          ctx.stroke();
          ctx.restore();
        }
        break;
      case 'group':
        for (const ch of node.children || []) drawNode(ctx, ch);
        break;
      case 'image':
        ctx.beginPath();
        ctx.rect(node.l, node.b, node.r - node.l, node.t - node.b);
        ctx.strokeStyle = '#6b7280';
        ctx.setLineDash([4, 3]);
        ctx.stroke();
        ctx.save();
        ctx.scale(1, -1);
        ctx.fillStyle = '#4b5563';
        ctx.font = '8px sans-serif';
        ctx.textAlign = 'center';
        ctx.fillText(node.path || 'Grafik', (node.l + node.r) / 2, -(node.b + node.t) / 2);
        ctx.restore();
        break;
    }
    ctx.restore();
  }

  function render(scene) {
    if (scene) lastScene = scene;
    const wrap = canvas.parentElement;
    if (!wrap || wrap.clientWidth === 0) return;
    const dpr = window.devicePixelRatio || 1;
    const w = Math.max(1, wrap.clientWidth);
    const h = Math.max(1, wrap.clientHeight);
    if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
    }
    const ctx = canvas.getContext('2d');
    ctx.save();
    ctx.scale(dpr, dpr);
    ctx.fillStyle = lastScene.window.bg || '#ffffff';
    ctx.fillRect(0, 0, w, h);

    ctx.translate(w / 2, h / 2);
    ctx.scale(view.scale, -view.scale);
    ctx.translate(-view.cx, -view.cy);

    if (lastScene.window.grid) {
      drawGrid(ctx, w, h, lastScene.window.gridColor || '#d0d7de');
    }
    for (const node of lastScene.nodes || []) {
      drawNode(ctx, node);
    }
    ctx.restore();

    if (lastScene.window.title && lastScene.window.title !== 'EOS') {
      ctx.save();
      ctx.scale(dpr, dpr);
      ctx.fillStyle = 'rgba(28, 33, 40, 0.8)';
      ctx.font = '12px system-ui, sans-serif';
      ctx.fillText(lastScene.window.title, 10, 20);
      ctx.restore();
    }
  }

  function zoomBy(factor) {
    view.scale = Math.min(20, Math.max(0.1, view.scale * factor));
    render();
  }

  function resetView() {
    view = { cx: 0, cy: 0, scale: 1.4 };
    render();
  }

  zoomInBtn.addEventListener('click', () => zoomBy(1.25));
  zoomOutBtn.addEventListener('click', () => zoomBy(0.8));
  zoomResetBtn.addEventListener('click', resetView);

  canvas.addEventListener('pointerdown', (e) => {
    canvas.setPointerCapture(e.pointerId);
    drag = { x: e.clientX, y: e.clientY, cx: view.cx, cy: view.cy };
  });
  canvas.addEventListener('pointermove', (e) => {
    if (!drag) return;
    view.cx = drag.cx - (e.clientX - drag.x) / view.scale;
    view.cy = drag.cy + (e.clientY - drag.y) / view.scale;
    render();
  });
  canvas.addEventListener('pointerup', () => { drag = null; });
  canvas.addEventListener('wheel', (e) => {
    e.preventDefault();
    zoomBy(e.deltaY < 0 ? 1.12 : 0.89);
  }, { passive: false });
  canvas.addEventListener('keydown', (e) => {
    const step = 20 / view.scale;
    if (e.key === 'ArrowLeft') { view.cx -= step; render(); }
    else if (e.key === 'ArrowRight') { view.cx += step; render(); }
    else if (e.key === 'ArrowUp') { view.cy += step; render(); }
    else if (e.key === 'ArrowDown') { view.cy -= step; render(); }
    else if (e.key === '+' || e.key === '=') zoomBy(1.25);
    else if (e.key === '-') zoomBy(0.8);
    else if (e.key === '0') resetView();
  });
  window.addEventListener('resize', () => render());

  return { render, resetView };
}
