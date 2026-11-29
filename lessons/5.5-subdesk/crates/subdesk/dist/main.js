const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);

function show(cues) {
  $('cues').replaceChildren(...cues.map((c, i) => {
    const li = document.createElement('li');
    const input = Object.assign(document.createElement('input'), { type: 'text', value: c.text });
    input.addEventListener('change', () => run('edit_text', { index: i, text: input.value }));
    li.append(`${(c.startMs / 1000).toFixed(3)}s `, input);
    return li;
  }));
}

async function run(cmd, args = {}) {
  try {
    const out = await invoke(cmd, args);
    if (Array.isArray(out)) show(out);
  } catch (e) {
    $('status').textContent = 'Error: ' + e;
  }
}

listen('doc-changed', (e) => {
  const s = e.payload;
  $('status').textContent = `${s.path ?? 'untitled'}: ${s.count} cues${s.dirty ? ' (unsaved)' : ''}`;
});
$('open').onclick = () => run('open', { path: $('path').value });
$('shift').onclick = () => run('shift', { ms: Number($('ms').value) });
$('undo').onclick = () => run('undo');
$('save').onclick = () => run('save', {});
