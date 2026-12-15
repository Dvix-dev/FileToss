"use strict";

const $ = (s) => document.querySelector(s);
const IMG = new Set([".jpg", ".jpeg", ".png", ".gif", ".webp", ".bmp", ".avif", ".svg", ".ico", ".jfif"]);
const VID = new Set([".mp4", ".webm", ".mov", ".m4v", ".mkv", ".ogv"]);
const AUD = new Set([".mp3", ".wav", ".ogg", ".flac", ".m4a", ".aac", ".opus", ".weba"]);
const BIN_DELAY = 4000;

/* ---------------- languages ---------------- */

const I18N = {
  en: {
    docTitle: "FileToss - Find what fills your PC",
    homeTitle: "Back to start",
    binLabel: "Recycle Bin",
    emptyBin: "Empty bin",
    emptyBinTitle: "Space is only freed once the Recycle Bin is emptied",
    freeDeletes: "Free deletes",
    freeToday: "Free today",
    unlockShort: "Unlock",
    heroTitle: "Find what<br>fills your <em>PC</em>",
    heroLede: "Pick a place and FileToss finds what's filling it, biggest space-wasters first. Toss left to bin, right to keep. Everything goes to the Recycle Bin, so nothing goes by accident.",
    weighBtn: "Weigh it",
    usualSpots: "Usual suspects",
    wholeDrives: "Whole drives <span class=\"dim\">(slower)</span>",
    scanLabel: "Weighing",
    scanFilesZero: "0 files",
    cancelScanHtml: "Cancel <kbd>Esc</kbd>",
    modeChildren: "In this folder",
    modeTopFiles: "Biggest files inside",
    showKept: "show kept",
    freedThisSession: "Freed this session",
    binBtnHtml: "<kbd>&larr;</kbd> Bin",
    keepBtnHtml: "Keep <kbd>&rarr;</kbd>",
    prevTitle: "Previous",
    nextTitle: "Skip",
    hintOpenFolder: "<kbd>Enter</kbd> open folder",
    hintUp: "<kbd>Backspace</kbd> up a level",
    hintUndo: "<kbd>Z</kbd> undo",
    hintPlay: "<kbd>Space</kbd> play/pause",
    hintExplorer: "<kbd>E</kbd> show in Explorer",
    hintOpenFile: "<kbd>O</kbd> open file",
    hintSwitchList: "<kbd>Tab</kbd> switch list",
    paywallKickerDefault: "Today's free 1 GB is used up",
    paywallTitleDefault: "Unlock unlimited deletes",
    pwItem1: "1 GB of free deletes every day",
    pwItem2: "Unlimited deletes on this PC and on phones over USB",
    pwItem3: "Offline license: no account and no internet needed",
    pwKeyLabel: "Have a license key? Paste it here",
    pwUnlock: "Unlock",
    pwCloseHtml: "Not now <kbd>Esc</kbd>",
    unlimited: "Unlimited",
    unlocked: "Unlocked",
    unlimitedDeletes: "Unlimited deletes",
    keyForEmail: "Key for {email}. Paste a different key to replace it.",
    replaceKey: "Paste a different key to replace it.",
    overFree: "Over today's free 1 GB",
    freeLeftToday: "{left} of free deletes left today",
    freeFor: "Free up {size}",
    deleteUnlimitedFor: "Unlock unlimited deletes",
    paywallItemWhy: "<b>{name}</b> is {size}. You've used {used} of today's free 1 GB. It resets tomorrow, or unlock it now.",
    paywallGenericWhy: "Reviewing files is free. Deleting is free up to 1 GB a day, and you've used {used} today.",
    toastUnlocked: "Unlocked. Deletes are unlimited now.",
    driveFree: "{size} free",
    driveUsedPct: "{pct}% used",
    phoneLooking: "Looking for connected phones…",
    phoneSuffix: "/ phone",
    phoneInfo: "Phone storage is read over USB, so weighing is slower — sizes fill in live and you can start judging straight away.<br><b>Deleting from a phone is permanent: there's no Recycle Bin.</b>",
    phoneFreeOf: "{free} free of {total}",
    everything: "Everything",
    wholeStorage: "whole {name} (slow)",
    itemsCount: "{size} · {items} items",
    usedSize: "{size} used",
    scanningPhone: "reading the phone…",
    scanFilesLive: "{files} files · {secs}s",
    scanFilesSoFar: "{count} files so far",
    folder: "Folder",
    fileWord: "File",
    countFiles: "{count} files",
    countFilesSoFar: "{count} files so far",
    modified: "modified {date}",
    keptEarlier: "kept earlier",
    keptTag: "kept",
    stillWeighing: "still weighing…",
    pctOfFolder: "{pct}% of this folder",
    pctOfFolderLow: "&lt;0.1% of this folder",
    cloudWord: "cloud",
    previewCloudSkipped: "Preview skipped so it doesn't download",
    cantRenderImage: "Can't render this image",
    cantPlayCodec: "Browser can't play this codec — press <kbd>O</kbd> to open it",
    spaceToPlay: "<kbd>Space</kbd> to play",
    lookingInside: "looking inside",
    nothingInside: "Nothing inside",
    emptyWord: "empty",
    lockedWord: "locked",
    moreItems: "+ {n} more",
    dirHint: "Press <kbd>Enter</kbd> to go inside and see what each of these weighs",
    noPreview: "No preview for this type — <kbd>O</kbd> opens it, <kbd>E</kbd> shows it in Explorer",
    cleared: "Cleared",
    nothingLeft: "Nothing left to judge here.",
    doneHints: "<kbd>Backspace</kbd> go up a level &nbsp; <kbd>Tab</kbd> switch list &nbsp; <kbd>R</kbd> rescan",
    warnPhonePermanent: "On the phone — deleting is permanent, there's no Recycle Bin for phones.",
    warnLocked: "Locked — {reason}",
    warnCloudOnly: "Online-only OneDrive file — not using space on this PC.",
    warnCloudContains: "Also contains {size} of online-only files (not counted).",
    stampBin: "BIN",
    stampKeep: "KEEP",
    toastStillWeighing: "Still weighing this folder — give it a moment, or judge something else first",
    verbDeletingPhone: "Deleting from phone (permanent)",
    verbBinning: "Binning",
    toastBinning: "{verb}: <b>{name}</b> ({size}) — <kbd>Z</kbd> to undo",
    toastBinHint: "Binned files still take up space until the Recycle Bin is emptied. Click <b>Empty bin</b> at the top when you're done.",
    actionDelete: "delete",
    actionBin: "bin",
    toastCant: "Couldn't {action} {name}: {message}",
    toastNothingUndo: "Nothing to undo",
    toastAlreadyPhone: "{name} was already deleted from the phone — that can't be undone",
    toastAlreadyBin: "{name} is already in the Recycle Bin — restore it from there if needed",
    toastBack: "Back: {name}",
    toastCopyPhone: "Copying {name} from the phone to open it…",
    toastConfirmBin: "Confirm in the Windows dialog — it may pop up behind this window",
    toastBinEmptied: "Recycle Bin emptied. The space is free on your drive now.",
    onPhoneIn: "on the phone in {path}",
    onDiskIn: "on disk in {path}",
    stillWeighingLedger: "still weighing {count}",
    onlineOnly: "+{size} online-only",
    unreadable: "{n} unreadable",
    freedOnPhone: "Freed on phone",
    binnedSession: "Binned this session",
    toJudge: "{n} to judge",
    nothingHere: "Nothing here.",
    dirTag: "[DIR]",
    phoneCrumbs: "(phone)",
  },
  es: {
    docTitle: "FileToss - Encuentra lo que llena tu PC",
    homeTitle: "Volver al inicio",
    binLabel: "Papelera",
    emptyBin: "Vaciar papelera",
    emptyBinTitle: "El espacio solo se libera al vaciar la Papelera",
    freeDeletes: "Borrados gratis",
    freeToday: "Gratis hoy",
    unlockShort: "Activar",
    heroTitle: "Encuentra<br>lo que llena tu <em>PC</em>",
    heroLede: "Elige un lugar y FileToss te enseña qué lo está llenando, empezando por lo que más ocupa. Desliza a la izquierda para tirar y a la derecha para conservar. Todo va a la Papelera, así que nada se borra por accidente.",
    weighBtn: "Pésalo",
    usualSpots: "Sospechosos habituales",
    wholeDrives: "Unidades completas <span class=\"dim\">(más lento)</span>",
    scanLabel: "Pesando",
    scanFilesZero: "0 archivos",
    cancelScanHtml: "Cancelar <kbd>Esc</kbd>",
    modeChildren: "En esta carpeta",
    modeTopFiles: "Archivos más grandes",
    showKept: "mostrar conservados",
    freedThisSession: "Liberado en esta sesión",
    binBtnHtml: "<kbd>&larr;</kbd> Tirar",
    keepBtnHtml: "Conservar <kbd>&rarr;</kbd>",
    prevTitle: "Anterior",
    nextTitle: "Siguiente",
    hintOpenFolder: "<kbd>Enter</kbd> abrir carpeta",
    hintUp: "<kbd>Backspace</kbd> subir un nivel",
    hintUndo: "<kbd>Z</kbd> deshacer",
    hintPlay: "<kbd>Space</kbd> reproducir/pausar",
    hintExplorer: "<kbd>E</kbd> ver en el Explorador",
    hintOpenFile: "<kbd>O</kbd> abrir archivo",
    hintSwitchList: "<kbd>Tab</kbd> cambiar lista",
    paywallKickerDefault: "Ya has usado el 1 GB gratis de hoy",
    paywallTitleDefault: "Desbloquea los borrados ilimitados",
    pwItem1: "1 GB de borrados gratis cada día",
    pwItem2: "Borrados ilimitados en este PC y en teléfonos por USB",
    pwItem3: "Licencia sin conexión: no necesita cuenta ni internet",
    pwKeyLabel: "¿Tienes una clave de licencia? Pégala aquí",
    pwUnlock: "Desbloquear",
    pwCloseHtml: "Ahora no <kbd>Esc</kbd>",
    unlimited: "Ilimitado",
    unlocked: "Desbloqueado",
    unlimitedDeletes: "Borrados ilimitados",
    keyForEmail: "Clave para {email}. Pega otra clave para cambiarla.",
    replaceKey: "Pega otra clave para cambiarla.",
    overFree: "Supera el 1 GB gratis de hoy",
    freeLeftToday: "Te quedan {left} de borrado gratis hoy",
    freeFor: "Libera {size}",
    deleteUnlimitedFor: "Desbloquea los borrados ilimitados",
    paywallItemWhy: "<b>{name}</b> pesa {size}. Has usado {used} del 1 GB gratis de hoy. Se reinicia mañana o desbloquéalo ahora.",
    paywallGenericWhy: "Revisar archivos es gratis. Borrar es gratis hasta 1 GB al día y hoy has usado {used}.",
    toastUnlocked: "Desbloqueado. Ya puedes borrar sin límites.",
    driveFree: "{size} libres",
    driveUsedPct: "{pct}% usado",
    phoneLooking: "Buscando teléfonos conectados…",
    phoneSuffix: "/ teléfono",
    phoneInfo: "El almacenamiento del teléfono se lee por USB, por eso pesarlo es más lento: los tamaños aparecen en directo y puedes empezar a decidir enseguida.<br><b>Borrar en un teléfono es permanente: no hay Papelera.</b>",
    phoneFreeOf: "{free} libres de {total}",
    everything: "Todo",
    wholeStorage: "todo {name} (lento)",
    itemsCount: "{size} · {items} elementos",
    usedSize: "{size} usado",
    scanningPhone: "leyendo el teléfono…",
    scanFilesLive: "{files} archivos · {secs} s",
    scanFilesSoFar: "{count} archivos hasta ahora",
    folder: "Carpeta",
    fileWord: "Archivo",
    countFiles: "{count} archivos",
    countFilesSoFar: "{count} archivos hasta ahora",
    modified: "modificado {date}",
    keptEarlier: "conservado antes",
    keptTag: "conservado",
    stillWeighing: "midiendo…",
    pctOfFolder: "{pct}% de esta carpeta",
    pctOfFolderLow: "&lt;0,1 % de esta carpeta",
    cloudWord: "nube",
    previewCloudSkipped: "Vista previa omitida para no descargarlo",
    cantRenderImage: "No se puede mostrar esta imagen",
    cantPlayCodec: "El navegador no reproduce este códec — pulsa <kbd>O</kbd> para abrirlo",
    spaceToPlay: "<kbd>Space</kbd> para reproducir",
    lookingInside: "mirando dentro",
    nothingInside: "No hay nada dentro",
    emptyWord: "vacío",
    lockedWord: "bloqueado",
    moreItems: "+ {n} más",
    dirHint: "Pulsa <kbd>Enter</kbd> para entrar y ver cuánto pesa cada cosa",
    noPreview: "Sin vista previa para este tipo — <kbd>O</kbd> lo abre y <kbd>E</kbd> lo muestra en el Explorador",
    cleared: "Todo revisado",
    nothingLeft: "No queda nada por decidir aquí.",
    doneHints: "<kbd>Backspace</kbd> subir un nivel &nbsp; <kbd>Tab</kbd> cambiar lista &nbsp; <kbd>R</kbd> volver a analizar",
    warnPhonePermanent: "En el teléfono — borrar es permanente, no hay Papelera para teléfonos.",
    warnLocked: "Bloqueado — {reason}",
    warnCloudOnly: "Archivo de OneDrive solo en línea — no ocupa espacio en este PC.",
    warnCloudContains: "También contiene {size} de archivos solo en línea (no contados).",
    stampBin: "FUERA",
    stampKeep: "QUEDA",
    toastStillWeighing: "Todavía estoy midiendo esta carpeta — dale un momento o decide otra cosa primero",
    verbDeletingPhone: "Borrando del teléfono (permanente)",
    verbBinning: "Tirando a la papelera",
    toastBinning: "{verb}: <b>{name}</b> ({size}) — <kbd>Z</kbd> para deshacer",
    toastBinHint: "Los archivos tirados siguen ocupando espacio hasta vaciar la Papelera. Pulsa <b>Vaciar papelera</b> arriba cuando termines.",
    actionDelete: "borrar",
    actionBin: "tirar",
    toastCant: "No se pudo {action} {name}: {message}",
    toastNothingUndo: "Nada que deshacer",
    toastAlreadyPhone: "{name} ya se borró del teléfono — eso no se puede deshacer",
    toastAlreadyBin: "{name} ya está en la Papelera — restáuralo desde allí si lo necesitas",
    toastBack: "Deshecho: {name}",
    toastCopyPhone: "Copiando {name} del teléfono para abrirlo…",
    toastConfirmBin: "Confirma en el diálogo de Windows — puede aparecer detrás de esta ventana",
    toastBinEmptied: "Papelera vaciada. El espacio ya está libre en tu disco.",
    onPhoneIn: "en el teléfono en {path}",
    onDiskIn: "en disco en {path}",
    stillWeighingLedger: "midiendo todavía {count}",
    onlineOnly: "+{size} solo en línea",
    unreadable: "{n} ilegibles",
    freedOnPhone: "Liberado en teléfono",
    binnedSession: "Tirado en esta sesión",
    toJudge: "{n} por decidir",
    nothingHere: "No hay nada aquí.",
    dirTag: "[CARPETA]",
    phoneCrumbs: "(teléfono)",
  },
};

