// 히스토리: 모든 캡처를 자동 보관한다. 항목을 열면 주석까지 다시 편집한다.
'use strict';
let histId = null, histSaved = null, histTimer = null, histItems = [], histPicked = new Set(), histLast = null, histTrash = [], histUrls = [];
const histDays = () => +(store.get('histDays') ?? 7);  // 0이면 보관하지 않음

const pngBytes = async canvas => new Uint8Array(await (await new Promise(r => canvas.toBlob(r, 'image/png'))).arrayBuffer());
const histPut = (id, part, bytes) => invoke('history_put', bytes, { headers: { id, part } });

// 새 캡처를 편집기에 올릴 때 부른다
function histNew() {
  flushHistory();
  histId = histDays() ? String(Date.now()) : null;
  histSaved = null;
  queueHistory();
}

function queueHistory() {
  if (!histId) return;
  clearTimeout(histTimer);
  histTimer = setTimeout(flushHistory, 600);
}

// 지금 상태를 저장한다. 바탕 그림은 바뀌었을 때만 다시 쓴다
function flushHistory() {
  clearTimeout(histTimer);
  if (!histId || !base) return Promise.resolve();
  const id = histId, image = base, list = shapes, writeBase = histSaved !== image;
  histSaved = image;
  return (async () => {
    const out = document.createElement('canvas');
    Draw.render(out, image, list);
    if (writeBase) await histPut(id, 'base', await pngBytes(image));
    await histPut(id, 'shapes', new TextEncoder().encode(JSON.stringify(list)));
    await histPut(id, 'image', await pngBytes(out));
  })().catch(e => { histSaved = null; toast(t('failed')(e)); });
}

async function histImage(id, part) {
  const bytes = await invoke('history_get', { id, part });
  return new Blob([bytes], { type: 'image/png' });
}

async function openHistory() {
  closePopups(); commitText();
  await flushHistory();
  histItems = await invoke('history_list');
  histPicked.clear(); histLast = null;
  $('#history').hidden = false;
  document.body.classList.add('in-history');
  renderHistory();
}

function closeHistory() {
  $('#history').hidden = true;
  document.body.classList.remove('in-history');
  histUrls.forEach(URL.revokeObjectURL); histUrls = [];
  requestAnimationFrame(paint);
}

const histWhen = id => new Date(+id).toLocaleString(lang === 'ko' ? 'ko-KR' : 'en-US', { month: 'numeric', day: 'numeric', hour: '2-digit', minute: '2-digit' });

function renderHistory() {
  histUrls.forEach(URL.revokeObjectURL); histUrls = [];
  $('#histempty').hidden = histItems.length > 0;
  $('#histoff').textContent = histDays() ? t('histkeep')(histDays()) : t('histdisabled');
  $('#tiles').replaceChildren(...histItems.map(({ id }, index) => {
    const img = el('img', { alt: histWhen(id), loading: 'lazy' });
    histImage(id, 'image').then(b => { img.src = URL.createObjectURL(b); histUrls.push(img.src); }, () => {});
    const check = el('input', { type: 'checkbox', checked: histPicked.has(id), ariaLabel: histWhen(id) });
    const tile = el('div', { className: 'tile', tabIndex: 0 }, el('label', { className: 'tile-check' }, check), el('div', { className: 'thumb' }, img), el('div', { className: 'tile-info', textContent: histWhen(id) }));
    tile.dataset.id = id;
    tile.addEventListener('click', e => {
      // 체크·Ctrl은 추가/제거, Shift는 범위, 그냥 누르면 연다
      if (e.shiftKey && histLast !== null) {
        histItems.slice(Math.min(histLast, index), Math.max(histLast, index) + 1).forEach(i => histPicked.add(i.id));
      } else if (e.ctrlKey || e.metaKey || e.target.closest('.tile-check')) {
        if (e.target !== check && e.target.closest('.tile-check')) return;  // label 클릭은 check 클릭으로 다시 온다
        histPicked.has(id) ? histPicked.delete(id) : histPicked.add(id);
        histLast = index;
      } else {
        openItem(id).catch(err => toast(t('failed')(err)));
        return;
      }
      markHistory();
    });
    return tile;
  }));
  markHistory();
}

function markHistory() {
  document.querySelectorAll('#tiles .tile').forEach(e => {
    const on = histPicked.has(e.dataset.id);
    e.classList.toggle('on', on);
    e.querySelector('input').checked = on;
  });
  const n = histPicked.size;
  $('#histcount').textContent = `${n.toLocaleString()}/${histItems.length.toLocaleString()}`;
  $('[data-act=histcopy]').disabled = n !== 1;
  $('[data-act=histdelete]').disabled = n === 0;
}

async function openItem(id) {
  const [baseBlob, shapeBytes] = await Promise.all([histImage(id, 'base'), invoke('history_get', { id, part: 'shapes' }).catch(() => null)]);
  const bmp = await createImageBitmap(baseBlob);
  const image = cut(bmp, 0, 0, bmp.width, bmp.height);
  closeHistory();
  edit(image, false);
  histId = id; histSaved = image;
  if (shapeBytes) shapes = JSON.parse(new TextDecoder().decode(new Uint8Array(shapeBytes)));
  await Promise.all(shapes.filter(s => s.type === 'image').map(s => Draw.load(s.data)));
  paint();
}

async function deletePicked() {
  const ids = [...histPicked];
  if (!ids.length) return;
  if (ids.includes(histId)) { clearTimeout(histTimer); histId = null; }
  await invoke('history_delete', { ids });
  histTrash.push(ids);
  histItems = histItems.filter(i => !histPicked.has(i.id));
  histPicked.clear(); histLast = null;
  renderHistory();
  toast(t('deleted')(ids.length));
}

async function restoreDeleted() {
  const ids = histTrash.pop();
  if (!ids) return;
  await invoke('history_restore', { ids });
  histItems = await invoke('history_list');
  renderHistory();
}

async function copyPicked() {
  if (histPicked.size !== 1) return;
  const [id] = histPicked;
  await invoke('copy_image', new Uint8Array(await (await histImage(id, 'image')).arrayBuffer()));
  toast(t('copied'));
}

function historyKey(e) {
  const code = e.code;
  if (e.key === 'Escape') closeHistory();
  else if (e.key === 'Delete') deletePicked();
  else if ((e.ctrlKey || e.metaKey) && code === 'KeyZ') restoreDeleted();
  else if ((e.ctrlKey || e.metaKey) && code === 'KeyA') { e.preventDefault(); histItems.forEach(i => histPicked.add(i.id)); markHistory(); }
  else if ((e.ctrlKey || e.metaKey) && code === 'KeyC') copyPicked();
  else if ((e.ctrlKey || e.metaKey) && code === 'KeyN') { e.preventDefault(); closeHistory(); run('region'); }
  else if (e.key === 'Enter' && e.target.classList.contains('tile')) e.target.click();
}
