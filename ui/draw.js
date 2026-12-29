// 도형 모델과 그리기. 화면과 저장 결과가 같은 함수를 쓴다.
(function (root) {
  const box = s => ({ x: Math.min(s.x1, s.x2), y: Math.min(s.y1, s.y2), w: Math.abs(s.x2 - s.x1), h: Math.abs(s.y2 - s.y1) });

  // 예전에 만든 글은 굵기에서 크기를 정했고 늘 굵었다
  const textStyle = s => ({ size: s.size || s.width * 7, bold: s.bold !== false, italic: !!s.italic, underline: !!s.underline, strike: !!s.strike });
  const font = s => { const t = textStyle(s); return `${t.italic ? 'italic ' : ''}${t.bold ? 700 : 400} ${t.size}px Pretendard, sans-serif`; };

  // 붙인 그림은 data URL로 도형 안에 담는다(되돌리기와 히스토리가 그대로 동작한다)
  const pictures = new Map();
  function load(data) {
    if (pictures.has(data)) return pictures.get(data).ready;
    const img = new Image();
    const entry = { img, ready: new Promise((ok, fail) => { img.onload = () => ok(img); img.onerror = fail; }) };
    pictures.set(data, entry);
    img.src = data;
    return entry.ready;
  }

  function bounds(s) {
    if (s.points) {
      const xs = s.points.map(p => p[0]), ys = s.points.map(p => p[1]);
      return box({ x1: Math.min(...xs), y1: Math.min(...ys), x2: Math.max(...xs), y2: Math.max(...ys) });
    }
    if (s.type === 'text') { const n = textStyle(s).size; return { x: s.x1, y: s.y1, w: s.w || s.text.length * n * 0.6, h: s.h || n * 1.3 }; }
    if (s.type === 'sticker') return { x: s.x1 - s.width * 7, y: s.y1 - s.width * 7, w: s.width * 14, h: s.width * 14 };
    if (s.type === 'number') return { x: s.x1 - s.width * 5, y: s.y1 - s.width * 5, w: s.width * 10, h: s.width * 10 };
    return box(s);
  }

  // 주석은 늘 그림 위에 그려지므로 먼저 잡는다
  function hit(shapes, x, y, pad) {
    for (const images of [false, true]) {
      for (let i = shapes.length - 1; i >= 0; i--) {
        if ((shapes[i].type === 'image') !== images) continue;
        const b = bounds(shapes[i]);
        if (x >= b.x - pad && x <= b.x + b.w + pad && y >= b.y - pad && y <= b.y + b.h + pad) return i;
      }
    }
    return -1;
  }

  function move(s, dx, dy) {
    const m = { ...s };
    if (s.points) m.points = s.points.map(([x, y]) => [x + dx, y + dy]);
    else {
      m.x1 += dx; m.y1 += dy;
      if ('x2' in m) { m.x2 += dx; m.y2 += dy; }
    }
    return m;
  }

  // 모자이크: 작게 줄였다가 다시 키운다. 블록이 글자보다 커야 읽히지 않는다.
  function mosaic(ctx, base, s) {
    const b = box(s);
    const x = Math.max(0, Math.floor(b.x)), y = Math.max(0, Math.floor(b.y));
    const w = Math.min(base.width - x, Math.ceil(b.w)), h = Math.min(base.height - y, Math.ceil(b.h));
    if (w < 1 || h < 1) return;
    const block = Math.max(12, s.width * 5);
    // 블록 안의 모든 픽셀을 평균한다. drawImage 축소는 일부 픽셀만 골라 글자 윤곽이 남는다.
    const data = base.getContext('2d').getImageData(x, y, w, h).data;
    for (let by = 0; by < h; by += block) {
      for (let bx = 0; bx < w; bx += block) {
        const bw = Math.min(block, w - bx), bh = Math.min(block, h - by);
        let r = 0, g = 0, bl = 0;
        for (let j = by; j < by + bh; j++) {
          for (let i = (j * w + bx) * 4, end = i + bw * 4; i < end; i += 4) { r += data[i]; g += data[i + 1]; bl += data[i + 2]; }
        }
        const n = bw * bh;
        ctx.fillStyle = `rgb(${Math.round(r / n)},${Math.round(g / n)},${Math.round(bl / n)})`;
        ctx.fillRect(x + bx, y + by, bw, bh);
      }
    }
  }

  // 영역 안으로만 그린다
  function clipped(ctx, b, draw) {
    ctx.save(); ctx.beginPath(); ctx.rect(b.x, b.y, b.w, b.h); ctx.clip(); draw(); ctx.restore();
  }

  // 지우기: 영역 바로 바깥 둘레의 평균색으로 덮는다
  function erase(ctx, base, s) {
    const b = box(s), bc = base.getContext('2d');
    const x = Math.max(0, Math.floor(b.x) - 2), y = Math.max(0, Math.floor(b.y) - 2);
    const w = Math.min(base.width - x, Math.ceil(b.w) + 4), h = Math.min(base.height - y, Math.ceil(b.h) + 4);
    if (w < 3 || h < 3) return;
    let r = 0, g = 0, bl = 0, n = 0;
    for (const d of [bc.getImageData(x, y, w, 1).data, bc.getImageData(x, y + h - 1, w, 1).data, bc.getImageData(x, y, 1, h).data, bc.getImageData(x + w - 1, y, 1, h).data]) {
      for (let i = 0; i < d.length; i += 4) { r += d[i]; g += d[i + 1]; bl += d[i + 2]; n++; }
    }
    ctx.fillStyle = `rgb(${Math.round(r / n)},${Math.round(g / n)},${Math.round(bl / n)})`;
    ctx.fillRect(b.x, b.y, b.w, b.h);
  }

  function shape(ctx, base, s) {
    ctx.save();
    ctx.strokeStyle = ctx.fillStyle = s.color;
    ctx.lineWidth = s.width;
    ctx.lineCap = ctx.lineJoin = 'round';
    const b = s.points ? null : box(s);
    ctx.beginPath();
    switch (s.type) {
      case 'rect': ctx.strokeRect(b.x, b.y, b.w, b.h); break;
      case 'ellipse': ctx.ellipse(b.x + b.w / 2, b.y + b.h / 2, b.w / 2, b.h / 2, 0, 0, Math.PI * 2); ctx.stroke(); break;
      case 'line': ctx.moveTo(s.x1, s.y1); ctx.lineTo(s.x2, s.y2); ctx.stroke(); break;
      case 'arrow': {
        const a = Math.atan2(s.y2 - s.y1, s.x2 - s.x1);
        const len = Math.min(s.width * 4 + 6, Math.hypot(s.x2 - s.x1, s.y2 - s.y1));
        ctx.moveTo(s.x1, s.y1);
        ctx.lineTo(s.x2 - Math.cos(a) * len * 0.8, s.y2 - Math.sin(a) * len * 0.8);
        ctx.stroke();
        ctx.beginPath();
        ctx.moveTo(s.x2, s.y2);
        ctx.lineTo(s.x2 - len * Math.cos(a - 0.45), s.y2 - len * Math.sin(a - 0.45));
        ctx.lineTo(s.x2 - len * Math.cos(a + 0.45), s.y2 - len * Math.sin(a + 0.45));
        ctx.fill();
        break;
      }
      // 형광펜: 끝이 납작하고 곱하기로 칠해 글자는 진하게 남는다
      case 'highlight': ctx.globalCompositeOperation = 'multiply'; ctx.lineWidth = s.width * 5; ctx.lineCap = 'butt'; ctx.lineJoin = 'bevel'; // 아래 pen과 같은 경로
      case 'pen':
        s.points.forEach(([x, y], i) => i ? ctx.lineTo(x, y) : ctx.moveTo(x, y));
        ctx.stroke(); break;
      case 'mosaic': mosaic(ctx, base, s); break;
      case 'solid': ctx.fillStyle = '#000'; ctx.fillRect(b.x, b.y, b.w, b.h); break;
      case 'blur': clipped(ctx, b, () => { ctx.filter = `blur(${Math.max(6, s.width * 2)}px)`; ctx.drawImage(base, 0, 0); }); break;
      case 'erase': erase(ctx, base, s); break;
      case 'invert': ctx.globalCompositeOperation = 'difference'; ctx.fillStyle = '#ffffff'; ctx.fillRect(b.x, b.y, b.w, b.h); break;
      case 'spotlight':
        ctx.fillStyle = 'rgba(0,0,0,.55)';
        ctx.rect(0, 0, base.width, base.height); ctx.rect(b.x, b.y, b.w, b.h); ctx.fill('evenodd');
        break;
      case 'magnify': {
        // 끈 영역의 가운데를 2배로 키워 원 안에 보여 준다
        const cx = b.x + b.w / 2, cy = b.y + b.h / 2, r = Math.min(b.w, b.h) / 2;
        if (r < 2) break;
        ctx.save(); ctx.arc(cx, cy, r, 0, Math.PI * 2); ctx.clip();
        ctx.drawImage(base, cx - r / 2, cy - r / 2, r, r, cx - r, cy - r, r * 2, r * 2);
        ctx.restore();
        ctx.beginPath(); ctx.arc(cx, cy, r, 0, Math.PI * 2); ctx.stroke();
        break;
      }
      case 'ruler': {
        const len = Math.round(Math.hypot(s.x2 - s.x1, s.y2 - s.y1)), a = Math.atan2(s.y2 - s.y1, s.x2 - s.x1) + Math.PI / 2;
        const tx = Math.cos(a) * s.width * 2, ty = Math.sin(a) * s.width * 2;
        ctx.moveTo(s.x1, s.y1); ctx.lineTo(s.x2, s.y2);
        for (const [x, y] of [[s.x1, s.y1], [s.x2, s.y2]]) { ctx.moveTo(x - tx, y - ty); ctx.lineTo(x + tx, y + ty); }
        ctx.stroke();
        const label = `${len.toLocaleString()} px`, mx = (s.x1 + s.x2) / 2, my = (s.y1 + s.y2) / 2, size = Math.max(12, s.width * 4);
        ctx.font = `600 ${size}px Pretendard, sans-serif`; ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
        ctx.fillRect(mx - ctx.measureText(label).width / 2 - 4, my - size, ctx.measureText(label).width + 8, size * 1.5);
        ctx.fillStyle = s.color === '#ffffff' || s.color === '#ffcc00' ? '#000000' : '#ffffff';
        ctx.fillText(label, mx, my - size * 0.25);
        break;
      }
      case 'sticker':
        ctx.font = `${s.width * 12}px sans-serif`; ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
        ctx.fillText(s.text, s.x1, s.y1);
        break;
      case 'text': {
        const t = textStyle(s), step = t.size * 1.3, thick = Math.max(1, t.size / 14);
        ctx.font = font(s);
        ctx.textBaseline = 'top';
        s.text.split('\n').forEach((line, i) => {
          const y = s.y1 + i * step, w = ctx.measureText(line).width;
          ctx.fillText(line, s.x1, y);
          if (t.underline) ctx.fillRect(s.x1, y + t.size * 1.05, w, thick);
          if (t.strike) ctx.fillRect(s.x1, y + t.size * 0.52, w, thick);
        });
        break;
      }
      case 'number':
        ctx.arc(s.x1, s.y1, s.width * 5, 0, Math.PI * 2); ctx.fill();
        ctx.fillStyle = s.color === '#ffffff' || s.color === '#ffcc00' ? '#000000' : '#ffffff';
        ctx.font = `700 ${s.width * 6}px Pretendard, sans-serif`;
        ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
        ctx.fillText(String(s.n), s.x1, s.y1);
        break;
    }
    ctx.restore();
  }

  // 가림은 다른 도형보다 먼저 그려야 원본을 덮고, 그 위의 표시는 남는다
  function render(canvas, base, shapes) {
    const ctx = canvas.getContext('2d');
    if (canvas.width !== base.width || canvas.height !== base.height) { canvas.width = base.width; canvas.height = base.height; }
    ctx.drawImage(base, 0, 0);
    let under = base;
    const images = shapes.filter(s => s.type === 'image');
    if (images.length) {
      for (const s of images) {
        const p = pictures.get(s.data);
        if (p && p.img.complete && p.img.naturalWidth) { const b = box(s); ctx.drawImage(p.img, b.x, b.y, b.w, b.h); }
      }
      // 모자이크·블러·지우기는 붙인 그림까지 합쳐진 모습을 가려야 한다
      under = document.createElement('canvas');
      under.width = base.width; under.height = base.height;
      under.getContext('2d').drawImage(canvas, 0, 0);
    }
    const marks = shapes.filter(s => s.type !== 'image');
    const masks = s => ['mosaic', 'solid', 'blur', 'erase'].includes(s.type);
    marks.filter(masks).forEach(s => shape(ctx, under, s));
    marks.filter(s => !masks(s)).forEach(s => shape(ctx, under, s));
  }

  const api = { box, bounds, hit, move, shape, render, textStyle, font, load };
  if (typeof module !== 'undefined') module.exports = api; else root.Draw = api;
})(this);