const savedLang = (() => {
  try { return localStorage.getItem("filetoss.lang"); } catch { return null; }
})();
let LANG = savedLang === "en" || savedLang === "es"
  ? savedLang
  : ((navigator.language || "").toLowerCase().startsWith("es") ? "es" : "en");

function t(k, vars) {
  let s = (I18N[LANG] && I18N[LANG][k]) || I18N.en[k] || k;
  if (vars) {
    for (const [name, val] of Object.entries(vars)) s = s.split(`{${name}}`).join(String(val));
  }
  return s;
}

const locale = () => (LANG === "es" ? "es-ES" : "en-US");
const num = (n) => Number(n || 0).toLocaleString(locale());

/* ---------------- server message translation (Spanish) ---------------- */

const SPOT_ES = {
  "Downloads": "Descargas",
  "Desktop": "Escritorio",
  "Videos": "Vídeos",
  "Documents": "Documentos",
  "Pictures": "Imágenes",
  "Music": "Música",
  "AppData Local": "AppData Local",
  "Home": "Inicio",
  "Temp": "Temp",
  "DCIM": "DCIM",
  "Download": "Descargas",
  "Movies": "Películas",
  "Recordings": "Grabaciones",
};

const STORAGE_ES = {
  "Internal storage": "Almacenamiento interno",
  "Internal shared storage": "Almacenamiento interno compartido",
  "SD card": "Tarjeta SD",
  "Memory card": "Tarjeta de memoria",
  "Phone": "Teléfono",
};

