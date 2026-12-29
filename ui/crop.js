// 자르기 두 가지: 테두리 조절(변·모서리를 끌어 좁힌 뒤 적용)과 영역 끌기
'use strict';
let cropMode = localStorage.getItem('cropMode') || 'edges', cropBox = null, cropDrag = null;

function startCrop() {
  cropBox = tool === 'crop' && cropMode === 'edges' && base ? { x1: 0, y1: 0, x2: base.width, y2: base.height } : null;
  cropDrag = null;
  $('#cropbar').hidden = !cropBox;
  $('#commonopts').hidden = !!cropBox;
}

// 화면에서 10px 거리를 그림 좌표로
const cropReach = () => 10 * canvas.width / (canvas.getBoundingClientRect().width || canvas.width);

function cropDown(e, x, y) {
  const b = cropBox, r = cropReach();
  const near = (v, edge) => Math.abs(v - edge) <= r;
  const inX = x >= b.x1 - r && x <= b.x2 + r, inY = y >= b.y1 - r && y <= b.y2 + r;
  const side = { l: inY && near(x, b.x1), r: inY && near(x, b.x2), t: inX && near(y, b.y1), b: inX && near(y, b.y2) };
  const move = !Object.values(side).some(Boolean) && x > b.x1 && x < b.x2 && y > b.y1 && y < b.y2;
  if (!move && !Object.values(side).some(Boolean)) return;
  canvas.setPointerCapture(e.pointerId);
  cropDrag = { side, move, from: [x, y], orig: { ...b } };
}

function cropMove(x, y) {
  const { side, move, from, orig } = cropDrag, W = base.width, H = base.height, min = 8;
  const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
  const dx = x - from[0], dy = y - from[1];
  if (move) {
    const w = orig.x2 - orig.x1, h = orig.y2 - orig.y1, nx = clamp(orig.x1 + dx, 0, W - w), ny = clamp(orig.y1 + dy, 0, H - h);
    cropBox = { x1: nx, y1: ny, x2: nx + w, y2: ny + h };
  } else {
    cropBox = {
      x1: side.l ? clamp(orig.x1 + dx, 0, orig.x2 - min) : orig.x1, x2: side.r ? clamp(orig.x2 + dx, orig.x1 + min, W) : orig.x2,
      y1: side.t ? clamp(orig.y1 + dy, 0, orig.y2 - min) : orig.y1, y2: side.b ? clamp(orig.y2 + dy, orig.y1 + min, H) : orig.y2,
    };
  }
  paint();
}

function paintCrop(ctx, scale) {
  const b = cropBox;
  ctx.save();
  ctx.fillStyle = 'rgba(0,0,0,.55)';
  ctx.beginPath(); ctx.rect(0, 0, canvas.width, canvas.height); ctx.rect(b.x1, b.y1, b.x2 - b.x1, b.y2 - b.y1); ctx.fill('evenodd');
  ctx.strokeStyle = '#ffffff'; ctx.lineWidth = 1.5 * scale; ctx.strokeRect(b.x1, b.y1, b.x2 - b.x1, b.y2 - b.y1);
  ctx.fillStyle = '#ffffff'; ctx.strokeStyle = '#007aff';
  const s = 9 * scale, mx = (b.x1 + b.x2) / 2, my = (b.y1 + b.y2) / 2;
  for (const [x, y] of [[b.x1, b.y1], [mx, b.y1], [b.x2, b.y1], [b.x2, my], [b.x2, b.y2], [mx, b.y2], [b.x1, b.y2], [b.x1, my]]) {
    ctx.fillRect(x - s / 2, y - s / 2, s, s); ctx.strokeRect(x - s / 2, y - s / 2, s, s);
  }
  ctx.restore();
  $('#cropsize').textContent = `${Math.round(b.x2 - b.x1).toLocaleString()} × ${Math.round(b.y2 - b.y1).toLocaleString()}`;
}

function cropTo(box) {
  const x = Math.max(0, Math.round(box.x)), y = Math.max(0, Math.round(box.y));
  const w = Math.min(base.width - x, Math.round(box.w)), h = Math.min(base.height - y, Math.round(box.h));
  if (w < 4 || h < 4 || (w === base.width && h === base.height)) return false;
  change(shapes.map(s => Draw.move(s, -x, -y)), cut(base, x, y, w, h));
  return true;
}

function applyCrop() {
  if (!cropBox) return;
  const b = Draw.box(cropBox);
  cropTo(b);
  setTool('select');
}
