function invokeTauri(command, args = {}) {
  return window.__TAURI__?.core?.invoke?.(command, args) ??
    window.__TAURI_INTERNALS__?.invoke?.(command, args) ??
    Promise.reject(new Error('Tauri API no disponible'));
}

const selectFile = options => invokeTauri('select_file', { options: options });
const saveFile = options => invokeTauri('save_file', { options: options });

async function selectExcelFile(targetId) {
  try {
    const selected = await selectFile({
      multiple: false,
      filters: [{ name: 'Archivos Excel', extensions: ['xlsx'] }]
    });
    if (selected) {
      document.getElementById(targetId).value = selected;
    }
  } catch (e) {
    output('Error al seleccionar archivo: ' + e.toString(), true);
  }
}

async function unlockExcel() {
  try {
    const path = document.getElementById('unlockPath').value;
    const password = document.getElementById('unlockPassword').value || null;
    if (!path) { output('Selecciona un archivo Excel primero', true); return; }
    const result = await invokeTauri('unlock_excel', { path, password });
    output(result);
  } catch (e) { output(e.toString(), true); }
}

function showTab(id) {
  document.querySelectorAll('.tab').forEach(t => t.classList.remove('active'));
  document.querySelectorAll('.tab-content').forEach(c => c.classList.remove('active'));
  document.querySelector(`.tab[onclick="showTab('${id}')"]`).classList.add('active');
  document.getElementById(id).classList.add('active');
}

function output(msg, isError = false) {
  document.getElementById('output').innerHTML = `<span class="${isError ? 'error' : 'success'}">${msg}</span>`;
}

async function selectZipFile(targetId) {
  try {
    const selected = await selectFile({
      multiple: false,
      filters: [{ name: 'Archivos ZIP', extensions: ['zip'] }]
    });
    if (selected) {
      document.getElementById(targetId).value = selected;
    }
  } catch (e) {
    output('Error al seleccionar archivo: ' + e.toString(), true);
  }
}

async function selectFolder(targetId) {
  try {
    const selected = await selectFile({
      directory: true,
      multiple: false
    });
    if (selected) {
      document.getElementById(targetId).value = selected;
    }
  } catch (e) {
    output('Error al seleccionar carpeta: ' + e.toString(), true);
  }
}

async function selectSaveZip(targetId) {
  try {
    const selected = await saveFile({
      filters: [{ name: 'Archivos ZIP', extensions: ['zip'] }]
    });
    if (selected) {
      document.getElementById(targetId).value = selected;
    }
  } catch (e) {
    output('Error al seleccionar destino: ' + e.toString(), true);
  }
}

async function selectMultipleFiles(targetId) {
  try {
    const selected = await selectFile({
      multiple: true
    });
    if (selected) {
      const current = document.getElementById(targetId).value;
      const files = typeof selected === 'string' ? JSON.parse(selected) : selected;
      const newFiles = files.join(', ');
      document.getElementById(targetId).value = current ? current + ', ' + newFiles : newFiles;
    }
  } catch (e) {
    output('Error al seleccionar archivos: ' + e.toString(), true);
  }
}

async function listZip() {
  try {
    const path = document.getElementById('listPath').value;
    if (!path) { output('Selecciona un archivo ZIP primero', true); return; }
    const result = await invokeTauri('list_zip', { path });
    let html = `Total: ${result.file_count} archivos, ${result.dir_count} directorios\n\n`;
    result.entries.forEach(e => {
      const icon = e.is_dir ? '\ud83d\udcc1' : '\ud83d\udcc4';
      html += `${icon} ${e.name} (${formatSize(e.size)})\n`;
    });
    output(html);
  } catch (e) { output(e.toString(), true); }
}

async function extractZip() {
  try {
    const path = document.getElementById('extractPath').value;
    const destination = document.getElementById('extractDest').value;
    if (!path || !destination) { output('Completa ambos campos', true); return; }
    const result = await invokeTauri('extract_zip', { path, destination });
    output(result);
  } catch (e) { output(e.toString(), true); }
}

async function readFile() {
  try {
    const path = document.getElementById('readPath').value;
    const entry = document.getElementById('readEntry').value;
    if (!path || !entry) { output('Completa ambos campos', true); return; }
    const result = await invokeTauri('read_file', { path, entry });
    output(result);
  } catch (e) { output(e.toString(), true); }
}

async function createZip() {
  try {
    const output_path = document.getElementById('createOutput').value;
    const filesStr = document.getElementById('createFiles').value;
    const files = filesStr.split(',').map(f => f.trim()).filter(f => f);
    if (!output_path || files.length === 0) { output('Completa todos los campos', true); return; }
    const result = await invokeTauri('create_zip', { output: output_path, files });
    output(result);
  } catch (e) { output(e.toString(), true); }
}

async function replaceFile() {
  try {
    const path = document.getElementById('replacePath').value;
    const entry = document.getElementById('replaceEntry').value;
    const content = document.getElementById('replaceContent').value;
    if (!path || !entry || !content) { output('Completa todos los campos', true); return; }
    const result = await invokeTauri('replace_file', { path, entry, content });
    output(result);
  } catch (e) { output(e.toString(), true); }
}

function formatSize(bytes) {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return (bytes / Math.pow(k, i)).toFixed(1) + ' ' + sizes[i];
}