const spotLabel = (raw) => (LANG === "es" ? (SPOT_ES[raw] || raw) : raw);
const storageLabel = (raw) => (LANG === "es" ? (STORAGE_ES[raw] || raw) : raw);

const SERVER_ES = {
  "Drive roots can't be binned.": "No se pueden tirar las raíces de las unidades.",
  "This is a core user folder - open it and bin things inside instead.": "Esta es una carpeta principal del usuario: ábrela y tira cosas de dentro.",
  "System / installed-program files. Uninstall apps via Windows Settings instead.": "Archivos del sistema o de programas instalados. Desinstala las apps desde Configuración de Windows.",
  "Windows system file.": "Archivo del sistema de Windows.",
  "AppData: apps store settings here. Temp/cache folders are usually safe; others may break an app.": "AppData: las apps guardan ajustes aquí. Las carpetas Temp/caché suelen ser seguras; otras pueden romper una app.",
  "That's the whole phone or a whole storage - open it and delete things inside.": "Ese es todo el teléfono o todo un almacenamiento: ábrelo y borra cosas de dentro.",
  "The Android system folder holds every app's data. Open it to look, but it can't be deleted whole.": "La carpeta Android del sistema guarda los datos de todas las apps. Ábrela para mirar, pero no se puede borrar entera.",
  "App data: deleting can reset or break that app (game downloads in 'obb' will re-download).": "Datos de app: borrar puede reiniciar o romper esa app (las descargas de juegos en 'obb' se volverán a descargar).",
  "That key isn't valid. Paste the whole line, starting with FILETOSS-.": "Esa clave no es válida. Pega la línea completa, empezando por FILETOSS-.",
  "That folder doesn't exist.": "Esa carpeta no existe.",
  "not found": "No encontrado.",
  "Invalid JSON body.": "Cuerpo JSON no válido.",
  "Already gone.": "Ya no existe.",
  "Couldn't read the file.": "No se pudo leer el archivo.",
  "Couldn't stream the file.": "No se pudo transmitir el archivo.",
  "Phone path has no device name.": "La ruta del teléfono no tiene nombre de dispositivo.",
  "Scan cancelled": "Análisis cancelado",
  "Not a zip archive (too small).": "No es un archivo ZIP (demasiado pequeño).",
  "Not a zip archive (no end record).": "No es un archivo ZIP (falta el registro final).",
  "Invalid ZIP central directory.": "Directorio central ZIP no válido.",
  "Invalid ZIP central directory entry.": "Entrada del directorio central ZIP no válida.",
  "Today's free 1 GB is used up. It resets tomorrow.": "Ya has usado el 1 GB gratis de hoy. Se reinicia mañana.",
  "Cancelled - item was not removed.": "Cancelado: el elemento no se eliminó.",
};

