// 자유 캔버스: 여러 그림을 놓고 옮기고 크기를 바꾼다. 그림은 캔버스 밖으로 나가면 캔버스가 넓어진다.
'use strict';
const MASKS = ['mosaic', 'solid', 'blur', 'erase'];
const RESIZABLE = ['image', 'rect', 'ellipse', 'solid', 'mosaic', 'blur', 'erase', 'spotlight', 'invert', 'magnify'];
let appendNext = false;

function whiteCanvas(w, h) {
  const c = document.createElement('canvas');
  c.width = w; c.height = h;
  const x = c.getContext('2d'); x.fillStyle = '#ffffff'; x.fillRect(0, 0, w, h);
  return c;
}

// 그림을 주석과 같은 목록의 한 항목으로 올린다. 오른쪽이나 아래의 빈 곳에 두고 캔버스를 넓힌다
async function addImage(source, at) {
  if (!base) { edit(whiteCanvas(source.width, source.height)); at = [0, 0]; }
  const c = document.createElement('canvas');
  c.width = source.width; c.height = source.height;
  c.getContext('2d').drawImage(source, 0, 0);
  const data = c.toDataURL('image/png');
  await Draw.load(data);
  const [x, y] = at || (base.width + c.width <= base.height * 2.2 ? [base.width + 16, 0] : [0, base.height + 16]);
  setTool('select');
  const next = [...shapes, { type: 'image', x1: x, y1: y, x2: x + c.width, y2: y + c.height, data }];
  const grown = grow(next, base);
  change(grown.shapes, grown.base);
  selected = grown.shapes.length - 1;
  dropAnalysis();
  paint();
}

// 그림이 캔버스를 벗어나면 흰 바탕으로 넓힌다
function grow(list, image) {
  const boxes = list.filter(s => s.type === 'image').map(Draw.box);
  const left = Math.floor(Math.min(0, ...boxes.map(b => b.x))), top = Math.floor(Math.min(0, ...boxes.map(b => b.y)));
  const right = Math.ceil(Math.max(image.width, ...boxes.map(b => b.x + b.w))), bottom = Math.ceil(Math.max(image.height, ...boxes.map(b => b.y + b.h)));
  if (!left && !top && right === image.width && bottom === image.height) return { base: image, shapes: list };
  const c = whiteCanvas(Math.min(16000, right - left), Math.min(16000, bottom - top));
  c.getContext('2d').drawImage(image, -left, -top);
  return { base: c, shapes: list.map(s => Draw.move(s, -left, -top)) };
}

// 그림 위의 가림은 그림을 따라 움직이고 커진다. 남으면 가렸던 내용이 드러난다
function follow(list, index, before, after) {
  const a = Draw.box(before), b = Draw.box(after);
  return list.map((s, i) => {
    if (i === index) return after;
    if (before.type !== 'image' || !MASKS.includes(s.type)) return s;
    const m = Draw.box(s), cx = m.x + m.w / 2, cy = m.y + m.h / 2;
    if (cx < a.x || cx > a.x + a.w || cy < a.y || cy > a.y + a.h) return s;
    const px = x => b.x + (x - a.x) * b.w / a.w, py = y => b.y + (y - a.y) * b.h / a.h;
    return { ...s, x1: px(s.x1), y1: py(s.y1), x2: px(s.x2), y2: py(s.y2) };
  });
}

const corners = s => { const b = Draw.box(s); return [[b.x, b.y, b.x + b.w, b.y + b.h], [b.x + b.w, b.y, b.x, b.y + b.h], [b.x + b.w, b.y + b.h, b.x, b.y], [b.x, b.y + b.h, b.x + b.w, b.y]]; };

// 선택한 것의 모서리를 잡았는가. 잡았으면 반대쪽 모서리를 고정점으로 돌려준다
function cornerAt(x, y) {
  const s = shapes[selected];
  if (!s || !RESIZABLE.includes(s.type)) return null;
  const reach = cropReach();
  return corners(s).find(([cx, cy]) => Math.abs(x - cx) <= reach && Math.abs(y - cy) <= reach) || null;
}

function resized(s, [cx, cy, ax, ay], x, y, free) {
  let w = x - ax, h = y - ay;
  // 그림은 비율을 지킨다(Shift를 누르면 자유롭게)
  if (s.type === 'image' && !free) {
    const ratio = Math.abs((cy - ay) / (cx - ax));
    const size = Math.max(Math.abs(w), Math.abs(h) / ratio, 24);
    w = Math.sign(cx - ax) * size; h = Math.sign(cy - ay) * size * ratio;
  }
  return { ...s, x1: Math.min(ax, ax + w), y1: Math.min(ay, ay + h), x2: Math.max(ax, ax + w), y2: Math.max(ay, ay + h) };
}

function paintHandles(ctx, scale) {
  const s = shapes[selected];
  if (!s || !RESIZABLE.includes(s.type)) return;
  const size = 10 * scale;
  ctx.save(); ctx.setLineDash([]); ctx.fillStyle = '#ffffff'; ctx.strokeStyle = '#007aff'; ctx.lineWidth = 1.5 * scale;
  for (const [x, y] of corners(s)) { ctx.fillRect(x - size / 2, y - size / 2, size, size); ctx.strokeRect(x - size / 2, y - size / 2, size, size); }
  ctx.restore();
}

function syncImageBar() { $('#imagebar').hidden = !(shapes[selected]?.type === 'image'); }

function reorder(front) {
  const s = shapes[selected];
  if (!s) return;
  const rest = shapes.filter((_, i) => i !== selected);
  change(front ? [...rest, s] : [s, ...rest]);
  selected = front ? shapes.length - 1 : 0;
  paint();
}

async function fileImage(blob) {
  if (!blob) return;
  await addImage(await createImageBitmap(blob));
}

document.addEventListener('paste', e => {
  if (/^(INPUT|TEXTAREA)$/.test(e.target.tagName) || !$('#history').hidden || !overlay.hidden) return;
  const item = [...e.clipboardData.items].find(i => i.type.startsWith('image/'));
  if (item) { e.preventDefault(); fileImage(item.getAsFile()).catch(err => toast(t('failed')(err))); }
});
document.getElementById('addfile').addEventListener('change', e => { [...e.target.files].reduce((p, f) => p.then(() => fileImage(f)), Promise.resolve()).catch(err => toast(t('failed')(err))); e.target.value = ''; });