function trServer(msg) {
  const s = String(msg == null ? "" : msg);
  if (LANG !== "es" || !s) return s;
  if (SERVER_ES[s]) return SERVER_ES[s];
  let m;
  if ((m = s.match(/^Windows refused \(code (0x[0-9a-f]+)\)\. The file may be open in another program\.$/i))) {
    return `Windows lo rechazó (código ${m[1]}). Puede que el archivo esté abierto en otro programa.`;
  }
  if ((m = s.match(/^Windows couldn't open it \(code (\d+)\)\.$/))) {
    return `Windows no pudo abrirlo (código ${m[1]}).`;
  }
  if ((m = s.match(/^Couldn't save your key: ([\s\S]*)$/))) {
    return `No se pudo guardar tu clave: ${m[1]}`;
  }
  if ((m = s.match(/^Phone '(.+)' isn't connected \(unlock it and pick File Transfer\)\.$/))) {
    return `El teléfono '${m[1]}' no está conectado (desbloquéalo y elige Transferencia de archivos).`;
  }
  if ((m = s.match(/^'(.+)' not found on the phone$/))) {
    return `'${m[1]}' no se encontró en el teléfono`;
  }
  if ((m = s.match(/^Couldn't start scan: ([\s\S]*)$/))) {
    return `No se pudo iniciar el análisis: ${m[1]}`;
  }
  if ((m = s.match(/^Phone task failed: ([\s\S]*)$/))) {
    return `La tarea del teléfono falló: ${m[1]}`;
  }
  if ((m = s.match(/^Phone lookup failed: ([\s\S]*)$/))) {
    return `No se pudo buscar el teléfono: ${m[1]}`;
  }
  if ((m = s.match(/^Phone delete failed: ([\s\S]*)$/))) {
    return `No se pudo borrar en el teléfono: ${m[1]}`;
  }
  if ((m = s.match(/^Delete failed: ([\s\S]*)$/))) {
    return `No se pudo borrar: ${m[1]}`;
  }
  if ((m = s.match(/^Empty bin failed: ([\s\S]*)$/))) {
    return `No se pudo vaciar la Papelera: ${m[1]}`;
  }
  return s
    .replace(/Access is denied\./g, "Acceso denegado.")
    .replace(/The system cannot find the file specified\./g, "El sistema no encuentra el archivo especificado.");
}

function applyStatic() {
  document.documentElement.lang = LANG;
  document.title = t("docTitle");
  document.querySelectorAll("[data-i18n]").forEach((el) => { el.textContent = t(el.dataset.i18n); });
  document.querySelectorAll("[data-i18n-html]").forEach((el) => { el.innerHTML = t(el.dataset.i18nHtml); });
  document.querySelectorAll("[data-i18n-title]").forEach((el) => { el.title = t(el.dataset.i18nTitle); });
  document.querySelectorAll(".lang-btn").forEach((b) => {
    const on = b.dataset.lang === LANG;
    b.classList.toggle("on", on);
    b.setAttribute("aria-pressed", on ? "true" : "false");
  });
}

const S = {
  result: null,
  cache: new Map(),
  mode: "children",
  sel: 0,
  showKept: false,
  pending: new Map(),          // key -> {item, timer}
  kept: new Set(JSON.parse(localStorage.getItem("filetoss.kept") || "[]")),
  undo: [],
  freed: { pc: 0, phone: 0 },
  polling: null,
  previewToken: 0,
  info: null,
  bin: null,
  phones: null,
  pwItem: null,
};

const isPhonePath = (p) => p.toLowerCase().startsWith("mtp:");
const onPhone = () => !!(S.result && isPhonePath(S.result.root));

const key = (p) => p.toLowerCase().replace(/[\\/]+$/, "");
const under = (child, parent) => key(child).startsWith(key(parent) + "\\");
const fileUrl = (p) => "/api/file?path=" + encodeURIComponent(p);
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));

function fmt(n) {
  if (!n || n < 0) return "0 B";
  const u = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  while (n >= 1024 && i < u.length - 1) { n /= 1024; i++; }
  return (i === 0 ? n : n < 10 ? n.toFixed(2) : n < 100 ? n.toFixed(1) : n.toFixed(0)) + " " + u[i];
}
const fmtDate = (v) => v ? new Date(v * 1000).toLocaleDateString(locale(), { year: "numeric", month: "short", day: "numeric" }) : "—";
const ext = (it) => it.isDir ? "" : it.ext || "";

async function api(path, body) {
  const opts = body === undefined ? {} : { method: "POST", headers: { "Content-Type": "application/json", "X-FileToss": "1" }, body: JSON.stringify(body) };
  const res = await fetch(path, opts);
  const data = await res.json().catch(() => ({}));
  if (!res.ok) throw Object.assign(new Error(data.error || res.statusText), { data });
  return data;
}

/* ---------------- free allowance and paywall ---------------- */

const pendingBytes = () => [...S.pending.values()].reduce((n, p) => n + p.item.size, 0);
const freeLeft = () => S.lic ? Math.max(0, S.lic.allowance - S.lic.freed - pendingBytes()) : Infinity;
const paywalled = (it) => S.lic && !S.lic.licensed && it.size > freeLeft();

function renderPlan() {
  const box = $("#planBox");
  if (!S.lic) return;
  box.classList.toggle("paid", S.lic.licensed);
  box.classList.toggle("low", !S.lic.licensed && freeLeft() < 100 * 1024 ** 2);
  $("#planLabel").textContent = S.lic.licensed ? "FileToss" : t("freeToday");
  $("#planValue").textContent = S.lic.licensed ? t("unlimited") : fmt(freeLeft());
}

function showPaywall(it) {
  S.pwItem = it || null;
  const m = $("#paywall");
  const paid = S.lic && S.lic.licensed;
  m.classList.toggle("paid", paid);
  $("#keyErr").textContent = "";
  if (paid) {
    $("#pwKicker").textContent = t("unlocked");
    $("#pwTitle").textContent = t("unlimitedDeletes");
    $("#pwWhy").textContent = S.lic.email ? t("keyForEmail", { email: S.lic.email }) : t("replaceKey");
  } else {
    const used = S.lic ? S.lic.freed + pendingBytes() : 0;
    $("#pwKicker").textContent = it ? t("overFree") : t("freeLeftToday", { left: fmt(freeLeft()) });
    $("#pwTitle").textContent = it ? t("freeFor", { size: fmt(it.size) }) : t("deleteUnlimitedFor");
    $("#pwWhy").innerHTML = it
      ? t("paywallItemWhy", { name: esc(it.name), size: fmt(it.size), used: fmt(used) })
      : t("paywallGenericWhy", { used: fmt(used) });
  }
  m.classList.remove("hidden");
  pauseMedia();
  setTimeout(() => $("#keyInput").focus(), 30);
}

function hidePaywall() {
  $("#paywall").classList.add("hidden");
}

$("#keyForm").addEventListener("submit", async (e) => {
  e.preventDefault();
  const k = $("#keyInput").value.trim();
  if (!k) return;
  try {
    const res = await api("/api/license", { key: k });
    S.lic = res.license;
    renderPlan();
    hidePaywall();
    $("#keyInput").value = "";
    toast(t("toastUnlocked"));
  } catch (x) {
    $("#keyErr").textContent = trServer(x.message);
  }
});
$("#pwClose").onclick = hidePaywall;
$("#unlockBtn").onclick = () => showPaywall(null);
$("#paywall").addEventListener("click", (e) => { if (e.target.id === "paywall") hidePaywall(); });

function toast(msg, { err = false, ms = 3200, timer = 0 } = {}) {
  const el = document.createElement("div");
  el.className = "toast" + (err ? " err" : "");
  el.innerHTML = `<span>${msg}</span>` + (timer ? `<i class="timer" style="animation-duration:${timer}ms"></i>` : "");
  $("#toasts").appendChild(el);
  setTimeout(() => el.remove(), ms);
  return el;
}

/* ---------------- header ---------------- */

function renderDrives(drives, phones) {
  S.drives = drives;
  if (phones) S.phones = phones;
  const phoneStores = (S.phones || []).flatMap((p) => p.storages.map((s) => ({ ...s, label: `${p.name} · ${storageLabel(s.name)}`, phone: true })));
  $("#drives").innerHTML = [...drives.map((d) => ({ ...d, label: d.path })), ...phoneStores].map((d) => {
    const pct = d.total ? (d.used / d.total) * 100 : 0;
    return `<div class="drive ${d.free / d.total < 0.1 ? "tight" : ""} ${d.phone ? "phone" : ""}">
      <div class="row"><b>${esc(d.label)}</b><span>${t("driveFree", { size: fmt(d.free) })}</span></div>
      <div class="gauge"><i style="width:${pct.toFixed(1)}%"></i></div>
      <div class="row dim"><span>${t("driveUsedPct", { pct: pct.toFixed(0) })}</span><span>${fmt(d.total)}</span></div>
    </div>`;
  }).join("");
}

async function loadPhones() {
  const box = $("#phoneSection");
  if (!S.phones) {
    box.classList.remove("hidden");
    box.innerHTML = `<p>${esc(t("phoneLooking"))}</p>`;
  }
  const res = await api("/api/phones").catch(() => ({ phones: [] }));
  renderDrives(S.drives || [], res.phones);
  renderPhones(res.phones);
}

function renderPhones(phones) {
  S.phones = phones;
  const box = $("#phoneSection");
  box.classList.toggle("hidden", !phones.length);
  let n = 0;
  const btn = (label, sub, path) =>
    `<button class="spot phone" style="animation-delay:${n++ * 35}ms" data-path="${esc(path)}">${esc(label)}<small>${sub}</small></button>`;
  box.innerHTML = phones.map((p) => `
    <h2>${esc(p.name)} <span class="dim">${esc(t("phoneSuffix"))}</span></h2>
    <p>${t("phoneInfo")}</p>
    ${p.storages.map((s) => `
      <div class="spots-label">${esc(storageLabel(s.name))} <span class="dim">· ${esc(t("phoneFreeOf", { free: fmt(s.free), total: fmt(s.total) }))}</span></div>
      <div class="spots">
        ${s.spots.map((sp) => btn(spotLabel(sp.label), esc(storageLabel(s.name)), sp.path)).join("")}
        ${btn(t("everything"), esc(t("wholeStorage", { name: storageLabel(s.name).toLowerCase() })), s.path)}
      </div>`).join("")}`).join("");
}

function renderBin(bin) {
  S.bin = bin;
  $("#binSize").textContent = t("itemsCount", { size: fmt(bin.size), items: num(bin.items) });
  $("#binBox").classList.toggle("full", bin.size > 1024 ** 3);
}

function renderStartInfo() {
  const info = S.info;
  if (!info) return;
  $("#pathInput").placeholder = info.home + "\\Downloads";
  $("#spots").innerHTML = info.spots.map((s, i) =>
    `<button class="spot" style="animation-delay:${i * 35}ms" data-path="${esc(s.path)}">${esc(spotLabel(s.label))}<small>${esc(s.path)}</small></button>`).join("");
  $("#driveSpots").innerHTML = info.drives.map((d, i) =>
    `<button class="spot" style="animation-delay:${(info.spots.length + i) * 35}ms" data-path="${esc(d.path)}">${esc(d.path)}<small>${esc(t("usedSize", { size: fmt(d.used) }))}</small></button>`).join("");
}

async function loadInfo() {
  const info = await api("/api/info");
  S.info = info;
  renderDrives(info.drives);
  renderBin(info.bin);
  S.lic = info.license;
  renderPlan();
  renderStartInfo();
  loadPhones();
}

function applyLanguage(lang) {
  if (lang !== "en" && lang !== "es") return;
  LANG = lang;
  try { localStorage.setItem("filetoss.lang", lang); } catch { /* private mode */ }
  applyStatic();
  if (S.info) renderStartInfo();
  if (S.drives) renderDrives(S.drives, S.phones);
  if (S.bin) renderBin(S.bin);
  if (S.lic) renderPlan();
  if (S.phones) renderPhones(S.phones);
  if (!$("#work").classList.contains("hidden") && S.result) render();
  if (!$("#scanning").classList.contains("hidden") && S.scanStatus) {
    $("#scanFiles").textContent = t("scanFilesLive", { files: num(S.scanStatus.files), secs: S.scanStatus.elapsed.toFixed(1) });
  }
  if (!$("#paywall").classList.contains("hidden")) showPaywall(S.pwItem);
}

/* ---------------- scanning ---------------- */

function show(view) {
  for (const v of ["start", "scanning", "work"]) $("#" + v).classList.toggle("hidden", v !== view);
}

async function scan(path, force = false) {
  const cached = S.cache.get(key(path));
  if (cached && !force) return openResult(cached);
  try {
    await api("/api/scan", { path });
  } catch (e) {
    return toast(esc(trServer(e.message)), { err: true });
  }
  pauseMedia();
  show("scanning");
  $("#scanRoot").textContent = path;
  $("#scanBytes").textContent = "0 B";
  $("#scanFiles").textContent = isPhonePath(path) ? t("scanningPhone") : t("scanFilesZero");
  $("#scanCurrent").textContent = "";
  clearInterval(S.polling);
  let live = false;
  const tick = async () => {
    const st = await api("/api/scan/status").catch(() => null);
    if (!st || st.idle) return;
    $("#scanBytes").textContent = fmt(st.bytes);
    $("#scanFiles").textContent = t("scanFilesLive", { files: num(st.files), secs: st.elapsed.toFixed(1) });
    $("#scanCurrent").textContent = st.current;
    S.scanStatus = st;
    if (st.result && !st.error) {
      if (!live) { live = true; openResult(st.result); } else mergeResult(st.result);
    }
    if (!st.done) return;
    clearInterval(S.polling);
    S.polling = null;
    S.scanStatus = null;
    if (st.error) {
      if (!/cancelled|cancelado/i.test(st.error)) toast(esc(trServer(st.error)), { err: true });
      if (!live) show(S.result ? "work" : "start");
      else renderLedger();
      return;
    }
    S.cache.set(key(st.result.root), st.result);
  };
  S.polling = setInterval(tick, isPhonePath(path) ? 700 : 250);
}

function mergeResult(r) {
  const cur = current();
  S.result = r;
  const list = visible();
  const idx = cur ? list.findIndex((x) => x.path === cur.path) : -1;
  S.sel = idx >= 0 && S.touched ? idx : nextUndecided(list, 0);
  renderLedger();
  const now = current();
  if (!cur || !now || now.path !== cur.path) return renderCard();
  const sizeEl = $("#deck .card:not(.flying) .size");
  if (sizeEl) sizeEl.innerHTML = cardSizeHtml(now);
  const factsEl = $("#deck .card:not(.flying) .facts");
  if (factsEl) factsEl.innerHTML = cardFacts(now).map((f) => `<span>${esc(f)}</span>`).join("");
}

function cancelScan() {
  if (!S.polling) return;
  api("/api/scan/cancel", {});
}

function openResult(r) {
  S.result = r;
  S.sel = 0;
  S.touched = false;
  show("work");
  S.sel = nextUndecided(visible(), 0);
  render();
}

/* ---------------- list model ---------------- */

const isKept = (it) => S.kept.has(key(it.path));
const isPending = (it) => S.pending.has(key(it.path));

function visible() {
  if (!S.result) return [];
  return S.result[S.mode].filter((it) => S.showKept || !isKept(it));
}

function nextUndecided(list, start) {
  const ok = (it) => !isPending(it) && !isKept(it) && (it.size > 0 || it.pending);
  for (let i = start; i < list.length; i++) if (ok(list[i])) return i;
  for (let i = 0; i < Math.min(start, list.length); i++) if (ok(list[i])) return i;
  return list.length;
}

function current() {
  return visible()[S.sel] || null;
}

function persistKept() {
  localStorage.setItem("filetoss.kept", JSON.stringify([...S.kept]));
}

/* ---------------- render ---------------- */

function render() {
  renderCrumbs();
  renderLedger();
  renderCard();
}

function renderCrumbs() {
  const root = S.result.root;
  const parts = root.split("\\").filter(Boolean);
  let acc = "";
  const out = parts.map((p, i) => {
    acc = i === 0 ? p + "\\" : acc.replace(/\\$/, "") + "\\" + p;
    const label = i === 0 && isPhonePath(p) ? p.slice(4) + " " + t("phoneCrumbs") : p;
    return `<button data-path="${esc(acc)}">${esc(label)}</button>`;
  });
  $("#crumbs").innerHTML = out.join('<span class="sep">\\</span>');
}

function renderLedger() {
  const r = S.result;
  const list = visible();
  $("#total").textContent = fmt(r.total);
  const where = onPhone() ? t("onPhoneIn", { path: r.root.slice(4) }) : t("onDiskIn", { path: r.root });
  let weighing = "";
  if (r.partial) {
    const count = S.scanStatus ? t("scanFilesSoFar", { count: num(S.scanStatus.files) }) : "";
    weighing = " · " + t("stillWeighingLedger", { count }).trim();
  }
  $("#totalSub").textContent = where
    + weighing
    + (r.cloud ? " · " + t("onlineOnly", { size: fmt(r.cloud) }) : "")
    + (r.errors ? " · " + t("unreadable", { n: r.errors }) : "");
  $("#btnBin").innerHTML = onPhone() ? `<kbd>&larr;</kbd> ${LANG === "es" ? "Borrar" : "Delete"}` : t("binBtnHtml");
  $("#freed").textContent = fmt(S.freed[onPhone() ? "phone" : "pc"]);
  $(".freed .label").textContent = onPhone() ? t("freedOnPhone") : t("binnedSession");
  document.querySelectorAll(".mode").forEach((b) => b.classList.toggle("on", b.dataset.mode === S.mode));
  const left = list.filter((it) => !isPending(it) && !isKept(it) && (it.size > 0 || it.pending)).length;
  $("#remaining").textContent = t("toJudge", { n: left });
  const max = Math.max(1, ...list.map((i) => i.size));
  if (!list.length) {
    $("#rows").innerHTML = `<li class="empty-list">${esc(t("nothingHere"))}</li>`;
    return;
  }
  $("#rows").innerHTML = list.map((it, i) => {
    const cls = ["r", i === S.sel && "sel", isKept(it) && "kept", isPending(it) && "pending binned", it.protected && "locked", it.pending && "weighing"].filter(Boolean).join(" ");
    const rel = S.mode === "topFiles" ? `<div class="p">${esc(it.path.slice(r.root.length).replace(/^\\/, ""))}</div>` : "";
    return `<li class="${cls}" data-i="${i}" data-kept="${esc(t("keptTag"))}">
      <span class="n">${i + 1}</span>
      <span class="nm">${it.isDir ? `<span class="dir">${esc(t("dirTag"))}</span>` : ""}${esc(it.name)}</span>
      <span class="sz">${it.cloud && !it.size ? esc(t("cloudWord")) : fmt(it.size)}</span>
      <span class="bar"><i style="width:${((it.size / max) * 100).toFixed(1)}%"></i></span>
      ${rel}
    </li>`;
  }).join("");
  const sel = $("#rows .sel");
  if (sel) sel.scrollIntoView({ block: "nearest" });
}

function pauseMedia(el = $("#deck")) {
  el.querySelectorAll("video, audio").forEach((m) => { m.pause(); m.removeAttribute("src"); m.load(); });
}

function renderCard() {
  const deck = $("#deck");
  deck.querySelectorAll(".card:not(.flying), .done-card").forEach((c) => { pauseMedia(c); c.remove(); });
  const it = current();
  if (!it) {
    const d = document.createElement("div");
    d.className = "done-card";
    d.innerHTML = `<h2>${esc(t("cleared"))}</h2><p>${esc(t("nothingLeft"))}</p><p>${t("doneHints")}</p>`;
    deck.appendChild(d);
    return;
  }
  const facts = cardFacts(it);
  const warns = [];
  if (onPhone() && !it.protected) warns.push(`<div class="warn perm">${esc(t("warnPhonePermanent"))}</div>`);
  if (it.protected) warns.push(`<div class="warn lock">${esc(t("warnLocked", { reason: trServer(it.protected) }))}</div>`);
  else if (it.caution) warns.push(`<div class="warn caution">${esc(trServer(it.caution))}</div>`);
  if (it.cloud) warns.push(`<div class="warn cloud">${esc(t("warnCloudOnly"))}</div>`);
  else if (it.cloudBytes) warns.push(`<div class="warn cloud">${esc(t("warnCloudContains", { size: fmt(it.cloudBytes) }))}</div>`);

  const card = document.createElement("article");
  card.className = "card";
  card.innerHTML = `
    <span class="stamp bin">${esc(t("stampBin"))}</span><span class="stamp keep">${esc(t("stampKeep"))}</span>
    <div class="preview"></div>
    <div class="meta">
      <div>
        <div class="name">${esc(it.name)}</div>
        <div class="path">${esc(it.path)}</div>
        <div class="facts">${facts.map((f) => `<span>${esc(f)}</span>`).join("")}</div>
      </div>
      <div class="size">${cardSizeHtml(it)}</div>
      ${warns.join("")}
    </div>`;
  deck.appendChild(card);
  fillPreview(card.querySelector(".preview"), it);
}

function cardFacts(it) {
  const count = num(it.files || 0);
  return [
    it.isDir ? t("folder") : (ext(it).replace(".", "").toUpperCase() || t("fileWord")),
    it.isDir ? t(it.pending ? "countFilesSoFar" : "countFiles", { count }) : null,
    it.mtime ? t("modified", { date: fmtDate(it.mtime) }) : null,
    isKept(it) ? t("keptEarlier") : null,
  ].filter(Boolean);
}

function cardSizeHtml(it) {
  const total = S.result.total;
  const pct = total ? (it.size / total) * 100 : 0;
  const size = it.cloud && !it.size ? "0 B" : fmt(it.size) + (it.pending ? "+" : "");
  const note = it.pending ? t("stillWeighing") : pct >= 0.1 ? t("pctOfFolder", { pct: pct.toFixed(1) }) : t("pctOfFolderLow");
  return `${size}<small>${note}</small>`;
}

function bigExt(label, note) {
  return `<div class="bigext">${esc(label)}<small>${note}</small></div>`;
}

async function fillPreview(box, it) {
  const token = ++S.previewToken;
  const e = ext(it);
  if (it.cloud) { box.innerHTML = bigExt(t("cloudWord"), esc(t("previewCloudSkipped"))); return; }
  if (!it.isDir && IMG.has(e)) {
    box.innerHTML = `<img alt="" src="${fileUrl(it.path)}">`;
    box.querySelector("img").onerror = () => { box.innerHTML = bigExt(e.slice(1), esc(t("cantRenderImage"))); };
    return;
  }
  if (!it.isDir && VID.has(e)) {
    box.innerHTML = `<video src="${fileUrl(it.path)}" autoplay muted loop controls playsinline preload="metadata"></video>`;
    box.querySelector("video").onerror = () => { box.innerHTML = bigExt(e.slice(1), t("cantPlayCodec")); };
    return;
  }
  if (!it.isDir && AUD.has(e)) {
    box.innerHTML = `<div class="audio-wrap">${bigExt(e.slice(1), t("spaceToPlay"))}<audio src="${fileUrl(it.path)}" controls preload="metadata"></audio></div>`;
    return;
  }
  if (!it.isDir && e === ".pdf") {
    box.innerHTML = `<iframe src="${fileUrl(it.path)}#toolbar=0&view=FitH"></iframe>`;
    return;
  }
  box.innerHTML = bigExt(it.isDir ? "…" : (e.slice(1) || t("fileWord")), esc(t("lookingInside")));
  const p = await api("/api/peek?path=" + encodeURIComponent(it.path)).catch((x) => ({ kind: "error", error: x.message }));
  if (token !== S.previewToken) return;
  if (p.kind === "dir" || p.kind === "zip") {
    if (p.error) { box.innerHTML = bigExt(p.kind === "dir" ? t("lockedWord") : e.slice(1), esc(trServer(p.error))); return; }
    if (!p.items.length) { box.innerHTML = bigExt(t("emptyWord"), esc(t("nothingInside"))); return; }
    const imgs = (p.images || []).map((src) => `<img alt="" loading="lazy" src="${fileUrl(src)}">`).join("");
    const rows = p.items.map((c) => `<li><span class="${c.isDir ? "d" : ""}">${c.isDir ? esc(t("dirTag")) + " " : ""}${esc(c.name)}</span><span class="s">${c.isDir ? "" : fmt(c.size)}</span></li>`).join("");
    const more = (p.count > p.items.length ? `<li class="more">${esc(t("moreItems", { n: p.count - p.items.length }))}</li>` : "")
      + (p.kind === "dir" ? `<li class="more">${t("dirHint")}</li>` : "");
    box.innerHTML = `<div class="peek ${imgs ? "has-img" : ""}">${imgs ? `<div class="thumbs">${imgs}</div>` : ""}<ul>${rows}${more}</ul></div>`;
    box.querySelectorAll(".thumbs img").forEach((im) => (im.onerror = () => im.remove()));
    return;
  }
  if (p.kind === "text") { box.innerHTML = `<pre></pre>`; box.querySelector("pre").textContent = p.text; return; }
  box.innerHTML = bigExt(e.slice(1) || t("fileWord"), p.error ? esc(trServer(p.error)) : t("noPreview"));
}

function flyOut(dir) {
  const card = $("#deck .card:not(.flying)");
  if (!card) return;
  card.classList.add("flying", dir === "left" ? "fly-left" : "fly-right");
  pauseMedia(card);
  setTimeout(() => card.remove(), 400);
}

function flash(btn) {
  btn.classList.add("hit");
  setTimeout(() => btn.classList.remove("hit"), 140);
}

/* ---------------- actions ---------------- */

function advanceAfter(it, oldIdx) {
  const list = visible();
  const idx = list.findIndex((x) => x.path === it.path);
  S.sel = nextUndecided(list, idx >= 0 ? idx + 1 : oldIdx);
}

function binCurrent() {
  flash($("#btnBin"));
  const it = current();
  if (!it) return;
  if (it.protected || isPending(it) || it.pending) {
    const c = $("#deck .card:not(.flying)");
    if (c) { c.classList.remove("shake"); void c.offsetWidth; c.classList.add("shake"); }
    if (it.protected) toast(esc(trServer(it.protected)), { err: true });
    else if (it.pending) toast(esc(t("toastStillWeighing")));
    return;
  }
  if (paywalled(it)) return showPaywall(it);
  const k = key(it.path);
  const wasKept = S.kept.delete(k);
  if (wasKept) persistKept();
  const verb = isPhonePath(it.path) ? t("verbDeletingPhone") : t("verbBinning");
  const tst = toast(t("toastBinning", { verb: esc(verb), name: esc(it.name), size: fmt(it.size) }), { ms: BIN_DELAY, timer: BIN_DELAY });
  const timer = setTimeout(() => commitBin(k), BIN_DELAY);
  S.pending.set(k, { item: it, timer, toast: tst, wasKept });
  S.undo.push({ type: "bin", k, item: it });
  flyOut("left");
  advanceAfter(it, S.sel);
  render();
  renderPlan();
}

async function commitBin(k) {
  const p = S.pending.get(k);
  if (!p) return;
  try {
    const res = await api("/api/trash", { path: p.item.path, size: p.item.size });
    S.pending.delete(k);
    S.freed[isPhonePath(p.item.path) ? "phone" : "pc"] += p.item.size;
    if (!isPhonePath(p.item.path)) {
      $("#emptyBin").classList.add("nudge");
      if (!S.binHint) {
        S.binHint = true;
        toast(t("toastBinHint"), { ms: 9000 });
      }
    }
    if (res.license) { S.lic = res.license; renderPlan(); }
    renderBin(res.bin);
    renderDrives(res.drives, res.phones);
    const cur = current();
    removeFromCaches(p.item);
    const list = visible();
    S.sel = cur ? Math.max(0, list.findIndex((x) => x.path === cur.path)) : list.length;
    if (cur && list.findIndex((x) => x.path === cur.path) < 0) S.sel = nextUndecided(list, 0);
    renderLedger();
    renderCrumbs();
  } catch (e) {
    S.pending.delete(k);
    if (e.data && e.data.paywall) {
      S.lic = e.data.license;
      renderPlan();
      if (p.wasKept) { S.kept.add(k); persistKept(); }
      if (S.result) render();
      return showPaywall(p.item);
    }
    toast(t("toastCant", {
      action: t(isPhonePath(p.item.path) ? "actionDelete" : "actionBin"),
      name: esc(p.item.name),
      message: esc(trServer(e.message)),
    }), { err: true, ms: 6000 });
    if (S.result) renderLedger();
    if (!current() && S.result) renderCard();
  }
}

function removeFromCaches(item) {
  const pk = key(item.path);
  for (const r of new Set([...S.cache.values(), S.result].filter(Boolean))) {
    if (!under(item.path, r.root)) continue;
    r.total -= item.size;
    r.children = r.children.filter((c) => {
      if (key(c.path) === pk) return false;
      if (c.isDir && under(item.path, c.path)) { c.size -= item.size; c.files -= item.isDir ? item.files || 0 : 1; }
      return true;
    });
    r.children.sort((a, b) => b.size - a.size);
    r.topFiles = r.topFiles.filter((f) => key(f.path) !== pk && !under(f.path, item.path));
  }
  S.cache.delete(pk);
}

function keepCurrent() {
  flash($("#btnKeep"));
  const it = current();
  if (!it || isPending(it)) return;
  const k = key(it.path);
  if (!S.kept.has(k)) {
    S.kept.add(k);
    persistKept();
    S.undo.push({ type: "keep", k, item: it });
  }
  flyOut("right");
  advanceAfter(it, S.sel);
  render();
}

function undo() {
  const a = S.undo.pop();
  if (!a) return toast(esc(t("toastNothingUndo")));
  if (a.type === "keep") {
    S.kept.delete(a.k);
    persistKept();
  } else {
    const p = S.pending.get(a.k);
    if (!p) {
      toast(isPhonePath(a.item.path)
        ? esc(t("toastAlreadyPhone", { name: a.item.name }))
        : esc(t("toastAlreadyBin", { name: a.item.name })), { ms: 5000 });
      return;
    }
    clearTimeout(p.timer);
    p.toast.remove();
    S.pending.delete(a.k);
    if (p.wasKept) { S.kept.add(a.k); persistKept(); }
  }
  const list = visible();
  const idx = list.findIndex((x) => x.path === a.item.path);
  if (idx >= 0) S.sel = idx;
  toast(esc(t("toastBack", { name: a.item.name })), { ms: 1600 });
  render();
  renderPlan();
}

function move(d) {
  const n = visible().length;
  if (!n) return;
  S.sel = Math.min(n - 1, Math.max(0, S.sel + d));
  renderLedger();
  renderCard();
}

function openDir() {
  const it = current();
  if (it && it.isDir) scan(it.path);
}

function up() {
  if (!S.result) return;
  const root = S.result.root.replace(/\\$/, "");
  const i = root.lastIndexOf("\\");
  if (i < 0) return;
  let parent = root.slice(0, i);
  if (!parent.includes("\\")) parent += "\\";
  if (key(parent) !== key(S.result.root)) scan(parent);
}

function toggleMedia() {
  const m = $("#deck .card:not(.flying) video, #deck .card:not(.flying) audio");
  if (!m) return;
  if (m.paused) { m.muted = m.tagName === "VIDEO" ? false : m.muted; m.play(); } else m.pause();
}

/* ---------------- wiring ---------------- */

document.addEventListener("keydown", (e) => {
  if (!$("#paywall").classList.contains("hidden")) { if (e.key === "Escape") hidePaywall(); return; }
  if (e.target.matches("input, textarea")) return;
  if (e.ctrlKey && e.key.toLowerCase() !== "z") return;
  const scanning = !$("#scanning").classList.contains("hidden");
  if (scanning) { if (e.key === "Escape") cancelScan(); return; }
  if ($("#work").classList.contains("hidden")) return;
  const k = e.key.length === 1 ? e.key.toLowerCase() : e.key;
  const map = {
    ArrowLeft: binCurrent, a: binCurrent,
    ArrowRight: keepCurrent, d: keepCurrent,
    ArrowUp: () => move(-1), w: () => move(-1),
    ArrowDown: () => move(1), s: () => move(1),
    Enter: openDir, Backspace: up,
    z: undo, " ": toggleMedia,
    e: () => current() && api("/api/reveal", { path: current().path }).catch((x) => toast(esc(trServer(x.message)), { err: true })),
    o: () => {
      const it = current();
      if (!it) return;
      if (isPhonePath(it.path)) toast(esc(t("toastCopyPhone", { name: it.name })));
      api("/api/open", { path: it.path }).catch((x) => toast(esc(trServer(x.message)), { err: true }));
    },
    Escape: cancelScan,
    r: () => S.result && scan(S.result.root, true),
    Tab: () => { S.mode = S.mode === "children" ? "topFiles" : "children"; S.sel = nextUndecided(visible(), 0); render(); },
  };
  const fn = map[k];
  if (!fn) return;
  e.preventDefault();
  S.touched = true;
  if (e.repeat && (k === "ArrowLeft" || k === "a")) return;
  fn();
});

$("#pathForm").addEventListener("submit", (e) => {
  e.preventDefault();
  const v = $("#pathInput").value.trim().replace(/^"|"$/g, "");
  if (v) { $("#pathInput").blur(); scan(v); }
});
document.addEventListener("click", (e) => {
  const lang = e.target.closest(".lang-btn");
  if (lang) { applyLanguage(lang.dataset.lang); lang.blur(); return; }
  const spot = e.target.closest(".spot, .crumbs button");
  if (spot) return scan(spot.dataset.path);
  const row = e.target.closest(".r");
  if (row) { S.touched = true; S.sel = +row.dataset.i; renderLedger(); renderCard(); return; }
  const mode = e.target.closest(".mode");
  if (mode) { S.mode = mode.dataset.mode; S.sel = nextUndecided(visible(), 0); render(); mode.blur(); }
});
$("#btnBin").onclick = binCurrent;
$("#btnKeep").onclick = keepCurrent;
$("#btnPrev").onclick = () => move(-1);
$("#btnNext").onclick = () => move(1);
$("#cancelScan").onclick = cancelScan;
$("#showKept").onchange = (e) => {
  const cur = current();
  S.showKept = e.target.checked;
  const list = visible();
  const i = cur ? list.findIndex((x) => x.path === cur.path) : -1;
  S.sel = i >= 0 ? i : nextUndecided(list, 0);
  e.target.blur();
  render();
};
$("#homeBtn").onclick = () => {
  if (S.polling) { clearInterval(S.polling); S.polling = null; S.scanStatus = null; api("/api/scan/cancel", {}); }
  pauseMedia();
  show("start");
  loadInfo();
};
$("#emptyBin").onclick = async () => {
  toast(esc(t("toastConfirmBin")), { ms: 5000 });
  const res = await api("/api/empty-bin", {}).catch((x) => toast(esc(trServer(x.message)), { err: true }));
  if (res && res.bin) {
    renderBin(res.bin); renderDrives(res.drives);
    if (!res.bin.items) { $("#emptyBin").classList.remove("nudge"); toast(esc(t("toastBinEmptied"))); }
  }
};
document.querySelectorAll("button").forEach((b) => b.addEventListener("keydown", (e) => { if (e.key === " " || e.key === "Enter") e.preventDefault(); }));

applyStatic();
loadInfo();
