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
    hintExplorer: "<kbd>E</kbd> show in {explorer}",
    hintOpenFile: "<kbd>O</kbd> open file",
    hintSwitchList: "<kbd>Tab</kbd> switch list",
    openFolderToClean: "Open folder to clean",
    openFolderTitle: "Open this folder inside FileToss and clean what's inside",
    upOneLevel: "Up one level",
    upTitle: "Go up one level (Backspace)",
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
    noPreview: "No preview for this type — <kbd>O</kbd> opens it, <kbd>E</kbd> shows it in {explorer}",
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
    toastAlreadyBin: "{name} is no longer in the Recycle Bin",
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
    settingsBtn: "Settings",
    settingsTitle: "Settings",
    backHome: "Back to start",
    themeSection: "Theme",
    themeLede: "Pick the look that fits you. Your choice is saved on this device.",
    themeActive: "Active",
    theme_paper: "Paper",
    themeDesc_paper: "Warm paper and bold ink. The original FileToss look.",
    theme_midnight: "Midnight",
    themeDesc_midnight: "Deep dark mode with soft shapes and coral accents. Easy on the eyes at night.",
    theme_terminal: "Terminal",
    themeDesc_terminal: "Green phosphor on black. Made for developers and command-line fans.",
    theme_sakura: "Sakura",
    themeDesc_sakura: "Soft pinks and rounded corners. Gentle, warm and friendly.",
    theme_forest: "Forest",
    themeDesc_forest: "Earthy greens and serif titles. Calm and grounded.",
    theme_ocean: "Ocean",
    themeDesc_ocean: "Airy blues and clean shapes. Fresh, tidy and easy to read.",
    theme_sunset: "Sunset",
    themeDesc_sunset: "Warm dusk tones with a violet glow. For creative desks.",
    theme_arcade: "Arcade",
    themeDesc_arcade: "Neon pink and teal with retro shadows. Pure fun.",
    theme_mono: "Mono",
    themeDesc_mono: "Maximum contrast, black on white. Built for clarity.",
    langSection: "Language",
    langLede: "Language for the whole interface.",
    aboutSection: "About",
    aboutText: "Version {version} · {platform}. Free and with no limits: no account and no tracking.",
    dupesTitle: "Duplicate files",
    dupesLede: "Find identical files by content and move the extra copies to the Recycle Bin. At least one copy of every file always stays.",
    dupesFind: "Find duplicates",
    dupesQuick: "Quick picks",
    dupesMinLabel: "Ignore files smaller than",
    dupesScanning: "Looking for duplicates",
    dupesPhaseIndex: "Reading folders",
    dupesPhaseHash: "Comparing contents",
    dupesFilesIndexed: "{files} files read · {secs}s",
    dupesFilesHashed: "{hashed} of {indexed} files compared · {secs}s",
    dupesCancel: "Cancel",
    dupesWasted: "You can free",
    dupesSummary: "{groups} groups · {dups} extra copies · {scanned} files scanned",
    dupesTruncated: "showing the {n} biggest groups",
    dupesLegend: "Checked files go to the Recycle Bin. Each group always keeps at least one copy.",
    dupesSelectAll: "Select extra copies",
    dupesSelectNone: "Unselect all",
    dupesSelection: "{n} selected · {size}",
    dupesBinBtn: "Move {n} to bin",
    dupesBinBtnZero: "Move to bin",
    dupesCheckTitle: "Check to move this file to the Recycle Bin",
    dupesCopiesLine: "{n} copies · {size} each",
    dupesKept: "Stays",
    dupesWillBin: "To bin",
    dupesKeepOne: "Keep at least one copy in each group",
    dupesEmpty: "No duplicate files found here.",
    dupesEmptyHint: "Try another folder, a bigger one, or lower the minimum size.",
    dupesMoving: "Moving {n} files to the bin…",
    dupesMoved: "Moved {n} files to the bin. Empty it to free {size}.",
    dupesMovedSome: "Moved {ok} files. {failed} could not be moved.",
    mapTitle: "Storage map",
    mapLede: "See a block map of your folders, like WinDirStat. Big blocks hold the most data. Click a folder to zoom in. This runs on its own, so it never blocks the normal scan.",
    mapBtn: "Draw the map",
    mapQuick: "Quick picks",
    mapProgress: "Mapping folders",
    mapCounts: "{size} · {files} files · {secs}s",
    mapClean: "Clean this folder",
    mapTruncated: "showing the biggest blocks only",
    mapSmall: "small files (under 256 KB)",
    mapHint: "Click a folder to zoom in. Point at a block to see its size and path.",
    mapOfTotal: "of the map",
    fltTypeTitle: "Filter by file type",
    fltTypeAll: "All types",
    fltImages: "Images",
    fltVideos: "Videos",
    fltAudio: "Audio",
    fltDocs: "Documents",
    fltArchives: "Archives",
    fltInstallers: "Installers",
    fltOther: "Other files",
    fltSizeAny: "Any size",
    fltAgeAny: "Any date",
    fltAge6m: "Older than 6 months",
    fltAge1y: "Older than 1 year",
    fltAge2y: "Older than 2 years",
    fltBigOld: "Big & old",
    fltBigOldTitle: "Show the biggest files untouched for more than a year (50 MB or more)",
    fltClear: "Clear filters",
    cleanTitle: "Guided cleanup",
    cleanLede: "Find common junk: temp files, caches, old installers, crash dumps and update leftovers. Review each group and send the whole group to the Recycle Bin.",
    cleanBtn: "Find junk",
    cleanSub: "Checks Temp, browser and app caches, Downloads, Desktop, Documents, crash dumps and update leftovers.",
    cleanScanning: "Looking for junk",
    cleanFound: "Junk found",
    cleanStats: "{groups} · {items}",
    cleanGroup1: "group",
    cleanGroupN: "groups",
    cleanItem1: "item",
    cleanItemN: "items",
    cleanLegend: "Everything goes to the Recycle Bin. After you press a group button you have a few seconds to undo.",
    cleanGroupSize: "To bin",
    cleanGroupBtn: "Bin group",
    cleanUndoBtn: "Undo",
    cleanEmptyTitle: "No junk found",
    cleanEmptyHint: "Your computer looks clean in the places FileToss checks.",
    cleanUndone: "Cancelled: {group}",
    cleanDone: "Moved to the bin: {items}. Empty it to free {size}.",
    cleanSomeFailed: "Could not move {failed} of {total} items.",
    clean_temp: "Temporary files",
    clean_cache: "Caches",
    clean_installers: "Old installers",
    clean_dumps: "Crash dumps",
    clean_updates: "Update leftovers",
    cleanDesc_temp: "Files apps leave in the Temp folder.",
    cleanDesc_cache: "Browser and app caches. Apps rebuild them when needed.",
    cleanDesc_installers: "Setup files downloaded more than 60 days ago.",
    cleanDesc_dumps: "Crash reports and memory dumps.",
    cleanDesc_updates: "Leftovers from Windows updates.",
    toastCleanBinning: "Binning {group}: <b>{size}</b> ({items}) — <kbd>Z</kbd> to undo",
    sessionTitle: "Recently binned",
    sessionHint: "They stay in the Recycle Bin. Restore any of them to its original folder.",
    sessionRestore: "Restore",
    sessionRestoreAll: "Restore all",
    toastRestored: "Restored: <b>{name}</b>",
    toastRestoreFailed: "Couldn't restore {name}: {message}",
    toastRestoreAllDone: "Restored {n} items to their original folders.",
    goalLabel: "Free",
    goalSet: "Set goal",
    goalClear: "Clear",
    goalReached: "Goal reached!",
    goalProgress: "{done} of {goal}",
    toastGoalDone: "<b>Goal reached!</b> You freed {size} this session. Empty the Recycle Bin to free the space.",
    goalInvalid: "Type a number of GB, for example 5",
  },
  es: {
    docTitle: "FileToss - Encuentra lo que llena tu PC",
    homeTitle: "Volver al inicio",
    binLabel: "Papelera",
    emptyBin: "Vaciar papelera",
    emptyBinTitle: "El espacio solo se libera al vaciar la Papelera",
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
    hintExplorer: "<kbd>E</kbd> ver en {explorer}",
    hintOpenFile: "<kbd>O</kbd> abrir archivo",
    hintSwitchList: "<kbd>Tab</kbd> cambiar lista",
    openFolderToClean: "Abrir carpeta para limpiar",
    openFolderTitle: "Abre esta carpeta dentro de FileToss y limpia lo que hay dentro",
    upOneLevel: "Subir un nivel",
    upTitle: "Subir un nivel (Backspace)",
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
    noPreview: "Sin vista previa para este tipo — <kbd>O</kbd> lo abre y <kbd>E</kbd> lo muestra en {explorer}",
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
    toastAlreadyBin: "{name} ya no está en la Papelera",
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
    settingsBtn: "Ajustes",
    settingsTitle: "Ajustes",
    backHome: "Volver al inicio",
    themeSection: "Tema",
    themeLede: "Elige el aspecto que más te guste. Tu elección se guarda en este dispositivo.",
    themeActive: "Activo",
    theme_paper: "Papel",
    themeDesc_paper: "Papel cálido y tinta marcada. El aspecto original de FileToss.",
    theme_midnight: "Medianoche",
    themeDesc_midnight: "Modo oscuro profundo con formas suaves y acentos coral. Descansa la vista de noche.",
    theme_terminal: "Terminal",
    themeDesc_terminal: "Fósforo verde sobre negro. Pensado para desarrolladores y amantes de la terminal.",
    theme_sakura: "Sakura",
    themeDesc_sakura: "Rosas suaves y esquinas redondeadas. Amable, cálido y cercano.",
    theme_forest: "Bosque",
    themeDesc_forest: "Verdes tierra y títulos con serifa. Sereno y natural.",
    theme_ocean: "Océano",
    themeDesc_ocean: "Azules ligeros y formas limpias. Fresco, ordenado y fácil de leer.",
    theme_sunset: "Atardecer",
    themeDesc_sunset: "Tonos cálidos de atardecer con brillo violeta. Para escritorios creativos.",
    theme_arcade: "Arcade",
    themeDesc_arcade: "Rosa neón y turquesa con sombras retro. Diversión pura.",
    theme_mono: "Mono",
    themeDesc_mono: "Máximo contraste, negro sobre blanco. Hecho para la claridad.",
    langSection: "Idioma",
    langLede: "Idioma de toda la interfaz.",
    aboutSection: "Acerca de",
    aboutText: "Versión {version} · {platform}. Gratis y sin límites: sin cuenta y sin rastreo.",
    dupesTitle: "Archivos duplicados",
    dupesLede: "Encuentra archivos idénticos por contenido y mueve las copias sobrantes a la Papelera. Siempre queda al menos una copia de cada archivo.",
    dupesFind: "Buscar duplicados",
    dupesQuick: "Accesos rápidos",
    dupesMinLabel: "Ignorar archivos menores de",
    dupesScanning: "Buscando duplicados",
    dupesPhaseIndex: "Leyendo carpetas",
    dupesPhaseHash: "Comparando contenidos",
    dupesFilesIndexed: "{files} archivos leídos · {secs} s",
    dupesFilesHashed: "{hashed} de {indexed} archivos comparados · {secs} s",
    dupesCancel: "Cancelar",
    dupesWasted: "Puedes liberar",
    dupesSummary: "{groups} grupos · {dups} copias sobrantes · {scanned} archivos revisados",
    dupesTruncated: "se muestran los {n} grupos más grandes",
    dupesLegend: "Los archivos marcados van a la Papelera. Cada grupo conserva siempre al menos una copia.",
    dupesSelectAll: "Marcar copias sobrantes",
    dupesSelectNone: "Desmarcar todo",
    dupesSelection: "{n} marcados · {size}",
    dupesBinBtn: "Tirar {n} a la Papelera",
    dupesBinBtnZero: "Tirar a la Papelera",
    dupesCheckTitle: "Marca para mover este archivo a la Papelera",
    dupesCopiesLine: "{n} copias · {size} cada una",
    dupesKept: "Se queda",
    dupesWillBin: "Va a la Papelera",
    dupesKeepOne: "Conserva al menos una copia en cada grupo",
    dupesEmpty: "No se encontraron archivos duplicados aquí.",
    dupesEmptyHint: "Prueba con otra carpeta, una más grande o baja el tamaño mínimo.",
    dupesMoving: "Moviendo {n} archivos a la Papelera…",
    dupesMoved: "Movidos {n} archivos a la Papelera. Vacíala para liberar {size}.",
    dupesMovedSome: "Movidos {ok} archivos. {failed} no se pudieron mover.",
    mapTitle: "Mapa de almacenamiento",
    mapLede: "Mira un mapa de bloques de tus carpetas, como WinDirStat. Los bloques grandes ocupan más espacio. Haz clic en una carpeta para acercarte. Funciona por separado, así que no frena el análisis normal.",
    mapBtn: "Dibujar el mapa",
    mapQuick: "Accesos rápidos",
    mapProgress: "Mapeando carpetas",
    mapCounts: "{size} · {files} archivos · {secs} s",
    mapClean: "Limpiar esta carpeta",
    mapTruncated: "se muestran solo los bloques más grandes",
    mapSmall: "archivos pequeños (menos de 256 KB)",
    mapHint: "Haz clic en una carpeta para acercarte. Pasa el ratón por un bloque para ver su tamaño y ruta.",
    mapOfTotal: "del mapa",
    fltTypeTitle: "Filtrar por tipo de archivo",
    fltTypeAll: "Todos los tipos",
    fltImages: "Imágenes",
    fltVideos: "Vídeos",
    fltAudio: "Audio",
    fltDocs: "Documentos",
    fltArchives: "Comprimidos",
    fltInstallers: "Instaladores",
    fltOther: "Otros archivos",
    fltSizeAny: "Cualquier tamaño",
    fltAgeAny: "Cualquier fecha",
    fltAge6m: "Más de 6 meses",
    fltAge1y: "Más de 1 año",
    fltAge2y: "Más de 2 años",
    fltBigOld: "Grandes y viejos",
    fltBigOldTitle: "Muestra los archivos más grandes sin tocar durante más de un año (50 MB o más)",
    fltClear: "Quitar filtros",
    cleanTitle: "Limpieza guiada",
    cleanLede: "Encuentra basura habitual: temporales, cachés, instaladores viejos, volcados y restos de actualizaciones. Revisa cada grupo y manda el grupo entero a la Papelera.",
    cleanBtn: "Buscar basura",
    cleanSub: "Revisa Temp, cachés de navegadores y apps, Descargas, Escritorio, Documentos, volcados y restos de actualizaciones.",
    cleanScanning: "Buscando basura",
    cleanFound: "Basura encontrada",
    cleanStats: "{groups} · {items}",
    cleanGroup1: "grupo",
    cleanGroupN: "grupos",
    cleanItem1: "elemento",
    cleanItemN: "elementos",
    cleanLegend: "Todo va a la Papelera. Después de pulsar el botón de un grupo tienes unos segundos para deshacer.",
    cleanGroupSize: "A tirar",
    cleanGroupBtn: "Tirar grupo",
    cleanUndoBtn: "Deshacer",
    cleanEmptyTitle: "No se encontró basura",
    cleanEmptyHint: "Tu equipo se ve limpio en los sitios que revisa FileToss.",
    cleanUndone: "Cancelado: {group}",
    cleanDone: "A la Papelera: {items}. Vacíala para liberar {size}.",
    cleanSomeFailed: "No se pudieron mover {failed} de {total} elementos.",
    clean_temp: "Archivos temporales",
    clean_cache: "Cachés",
    clean_installers: "Instaladores viejos",
    clean_dumps: "Volcados de errores",
    clean_updates: "Restos de actualizaciones",
    cleanDesc_temp: "Archivos que las apps dejan en la carpeta Temp.",
    cleanDesc_cache: "Cachés de navegadores y apps. Las apps las reconstruyen cuando hace falta.",
    cleanDesc_installers: "Instaladores descargados hace más de 60 días.",
    cleanDesc_dumps: "Informes de errores y volcados de memoria.",
    cleanDesc_updates: "Restos de las actualizaciones de Windows.",
    toastCleanBinning: "Tirando {group}: <b>{size}</b> ({items}) — <kbd>Z</kbd> para deshacer",
    sessionTitle: "Tirados hace poco",
    sessionHint: "Siguen en la Papelera. Restaura cualquiera a su carpeta original.",
    sessionRestore: "Restaurar",
    sessionRestoreAll: "Restaurar todo",
    toastRestored: "Restaurado: <b>{name}</b>",
    toastRestoreFailed: "No se pudo restaurar {name}: {message}",
    toastRestoreAllDone: "Restaurados {n} elementos a sus carpetas originales.",
    goalLabel: "Liberar",
    goalSet: "Fijar meta",
    goalClear: "Quitar",
    goalReached: "¡Meta cumplida!",
    goalProgress: "{done} de {goal}",
    toastGoalDone: "<b>¡Meta cumplida!</b> Has liberado {size} en esta sesión. Vacía la Papelera para liberar el espacio.",
    goalInvalid: "Escribe un número de GB, por ejemplo 5",
  },
};

/* ---------------- themes ---------------- */

const THEMES = [
  { id: "paper", palette: { bg: "#ece6da", panel: "#e3dccd", card: "#f7f3eb", ink: "#15130f", accent: "#d63a1a", good: "#2c6a3a" } },
  { id: "midnight", palette: { bg: "#0f1117", panel: "#161a23", card: "#1b2030", ink: "#e8ecf4", accent: "#ff6b57", good: "#4ade80" } },
  { id: "terminal", palette: { bg: "#050a06", panel: "#08120b", card: "#06100a", ink: "#38f27f", accent: "#ff5f56", good: "#38f27f" } },
  { id: "sakura", palette: { bg: "#fff3f6", panel: "#ffe4ec", card: "#fffafc", ink: "#4a2433", accent: "#d93d72", good: "#3f8f6b" } },
  { id: "forest", palette: { bg: "#f1efe3", panel: "#e3e0cd", card: "#faf8ee", ink: "#1f2a1c", accent: "#b4532a", good: "#3c6e47" } },
  { id: "ocean", palette: { bg: "#eef5fa", panel: "#e0edf6", card: "#f9fcff", ink: "#102a3c", accent: "#d9553a", good: "#1f8a70" } },
  { id: "sunset", palette: { bg: "#17111f", panel: "#21182c", card: "#271c35", ink: "#fbecd9", accent: "#ff8a4c", good: "#5ed6a0" } },
  { id: "arcade", palette: { bg: "#120726", panel: "#1b0d38", card: "#1e0e40", ink: "#f4f0ff", accent: "#ff3ea5", good: "#33f0c0" } },
  { id: "mono", palette: { bg: "#ffffff", panel: "#f2f2f2", card: "#ffffff", ink: "#000000", accent: "#b3001b", good: "#00602f" } },
];

let THEME = (() => {
  try {
    const v = localStorage.getItem("filetoss.theme");
    if (v && THEMES.some((th) => th.id === v)) return v;
  } catch { /* private mode */ }
  return "paper";
})();

document.documentElement.dataset.theme = THEME;

function applyTheme(id) {
  if (!THEMES.some((th) => th.id === id)) return;
  THEME = id;
  document.documentElement.dataset.theme = id;
  try { localStorage.setItem("filetoss.theme", id); } catch { /* private mode */ }
  renderThemes();
}

function renderThemes() {
  const grid = $("#themeGrid");
  if (!grid) return;
  grid.innerHTML = THEMES.map((th) => {
    const p = th.palette;
    const on = th.id === THEME;
    return `<button type="button" class="theme-card${on ? " on" : ""}" data-theme-id="${th.id}" role="radio" aria-checked="${on}" aria-pressed="${on}">
      <div class="theme-prev" style="--p-bg:${p.bg};--p-panel:${p.panel};--p-card:${p.card};--p-ink:${p.ink};--p-accent:${p.accent};--p-good:${p.good}">
        <div class="tp-top"><i></i><i></i><i></i></div>
        <div class="tp-card"><b></b><span></span><em></em></div>
        <div class="tp-btns"><u></u><s></s></div>
      </div>
      <div class="theme-info">
        <div class="theme-name"><span>${esc(t("theme_" + th.id))}</span>${on ? `<span class="theme-check">${esc(t("themeActive"))}</span>` : ""}</div>
        <div class="theme-desc">${esc(t("themeDesc_" + th.id))}</div>
      </div>
    </button>`;
  }).join("");
}

function renderSettings() {
  renderThemes();
  document.querySelectorAll("#langPick button").forEach((b) => b.classList.toggle("on", b.dataset.setlang === LANG));
  const v = (S.info && S.info.version) || "—";
  const plat = { windows: "Windows", macos: "macOS", linux: "Linux" }[S.platform] || S.platform || "—";
  $("#aboutText").textContent = t("aboutText", { version: v, platform: plat });
}

const savedLang = (() => {
  try { return localStorage.getItem("filetoss.lang"); } catch { return null; }
})();
let LANG = savedLang === "en" || savedLang === "es"
  ? savedLang
  : ((navigator.language || "").toLowerCase().startsWith("es") ? "es" : "en");

function explorerWord() {
  if (S.platform === "macos") return LANG === "es" ? "el Finder" : "Finder";
  if (S.platform === "linux") return LANG === "es" ? "el gestor de archivos" : "the file manager";
  return LANG === "es" ? "el Explorador" : "Explorer";
}

function t(k, vars) {
  let s = (I18N[LANG] && I18N[LANG][k]) || I18N.en[k] || k;
  if (vars) {
    for (const [name, val] of Object.entries(vars)) s = s.split(`{${name}}`).join(String(val));
  }
  if (s.includes("{explorer}")) s = s.split("{explorer}").join(explorerWord());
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
  "Cache": "Caché",
  "Movies": "Películas",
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
  "System / installed-program files. Uninstall apps with your system's software manager instead.": "Archivos del sistema o de programas instalados. Desinstala las apps con el gestor de software del sistema.",
  "Cache: apps can rebuild these files, but deleting them may slow apps down until they do.": "Caché: las apps pueden reconstruir estos archivos, pero borrarlos puede hacer que vayan más lentas hasta que lo hagan.",
  "App settings: apps store preferences here. Deleting can reset an app.": "Ajustes de apps: las apps guardan aquí sus preferencias. Borrarlos puede restablecer una app.",
  "Android phones over USB are only supported on Windows.": "Los teléfonos Android por USB solo se admiten en Windows.",
  "AppData: apps store settings here. Temp/cache folders are usually safe; others may break an app.": "AppData: las apps guardan ajustes aquí. Las carpetas Temp/caché suelen ser seguras; otras pueden romper una app.",
  "That's the whole phone or a whole storage - open it and delete things inside.": "Ese es todo el teléfono o todo un almacenamiento: ábrelo y borra cosas de dentro.",
  "The Android system folder holds every app's data. Open it to look, but it can't be deleted whole.": "La carpeta Android del sistema guarda los datos de todas las apps. Ábrela para mirar, pero no se puede borrar entera.",
  "App data: deleting can reset or break that app (game downloads in 'obb' will re-download).": "Datos de app: borrar puede reiniciar o romper esa app (las descargas de juegos en 'obb' se volverán a descargar).",
  "That folder doesn't exist.": "Esa carpeta no existe.",
  "Duplicate search works on folders on this PC.": "La búsqueda de duplicados funciona con carpetas de este PC.",
  "The storage map works on folders on this PC.": "El mapa de almacenamiento funciona con carpetas de este PC.",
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
  "Cancelled - item was not removed.": "Cancelado: el elemento no se eliminó.",
  "Files deleted from a phone can't be restored.": "Los archivos borrados de un teléfono no se pueden restaurar.",
  "It is not in the Recycle Bin anymore.": "Ya no está en la Papelera.",
  "Something with that name is already in the original folder.": "Ya hay algo con ese nombre en la carpeta original.",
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
  history: [],               // local items binned this session, newest last
  restoreBusy: false,
  freed: { pc: 0, phone: 0 },
  goal: 0,                   // goal in bytes for "free X GB" mode (0 = off)
  goalHit: false,
  polling: null,
  previewToken: 0,
  info: null,
  bin: null,
  phones: null,
  platform: null,
  dupes: null,
  dupeSel: new Set(),
  dupePoll: null,
  dupStatus: null,
  dupRoot: "",
  map: null,
  mapPoll: null,
  mapRoot: "",
  mapStack: [],
  mapHover: null,
  clean: null,
  cleanPoll: null,
  cleanPending: null,
  cleanBusy: false,
  filter: { type: "all", size: 0, age: 0 },
};

const isPhonePath = (p) => p.toLowerCase().startsWith("mtp:");
const onPhone = () => !!(S.result && isPhonePath(S.result.root));

const sep = () => (S.platform === "windows" ? "\\" : "/");
const key = (p) => {
  const s = String(p);
  return (S.platform === "linux" ? s : s.toLowerCase()).replace(/[\\/]+$/, "");
};
const under = (child, parent) => key(child).startsWith(key(parent) + sep());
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
  $("#pathInput").placeholder = info.home + sep() + "Downloads";
  $("#spots").innerHTML = info.spots.map((s, i) =>
    `<button class="spot" style="animation-delay:${i * 35}ms" data-path="${esc(s.path)}">${esc(spotLabel(s.label))}<small>${esc(s.path)}</small></button>`).join("");
  $("#driveSpots").innerHTML = info.drives.map((d, i) =>
    `<button class="spot" style="animation-delay:${(info.spots.length + i) * 35}ms" data-path="${esc(d.path)}">${esc(d.path)}<small>${esc(t("usedSize", { size: fmt(d.used) }))}</small></button>`).join("");
  renderDupesSpots();
  renderMapSpots();
}

async function loadInfo() {
  const info = await api("/api/info");
  S.info = info;
  S.platform = info.platform || "windows";
  applyStatic();
  renderDrives(info.drives);
  renderBin(info.bin);
  renderStartInfo();
  if (!$("#settings").classList.contains("hidden")) renderSettings();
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
  if (S.phones) renderPhones(S.phones);
  if (!$("#work").classList.contains("hidden") && S.result) render();
  if (!$("#settings").classList.contains("hidden")) renderSettings();
  if (!$("#dupes").classList.contains("hidden")) {
    if (S.dupes) renderDupes();
    else if (S.dupStatus) renderDupesProgress(S.dupStatus);
    else if (S.dupRoot) $("#dupesSub").textContent = S.dupRoot;
  }
  if (!$("#map").classList.contains("hidden")) {
    if (S.map && S.mapStack.length) renderMap();
    else if (S.mapRoot) $("#mapSub").textContent = S.mapRoot;
  }
  if (!$("#clean").classList.contains("hidden") && S.clean) renderClean();
  renderSession();
  renderGoal();
  if (!$("#scanning").classList.contains("hidden") && S.scanStatus) {
    $("#scanFiles").textContent = t("scanFilesLive", { files: num(S.scanStatus.files), secs: S.scanStatus.elapsed.toFixed(1) });
  }
}

/* ---------------- scanning ---------------- */

function show(view) {
  for (const v of ["start", "scanning", "work", "settings", "dupes", "map", "clean"]) $("#" + v).classList.toggle("hidden", v !== view);
  const sb = $("#settingsBtn");
  if (sb) {
    const on = view === "settings";
    sb.classList.toggle("on", on);
    sb.setAttribute("aria-pressed", on ? "true" : "false");
  }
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

const TYPE_SETS = {
  images: IMG,
  videos: VID,
  audio: AUD,
  docs: new Set([".pdf", ".doc", ".docx", ".txt", ".md", ".rtf", ".odt", ".xls", ".xlsx", ".csv", ".ppt", ".pptx"]),
  archives: new Set([".zip", ".rar", ".7z", ".tar", ".gz", ".iso", ".cab"]),
  installers: new Set([".exe", ".msi", ".msix", ".msp", ".appx", ".dmg", ".pkg"]),
};

function passesFilter(it) {
  const f = S.filter;
  if (f.type === "other") {
    if (it.isDir || Object.values(TYPE_SETS).some((s) => s.has(ext(it)))) return false;
  } else if (f.type !== "all") {
    if (it.isDir || !TYPE_SETS[f.type].has(ext(it))) return false;
  }
  if (f.size && it.size < f.size) return false;
  if (f.age && it.mtime && Date.now() / 1000 - it.mtime < f.age) return false;
  return true;
}

function visible() {
  if (!S.result) return [];
  return S.result[S.mode].filter((it) => (S.showKept || !isKept(it)) && passesFilter(it));
}

function applyFilterControls() {
  $("#fltType").value = S.filter.type;
  $("#fltSize").value = String(S.filter.size);
  $("#fltAge").value = String(S.filter.age);
}

function setFilters({ type, size, age }) {
  S.filter = { type, size, age };
  applyFilterControls();
  S.touched = false;
  S.sel = nextUndecided(visible(), 0);
  render();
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

function parentPath(p) {
  const phone = isPhonePath(p);
  const s = phone ? "\\" : sep();
  const root = String(p).replace(/[\\/]+$/, "");
  const i = root.lastIndexOf(s);
  if (i < 0) return null;
  let parent = root.slice(0, i);
  if (s === "\\") {
    if (!parent.includes("\\")) {
      if (phone) return null;
      parent += "\\";
    }
  } else {
    parent = parent || "/";
  }
  return key(parent) === key(p) ? null : parent;
}

function renderCrumbs() {
  const root = S.result.root;
  const parent = parentPath(root);
  const upHtml = parent
    ? `<button type="button" class="crumb-up" title="${esc(t("upTitle"))}"><span aria-hidden="true">&uarr;</span> ${esc(t("upOneLevel"))}</button><span class="sep">·</span>`
    : "";
  if (isPhonePath(root)) {
    const parts = root.slice(4).split("\\").filter(Boolean);
    let acc = "mtp:";
    const out = parts.map((p, i) => {
      acc = i === 0 ? acc + p : acc + "\\" + p;
      const label = i === 0 ? p + " " + t("phoneCrumbs") : p;
      return `<button data-path="${esc(acc)}">${esc(label)}</button>`;
    });
    $("#crumbs").innerHTML = upHtml + out.join('<span class="sep">\\</span>');
    return;
  }
  const s = sep();
  const parts = root.split(/[\\/]/).filter(Boolean);
  let acc = "";
  const out = parts.map((p, i) => {
    if (s === "/") {
      acc = i === 0 ? "/" + p : acc.replace(/\/$/, "") + "/" + p;
    } else {
      acc = i === 0 ? p + "\\" : acc.replace(/\\$/, "") + "\\" + p;
    }
    return `<button data-path="${esc(acc)}">${esc(p)}</button>`;
  });
  $("#crumbs").innerHTML = upHtml + out.join(`<span class="sep">${esc(s)}</span>`);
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
  renderGoal();
  document.querySelectorAll(".mode").forEach((b) => b.classList.toggle("on", b.dataset.mode === S.mode));
  const left = list.filter((it) => !isPending(it) && !isKept(it) && (it.size > 0 || it.pending)).length;
  $("#remaining").textContent = t("toJudge", { n: left });
  $("#fltBigOld").classList.toggle("on", S.mode === "topFiles" && S.filter.size >= 52428800 && S.filter.age >= 31536000);
  const max = Math.max(1, ...list.map((i) => i.size));
  if (!list.length) {
    $("#rows").innerHTML = `<li class="empty-list">${esc(t("nothingHere"))}</li>`;
    return;
  }
  $("#rows").innerHTML = list.map((it, i) => {
    const cls = ["r", i === S.sel && "sel", isKept(it) && "kept", isPending(it) && "pending binned", it.protected && "locked", it.pending && "weighing"].filter(Boolean).join(" ");
    const rel = S.mode === "topFiles" ? `<div class="p">${esc(it.path.slice(r.root.length).replace(/^[\\/]/, ""))}</div>` : "";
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
        ${it.isDir ? `<button type="button" class="open-folder-btn" title="${esc(t("openFolderTitle"))}">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>
          <span>${esc(t("openFolderToClean"))}</span><kbd>Enter</kbd>
        </button>` : ""}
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

/* ---------------- goal mode ---------------- */

function setGoal(bytes) {
  S.goal = Math.max(0, Math.round(bytes || 0));
  S.goalHit = S.goal > 0 && S.freed.pc >= S.goal;
  const input = $("#goalInput");
  if (input && S.goal > 0) input.value = String(Math.round((S.goal / 1024 ** 3) * 100) / 100);
  renderGoal();
}

function renderGoal() {
  const box = $("#goalBox");
  if (!box) return;
  const goal = S.goal;
  const done = S.freed.pc;
  const clearBtn = $("#goalClear");
  const meter = $("#goalMeter");
  if (clearBtn) clearBtn.classList.toggle("hidden", !goal);
  if (meter) meter.classList.toggle("hidden", !goal);
  box.classList.toggle("has-goal", !!goal);
  if (!goal) return;
  const pct = Math.min(100, (done / goal) * 100);
  const reached = done >= goal;
  $("#goalFill").style.width = pct.toFixed(1) + "%";
  box.classList.toggle("reached", reached);
  $("#goalText").textContent = reached
    ? `${t("goalReached")} \u00b7 ${fmt(done)}`
    : `${t("goalProgress", { done: fmt(done), goal: fmt(goal) })} \u00b7 ${pct.toFixed(0)}%`;
}

function addFreed(bytes, phone = false) {
  if (!bytes) return;
  if (phone) { S.freed.phone += bytes; return; }
  S.freed.pc += bytes;
  if (S.goal > 0 && !S.goalHit && S.freed.pc >= S.goal) {
    S.goalHit = true;
    toast(t("toastGoalDone", { size: fmt(S.freed.pc) }), { ms: 6000 });
  }
  const freedEl = $("#freed");
  if (freedEl) freedEl.textContent = fmt(S.freed.pc);
  renderGoal();
}

function dropFreed(bytes) {
  if (!bytes) return;
  S.freed.pc = Math.max(0, S.freed.pc - bytes);
  if (S.goal > 0 && S.freed.pc < S.goal) S.goalHit = false;
  const freedEl = $("#freed");
  if (freedEl) freedEl.textContent = fmt(S.freed.pc);
  renderGoal();
}

/* ---------------- session history ---------------- */

function recordTrash(item) {
  if (isPhonePath(item.path)) return;
  S.history = S.history.filter((h) => key(h.path) !== key(item.path));
  S.history.push({ path: item.path, name: item.name, size: item.size || 0, isDir: !!(item.isDir || item.dir) });
  renderSession();
}

function renderSession() {
  const boxes = document.querySelectorAll(".session-box");
  if (!boxes.length) return;
  const items = S.history;
  const html = !items.length ? "" : `
    <div class="session-head">
      <div><span class="session-title">${esc(t("sessionTitle"))}</span> <span class="dim">${esc(t("sessionHint"))}</span></div>
      <button type="button" class="ghost tiny" data-session-restore="all"${S.restoreBusy ? " disabled" : ""}>${esc(t("sessionRestoreAll"))}</button>
    </div>
    <ul class="session-list">${items.slice().reverse().map((h) =>
      `<li><span class="session-name">${h.isDir ? esc(t("dirTag")) + " " : ""}${esc(h.name)}</span><span class="session-size">${fmt(h.size)}</span><button type="button" class="ghost tiny" data-session-restore="${esc(h.path)}"${h.busy || S.restoreBusy ? " disabled" : ""}>${esc(t("sessionRestore"))}</button></li>`).join("")}</ul>`;
  boxes.forEach((b) => { b.innerHTML = html; b.classList.toggle("hidden", !items.length); });
}

async function restoreItem(path) {
  const m = S.history.find((h) => key(h.path) === key(path));
  if (!m || m.busy || S.restoreBusy) return false;
  m.busy = true;
  renderSession();
  try {
    const res = await api("/api/restore", { path: m.path });
    S.history = S.history.filter((h) => h !== m);
    dropFreed(m.size || 0);
    if (res.bin) renderBin(res.bin);
    if (res.drives) renderDrives(res.drives, res.phones);
    if (res.bin && !res.bin.items) $("#emptyBin").classList.remove("nudge");
    toast(t("toastRestored", { name: esc(m.name) }), { ms: 2600 });
    renderSession();
    if (S.result && !$("#work").classList.contains("hidden") && under(m.path, S.result.root)) {
      scan(S.result.root, true);
    }
    return true;
  } catch (e) {
    m.busy = false;
    toast(t("toastRestoreFailed", { name: esc(m.name), message: esc(trServer(e.message)) }), { err: true, ms: 5000 });
    renderSession();
    return false;
  }
}

async function restoreAllSession() {
  if (S.restoreBusy || !S.history.length) return;
  const list = S.history.slice().reverse();
  S.restoreBusy = true;
  renderSession();
  let ok = 0, failed = 0;
  for (const h of list) {
    try {
      const res = await api("/api/restore", { path: h.path });
      ok++;
      dropFreed(h.size || 0);
      S.history = S.history.filter((x) => x !== h);
      if (res.bin) renderBin(res.bin);
      if (res.drives) renderDrives(res.drives, res.phones);
    } catch (e) {
      failed++;
      toast(t("toastRestoreFailed", { name: esc(h.name), message: esc(trServer(e.message)) }), { err: true, ms: 5000 });
    }
  }
  S.restoreBusy = false;
  if (S.bin && !S.bin.items) $("#emptyBin").classList.remove("nudge");
  renderSession();
  if (ok) {
    toast(esc(t("toastRestoreAllDone", { n: num(ok) })), { ms: 3500 });
    if (S.result && !$("#work").classList.contains("hidden") && list.some((h) => under(h.path, S.result.root))) {
      scan(S.result.root, true);
    }
  }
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
}

async function commitBin(k) {
  const p = S.pending.get(k);
  if (!p) return;
  try {
    const res = await api("/api/trash", { path: p.item.path });
    S.pending.delete(k);
    addFreed(p.item.size, isPhonePath(p.item.path));
    recordTrash(p.item);
    if (!isPhonePath(p.item.path)) {
      $("#emptyBin").classList.add("nudge");
      if (!S.binHint) {
        S.binHint = true;
        toast(t("toastBinHint"), { ms: 9000 });
      }
    }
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
      if (isPhonePath(a.item.path)) {
        toast(esc(t("toastAlreadyPhone", { name: a.item.name })), { ms: 5000 });
        return;
      }
      if (S.history.some((h) => key(h.path) === a.k)) {
        restoreItem(a.item.path);
        return;
      }
      toast(esc(t("toastAlreadyBin", { name: a.item.name })), { ms: 5000 });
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
  const parent = parentPath(S.result.root);
  if (parent) scan(parent);
}

function toggleMedia() {
  const m = $("#deck .card:not(.flying) video, #deck .card:not(.flying) audio");
  if (!m) return;
  if (m.paused) { m.muted = m.tagName === "VIDEO" ? false : m.muted; m.play(); } else m.pause();
}

/* ---------------- duplicates ---------------- */

function renderDupesSpots() {
  const info = S.info;
  if (!info) return;
  $("#dupesInput").placeholder = info.home + sep() + "Pictures";
  const skip = new Set(["AppData Local", "Temp"]);
  const spots = info.spots.filter((s) => !skip.has(s.label));
  $("#dupesSpots").innerHTML = spots.map((s, i) =>
    `<button type="button" class="spot dupe-spot" style="animation-delay:${i * 35}ms" data-dupes-path="${esc(s.path)}">${esc(spotLabel(s.label))}<small>${esc(s.path)}</small></button>`).join("");
}

function stopDupes() {
  if (S.dupePoll) {
    clearInterval(S.dupePoll);
    S.dupePoll = null;
    S.dupStatus = null;
    api("/api/dupes/cancel", {}).catch(() => {});
  }
}

async function startDupesScan(path) {
  const minSize = +($("#dupesMin").value || 1024);
  try {
    await api("/api/dupes", { path, minSize });
  } catch (e) {
    return toast(esc(trServer(e.message)), { err: true });
  }
  pauseMedia();
  clearInterval(S.dupePoll);
  S.dupes = null;
  S.dupeSel = new Set();
  S.dupRoot = path;
  show("dupes");
  $("#dupesSub").textContent = path;
  $("#dupesResults").classList.add("hidden");
  $("#dupesProgress").classList.remove("hidden");
  $("#dupesProgressRoot").textContent = path;
  $("#dupesPhase").textContent = t("dupesPhaseIndex");
  $("#dupesCounts").textContent = "";
  $("#dupesCurrent").textContent = "";
  const tick = async () => {
    const st = await api("/api/dupes/status").catch(() => null);
    if (!st || st.idle) return;
    S.dupStatus = st;
    renderDupesProgress(st);
    if (!st.done) return;
    clearInterval(S.dupePoll);
    S.dupePoll = null;
    S.dupStatus = null;
    if (st.error) {
      if (!/cancelled|cancelado/i.test(st.error)) toast(esc(trServer(st.error)), { err: true });
      show("start");
      return;
    }
    if (st.result) {
      S.dupes = st.result;
      S.dupeSel = new Set();
      for (const g of st.result.groups) {
        g.files.forEach((f, i) => { if (i > 0) S.dupeSel.add(key(f.path)); });
      }
      renderDupes();
    }
  };
  S.dupePoll = setInterval(tick, 300);
  tick();
}

function cancelDupesScan() {
  stopDupes();
  show("start");
}

function renderDupesProgress(st) {
  if (!st) return;
  const hashing = st.phase === "hash";
  $("#dupesPhase").textContent = t(hashing ? "dupesPhaseHash" : "dupesPhaseIndex");
  $("#dupesCounts").textContent = hashing
    ? t("dupesFilesHashed", { hashed: num(st.hashed), indexed: num(st.files), secs: st.elapsed.toFixed(1) })
    : t("dupesFilesIndexed", { files: num(st.files), secs: st.elapsed.toFixed(1) });
  $("#dupesCurrent").textContent = st.current || "";
}

function dupeSelectedFiles() {
  const out = [];
  if (!S.dupes) return out;
  for (const g of S.dupes.groups) {
    for (const f of g.files) if (S.dupeSel.has(key(f.path))) out.push(f);
  }
  return out;
}

function recomputeDupes() {
  const r = S.dupes;
  if (!r) return;
  r.totalGroups = r.groups.length;
  r.totalFiles = r.groups.reduce((a, g) => a + g.files.length - 1, 0);
  r.wasted = r.groups.reduce((a, g) => a + g.wasted, 0);
}

function removeDupeFile(path) {
  if (!S.dupes) return;
  const k = key(path);
  for (const g of S.dupes.groups) {
    const before = g.files.length;
    g.files = g.files.filter((f) => key(f.path) !== k);
    if (g.files.length !== before) g.wasted = g.size * Math.max(0, g.files.length - 1);
  }
  S.dupes.groups = S.dupes.groups.filter((g) => g.files.length >= 2);
  recomputeDupes();
}

function renderDupeGroups() {
  const r = S.dupes;
  const box = $("#dupesGroups");
  if (!r.groups.length) {
    box.innerHTML = `<div class="dupes-empty"><h2>${esc(t("dupesEmpty"))}</h2><p>${esc(t("dupesEmptyHint"))}</p></div>`;
    return;
  }
  box.innerHTML = r.groups.map((g) => {
    const first = g.files[0] || {};
    const extLabel = (first.ext || "").replace(".", "").toUpperCase() || t("fileWord");
    const rows = g.files.map((f) => {
      const checked = S.dupeSel.has(key(f.path));
      return `<li class="dupe-file${checked ? " on" : ""}">
        <label class="dupe-check" title="${esc(t("dupesCheckTitle"))}">
          <input type="checkbox" data-dupe-path="${esc(f.path)}"${checked ? " checked" : ""} aria-label="${esc(t("dupesCheckTitle"))}">
        </label>
        <div class="dupe-file-main">
          <div class="dupe-file-name">${esc(f.name)}</div>
          <div class="dupe-file-path">${esc(f.path)}</div>
          <div class="dupe-file-meta"><span>${esc(t("modified", { date: fmtDate(f.mtime) }))}</span> · <b class="dupe-state ${checked ? "bin" : "keep"}">${esc(t(checked ? "dupesWillBin" : "dupesKept"))}</b></div>
        </div>
      </li>`;
    }).join("");
    return `<article class="dupe-group">
      <header class="dupe-group-head">
        <div class="dupe-badge">${esc(extLabel)}</div>
        <div class="dupe-group-title">
          <div class="dupe-group-name">${esc(first.name || "")}</div>
          <div class="dupe-group-meta">${esc(t("dupesCopiesLine", { n: g.files.length, size: fmt(g.size) }))}</div>
        </div>
        <div class="dupe-group-waste"><span>${esc(t("dupesWasted"))}</span><b>${fmt(g.wasted)}</b></div>
      </header>
      <ul class="dupe-files">${rows}</ul>
    </article>`;
  }).join("");
}

function updateDupeSummary() {
  const r = S.dupes;
  if (!r) return;
  const selected = dupeSelectedFiles();
  const bytes = selected.reduce((a, f) => a + f.size, 0);
  $("#dupesWasted").textContent = fmt(r.wasted);
  $("#dupesStats").textContent = t("dupesSummary", {
    groups: num(r.totalGroups),
    dups: num(r.totalFiles),
    scanned: num(r.scannedFiles),
  }) + (r.truncated ? " · " + t("dupesTruncated", { n: r.groups.length }) : "");
  $("#dupesSelInfo").textContent = t("dupesSelection", { n: num(selected.length), size: fmt(bytes) });
  const btn = $("#dupesBinBtn");
  btn.disabled = selected.length === 0;
  btn.textContent = selected.length ? t("dupesBinBtn", { n: num(selected.length) }) : t("dupesBinBtnZero");
}

function renderDupes() {
  const r = S.dupes;
  if (!r) return;
  $("#dupesSub").textContent = r.root;
  $("#dupesProgress").classList.add("hidden");
  $("#dupesResults").classList.remove("hidden");
  renderDupeGroups();
  updateDupeSummary();
}

async function binSelectedDupes() {
  if (!S.dupes) return;
  const files = dupeSelectedFiles();
  if (!files.length) return;
  $("#dupesBinBtn").disabled = true;
  const totalBytes = files.reduce((a, f) => a + f.size, 0);
  toast(esc(t("dupesMoving", { n: num(files.length) })), { ms: 2500 });
  let ok = 0, failed = 0, movedBytes = 0;
  for (const f of files) {
    try {
      const res = await api("/api/trash", { path: f.path });
      ok++;
      movedBytes += f.size;
      recordTrash(f);
      S.dupeSel.delete(key(f.path));
      removeDupeFile(f.path);
      if (res.bin) renderBin(res.bin);
      if (res.drives) renderDrives(res.drives, res.phones);
    } catch (e) {
      failed++;
      S.dupeSel.delete(key(f.path));
      toast(t("toastCant", { action: t("actionBin"), name: esc(f.name), message: esc(trServer(e.message)) }), { err: true, ms: 5000 });
    }
  }
  if (ok) $("#emptyBin").classList.add("nudge");
  if (movedBytes) addFreed(movedBytes);
  renderDupes();
  if (failed) toast(esc(t("dupesMovedSome", { ok: num(ok), failed: num(failed) })), { ms: 4500 });
  else if (ok) toast(esc(t("dupesMoved", { n: num(ok), size: fmt(movedBytes) })), { ms: 4500 });
}

/* ---------------- guided cleanup ---------------- */

const CLEAN_BADGES = { temp: "TMP", cache: "CAC", installers: "INS", dumps: "DMP", updates: "UPD" };

const cleanCount = (n, one, many) => `${num(n)} ${t(n === 1 ? one : many)}`;

function clearCleanPending() {
  const p = S.cleanPending;
  if (!p) return null;
  clearTimeout(p.timer);
  p.toast.remove();
  S.cleanPending = null;
  return p;
}

function stopCleanup() {
  if (S.cleanPoll) {
    clearInterval(S.cleanPoll);
    S.cleanPoll = null;
    api("/api/cleanup/cancel", {}).catch(() => {});
  }
  clearCleanPending();
}

async function startCleanupScan() {
  pauseMedia();
  stopDupes();
  stopMap();
  stopCleanup();
  try {
    await api("/api/cleanup", {});
  } catch (e) {
    return toast(esc(trServer(e.message)), { err: true });
  }
  S.clean = null;
  S.cleanBusy = false;
  show("clean");
  $("#cleanSub").textContent = t("cleanSub");
  $("#cleanResults").classList.add("hidden");
  $("#cleanProgress").classList.remove("hidden");
  $("#cleanCounts").textContent = "";
  $("#cleanCurrent").textContent = "";
  const tick = async () => {
    const st = await api("/api/cleanup/status").catch(() => null);
    if (!st || st.idle) return;
    if (!st.done) {
      $("#cleanCounts").textContent = t("scanFilesLive", { files: num(st.files), secs: st.elapsed.toFixed(1) });
      $("#cleanCurrent").textContent = st.current || "";
      return;
    }
    clearInterval(S.cleanPoll);
    S.cleanPoll = null;
    if (st.error) {
      if (!/cancelled|cancelado/i.test(st.error)) toast(esc(trServer(st.error)), { err: true });
      show("start");
      return;
    }
    if (st.result) {
      S.clean = st.result;
      $("#cleanProgress").classList.add("hidden");
      $("#cleanResults").classList.remove("hidden");
      renderClean();
    }
  };
  S.cleanPoll = setInterval(tick, 300);
  tick();
}

function cleanGroupByCat(cat) {
  return S.clean ? S.clean.groups.find((g) => g.category === cat) : null;
}

function renderClean() {
  const r = S.clean;
  if (!r) return;
  $("#cleanSub").textContent = t("cleanSub");
  const items = r.groups.reduce((a, g) => a + g.count, 0);
  $("#cleanTotal").textContent = fmt(r.total);
  $("#cleanStats").textContent = t("cleanStats", {
    groups: cleanCount(r.groups.length, "cleanGroup1", "cleanGroupN"),
    items: cleanCount(items, "cleanItem1", "cleanItemN"),
  });
  const box = $("#cleanGroups");
  if (!r.groups.length) {
    box.innerHTML = `<div class="dupes-empty"><h2>${esc(t("cleanEmptyTitle"))}</h2><p>${esc(t("cleanEmptyHint"))}</p></div>`;
    return;
  }
  box.innerHTML = r.groups.map((g) => {
    const cat = g.category;
    const pending = S.cleanPending && S.cleanPending.cat === cat;
    const rows = g.items.map((it) =>
      `<li><span class="clean-item-name">${it.dir ? esc(t("dirTag")) + " " : ""}${esc(it.name)}</span><span class="clean-item-size">${fmt(it.size)}</span></li>`).join("");
    return `<article class="dupe-group clean-group${pending ? " pending" : ""}">
      <header class="dupe-group-head">
        <div class="dupe-badge">${esc(CLEAN_BADGES[cat] || "")}</div>
        <div class="dupe-group-title">
          <div class="dupe-group-name">${esc(t("clean_" + cat))}</div>
          <div class="dupe-group-meta">${esc(t("cleanDesc_" + cat))} · ${esc(cleanCount(g.count, "cleanItem1", "cleanItemN"))}</div>
        </div>
        <div class="dupe-group-waste"><span>${esc(t("cleanGroupSize"))}</span><b>${fmt(g.size)}</b></div>
      </header>
      <div class="clean-group-body">
        <ul class="clean-items">${rows}</ul>
        <div class="clean-group-actions">
          <button type="button" class="solid clean-bin${pending ? " undo" : ""}" data-clean-cat="${esc(cat)}"${S.cleanBusy ? " disabled" : ""}>${esc(t(pending ? "cleanUndoBtn" : "cleanGroupBtn"))}</button>
        </div>
      </div>
    </article>`;
  }).join("");
}

function cleanBinGroup(cat) {
  if (S.cleanBusy) return;
  if (S.cleanPending) {
    if (S.cleanPending.cat === cat) undoCleanPending();
    return;
  }
  const g = cleanGroupByCat(cat);
  if (!g) return;
  const tst = toast(t("toastCleanBinning", {
    group: esc(t("clean_" + cat)),
    size: fmt(g.size),
    items: esc(cleanCount(g.count, "cleanItem1", "cleanItemN")),
  }), { ms: BIN_DELAY, timer: BIN_DELAY });
  const timer = setTimeout(() => commitCleanGroup(cat), BIN_DELAY);
  S.cleanPending = { cat, timer, toast: tst };
  renderClean();
}

function undoCleanPending() {
  const p = clearCleanPending();
  if (!p) return;
  toast(esc(t("cleanUndone", { group: t("clean_" + p.cat) })), { ms: 1800 });
  renderClean();
}

async function commitCleanGroup(cat) {
  const g = cleanGroupByCat(cat);
  S.cleanPending = null;
  if (!g || !S.clean) {
    renderClean();
    return;
  }
  S.cleanBusy = true;
  renderClean();
  let ok = 0, failed = 0, movedBytes = 0, lastRes = null;
  const done = new Set();
  for (const it of g.items) {
    try {
      const res = await api("/api/trash", { path: it.path });
      ok++;
      movedBytes += it.size;
      done.add(it.path);
      recordTrash(it);
      lastRes = res;
    } catch (e) {
      failed++;
    }
  }
  S.cleanBusy = false;
  if (!S.clean) return;
  S.clean.groups = S.clean.groups
    .map((gr) => {
      if (gr.category !== cat) return gr;
      const items = gr.items.filter((it) => !done.has(it.path));
      return { ...gr, items, count: items.length, size: items.reduce((a, i) => a + i.size, 0) };
    })
    .filter((gr) => gr.items.length);
  S.clean.total = S.clean.groups.reduce((a, gr) => a + gr.size, 0);
  if (movedBytes) addFreed(movedBytes);
  if (lastRes) {
    if (lastRes.bin) renderBin(lastRes.bin);
    if (lastRes.drives) renderDrives(lastRes.drives, lastRes.phones);
    if (ok) $("#emptyBin").classList.add("nudge");
  }
  renderClean();
  if (failed) {
    toast(esc(t("cleanSomeFailed", { failed: num(failed), total: num(ok + failed) })), { err: true, ms: 5000 });
  } else if (ok) {
    const moved = cleanCount(ok, "cleanItem1", "cleanItemN");
    toast(esc(t("cleanDone", { items: moved, size: fmt(movedBytes) })), { ms: 4500 });
  }
}

/* ---------------- storage map ---------------- */

const EXT_HUES = {
  mp4: 6, mkv: 6, mov: 6, avi: 6, webm: 6, m4v: 6,
  jpg: 32, jpeg: 32, png: 32, gif: 32, webp: 32, bmp: 32, svg: 32, ico: 32, heic: 32,
  mp3: 150, wav: 150, flac: 150, m4a: 150, aac: 150, ogg: 150,
  zip: 205, rar: 205, "7z": 205, tar: 205, gz: 205, iso: 205,
  exe: 265, msi: 265, dll: 265, bat: 265,
  pdf: 320, epub: 320, doc: 230, docx: 230, odt: 230,
  xls: 120, xlsx: 120, csv: 120, ppt: 280, pptx: 280,
  txt: 220, md: 220, js: 50, ts: 50, rs: 50, py: 50, json: 50, html: 50, css: 50,
};

function hashHue(s) {
  let h = 0;
  for (let i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) >>> 0;
  return h % 360;
}

function cellColor(node) {
  if (node.dir) return "";
  if (node.small) return "hsl(30 6% 52%)";
  const e = (node.ext || "").toLowerCase();
  if (!e) return "hsl(210 12% 50%)";
  const hue = Object.prototype.hasOwnProperty.call(EXT_HUES, e) ? EXT_HUES[e] : hashHue(e);
  return `hsl(${hue} 52% 48%)`;
}

function renderMapSpots() {
  const info = S.info;
  if (!info) return;
  $("#mapInput").placeholder = info.home;
  $("#mapSpots").innerHTML = info.spots.map((s, i) =>
    `<button type="button" class="spot map-spot" style="animation-delay:${i * 35}ms" data-map-path="${esc(s.path)}">${esc(spotLabel(s.label))}<small>${esc(s.path)}</small></button>`).join("");
}

function stopMap() {
  if (S.mapPoll) {
    clearInterval(S.mapPoll);
    S.mapPoll = null;
    api("/api/treemap/cancel", {}).catch(() => {});
  }
}

async function startMapScan(path) {
  try {
    await api("/api/treemap", { path });
  } catch (e) {
    return toast(esc(trServer(e.message)), { err: true });
  }
  pauseMedia();
  stopDupes();
  clearInterval(S.mapPoll);
  S.map = null;
  S.mapStack = [];
  S.mapHover = null;
  S.mapRoot = path;
  show("map");
  $("#mapSub").textContent = path;
  $("#mapResult").classList.add("hidden");
  $("#mapProgress").classList.remove("hidden");
  $("#mapProgressRoot").textContent = path;
  $("#mapCounts").textContent = "";
  $("#mapCurrent").textContent = "";
  $("#mapInfo").textContent = "";
  const tick = async () => {
    const st = await api("/api/treemap/status").catch(() => null);
    if (!st || st.idle) return;
    if (!st.done) {
      $("#mapCounts").textContent = t("mapCounts", { size: fmt(st.bytes), files: num(st.files), secs: st.elapsed.toFixed(1) });
      $("#mapCurrent").textContent = st.current || "";
      return;
    }
    clearInterval(S.mapPoll);
    S.mapPoll = null;
    if (st.error) {
      if (!/cancelled|cancelado/i.test(st.error)) toast(esc(trServer(st.error)), { err: true });
      show("start");
      return;
    }
    if (st.result) {
      S.map = st.result;
      S.mapStack = [st.result.tree];
      $("#mapProgress").classList.add("hidden");
      $("#mapResult").classList.remove("hidden");
      renderMap();
    }
  };
  S.mapPoll = setInterval(tick, 300);
  tick();
}

function mapWorst(row, sum, side) {
  const s2 = sum * sum;
  const side2 = side * side;
  let max = 0, min = Infinity;
  for (const a of row) {
    if (a.area > max) max = a.area;
    if (a.area < min) min = a.area;
  }
  if (min <= 0) return Infinity;
  return Math.max((side2 * max) / s2, s2 / (side2 * min));
}

// Squarified treemap layout: turns weighted nodes into rectangles.
function layoutRects(nodes, x, y, w, h) {
  const items = nodes.filter((n) => n.size > 0).sort((a, b) => b.size - a.size);
  const total = items.reduce((a, n) => a + n.size, 0);
  if (!total || w <= 0 || h <= 0) return [];
  const scale = (w * h) / total;
  const areas = items.map((n) => ({ node: n, area: n.size * scale }));
  const out = [];
  let rx = x, ry = y, rw = w, rh = h, i = 0;
  while (i < areas.length && rw > 0.05 && rh > 0.05) {
    const side = Math.min(rw, rh);
    let row = [areas[i]];
    let sum = areas[i].area;
    i++;
    while (i < areas.length) {
      const worstNow = mapWorst(row, sum, side);
      const next = areas[i];
      const nextRow = row.concat(next);
      const nextSum = sum + next.area;
      if (mapWorst(nextRow, nextSum, side) > worstNow) break;
      row = nextRow;
      sum = nextSum;
      i++;
    }
    if (rw >= rh) {
      const colW = sum / rh;
      let cy = ry;
      for (const a of row) {
        const ah = a.area / colW;
        out.push({ node: a.node, x: rx, y: cy, w: colW, h: ah });
        cy += ah;
      }
      rx += colW;
      rw -= colW;
    } else {
      const rowH = sum / rw;
      let cx = rx;
      for (const a of row) {
        const aw = a.area / rowH;
        out.push({ node: a.node, x: cx, y: ry, w: aw, h: rowH });
        cx += aw;
      }
      ry += rowH;
      rh -= rowH;
    }
  }
  return out;
}

function mapNodeName(node) {
  return node.small ? t("mapSmall") : node.name;
}

function buildMapCells(parent, nodes, x, y, w, h, depth) {
  const rects = layoutRects(nodes, x, y, w, h);
  for (const r of rects) {
    if (r.w < 0.6 || r.h < 0.6) continue;
    const node = r.node;
    const el = document.createElement("div");
    el.className = "map-cell" + (node.dir ? " dir" : "");
    el.style.cssText = `left:${r.x.toFixed(2)}px;top:${r.y.toFixed(2)}px;width:${r.w.toFixed(2)}px;height:${r.h.toFixed(2)}px`;
    const color = cellColor(node);
    if (color) el.style.background = color;
    el._node = node;
    const label = () => {
      const s = document.createElement("span");
      s.className = "map-label";
      s.textContent = node.name;
      el.appendChild(s);
    };
    const kids = node.dir && node.children && node.children.length ? node.children : null;
    if (node.dir && kids && r.w > 30 && r.h > 26 && depth < 12) {
      label();
      const iw = r.w - 2, ih = r.h - 15;
      if (iw > 6 && ih > 6) {
        const inner = document.createElement("div");
        inner.className = "map-inner";
        inner.style.cssText = `left:1px;top:14px;width:${iw.toFixed(2)}px;height:${ih.toFixed(2)}px`;
        el.appendChild(inner);
        buildMapCells(inner, kids, 0, 0, iw, ih, depth + 1);
      }
    } else if (node.dir && !kids && r.w > 26 && r.h > 16) {
      label();
    } else if (!node.dir && !node.small && r.w > 46 && r.h > 18) {
      label();
    }
    parent.appendChild(el);
  }
}

function mapCurrentNode() {
  return S.mapStack.length ? S.mapStack[S.mapStack.length - 1] : null;
}

function renderMapInfo() {
  const r = S.map, node = mapCurrentNode();
  if (!r || !node) return;
  const pct = r.total ? (node.size / r.total) * 100 : 0;
  const pctTxt = pct >= 0.1 ? pct.toFixed(1) + "%" : "<0.1%";
  $("#mapInfo").innerHTML = `<b>${esc(mapNodeName(node))}</b> \u00b7 ${fmt(node.size)} \u00b7 ${pctTxt} ${esc(t("mapOfTotal"))} \u2014 ${esc(t("mapHint"))}`;
}

function renderMapCrumbs() {
  const stack = S.mapStack;
  $("#mapCrumbs").innerHTML = stack.map((n, i) =>
    `<button type="button" data-map-node="${i}" class="${i === stack.length - 1 ? "cur" : ""}">${esc(n.name || n.path)}</button>`).join('<span class="sep">\u203a</span>');
}

function renderMapLegend(node) {
  const totals = new Map();
  let small = 0;
  const visit = (n) => {
    if (n.dir) {
      for (const c of n.children || []) visit(c);
      return;
    }
    if (n.small) { small += n.size; return; }
    const e = (n.ext || "").toUpperCase() || t("fileWord");
    totals.set(e, (totals.get(e) || 0) + n.size);
  };
  visit(node);
  const top = [...totals.entries()].sort((a, b) => b[1] - a[1]).slice(0, 12);
  const items = top.map(([e]) =>
    `<span><i style="background:${cellColor({ dir: false, ext: e.toLowerCase(), small: false })}"></i>${esc(e)} <span class="dim">${fmt(totals.get(e))}</span></span>`);
  if (small > 0) items.push(`<span><i style="background:${cellColor({ dir: false, small: true })}"></i>${esc(t("mapSmall"))} <span class="dim">${fmt(small)}</span></span>`);
  $("#mapLegend").innerHTML = items.join("");
}

function renderMap() {
  const r = S.map;
  const node = mapCurrentNode();
  const canvas = $("#mapCanvas");
  if (!r || !node) return;
  $("#mapSub").textContent = r.root + (r.truncated ? " \u00b7 " + t("mapTruncated") : "");
  renderMapCrumbs();
  const w = canvas.clientWidth, h = canvas.clientHeight;
  canvas.innerHTML = "";
  if (!node.children || !node.children.length) {
    const empty = document.createElement("div");
    empty.className = "map-empty";
    empty.textContent = t("nothingInside");
    canvas.appendChild(empty);
  } else {
    buildMapCells(canvas, node.children, 0, 0, w, h, 0);
  }
  renderMapLegend(node);
  S.mapHover = null;
  renderMapInfo();
}

/* ---------------- wiring ---------------- */

document.addEventListener("keydown", (e) => {
  if (e.target.matches("input, textarea")) return;
  if (e.ctrlKey && e.key.toLowerCase() !== "z") return;
  const scanning = !$("#scanning").classList.contains("hidden");
  if (scanning) { if (e.key === "Escape") cancelScan(); return; }
  if (!$("#settings").classList.contains("hidden")) {
    if (e.key === "Escape") show("start");
    return;
  }
  if (!$("#dupes").classList.contains("hidden")) {
    if (e.key === "Escape") {
      if (S.dupePoll) cancelDupesScan();
      else show("start");
    }
    return;
  }
  if (!$("#map").classList.contains("hidden")) {
    if (e.key === "Escape") {
      if (S.mapPoll) { stopMap(); show("start"); }
      else if (S.mapStack.length > 1) { S.mapStack.pop(); renderMap(); }
      else show("start");
    }
    return;
  }
  if (!$("#clean").classList.contains("hidden")) {
    if (e.key === "Escape") {
      stopCleanup();
      show("start");
    } else if (e.key.toLowerCase() === "z" && S.cleanPending) {
      e.preventDefault();
      undoCleanPending();
    }
    return;
  }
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
  const themeCard = e.target.closest(".theme-card");
  if (themeCard) { applyTheme(themeCard.dataset.themeId); themeCard.blur(); return; }
  const setLang = e.target.closest("#langPick button");
  if (setLang) { applyLanguage(setLang.dataset.setlang); setLang.blur(); return; }
  const upBtn = e.target.closest(".crumb-up");
  if (upBtn) { up(); return; }
  const openFolder = e.target.closest(".open-folder-btn");
  if (openFolder) { openDir(); return; }
  const dupeSpot = e.target.closest(".dupe-spot");
  if (dupeSpot) { startDupesScan(dupeSpot.dataset.dupesPath); return; }
  const cleanBin = e.target.closest("[data-clean-cat]");
  if (cleanBin) { cleanBinGroup(cleanBin.dataset.cleanCat); return; }
  const sessBtn = e.target.closest("[data-session-restore]");
  if (sessBtn) {
    const v = sessBtn.dataset.sessionRestore;
    if (v === "all") restoreAllSession(); else restoreItem(v);
    return;
  }
  const goalPreset = e.target.closest("[data-goal-gb]");
  if (goalPreset) { setGoal(+goalPreset.dataset.goalGb * 1024 ** 3); return; }
  if (e.target.closest("#goalClear")) { $("#goalInput").value = ""; setGoal(0); return; }
  const mapSpot = e.target.closest(".map-spot");
  if (mapSpot) { startMapScan(mapSpot.dataset.mapPath); return; }
  const mapCrumb = e.target.closest("[data-map-node]");
  if (mapCrumb) { S.mapStack = S.mapStack.slice(0, +mapCrumb.dataset.mapNode + 1); renderMap(); return; }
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
const onFilterChange = () => {
  const f = {
    type: $("#fltType").value,
    size: +$("#fltSize").value || 0,
    age: +$("#fltAge").value || 0,
  };
  setFilters(f);
};
$("#fltType").onchange = onFilterChange;
$("#fltSize").onchange = onFilterChange;
$("#fltAge").onchange = onFilterChange;
$("#fltBigOld").onclick = () => {
  S.mode = "topFiles";
  setFilters({ type: "all", size: 52428800, age: 31536000 });
};
$("#fltClear").onclick = () => setFilters({ type: "all", size: 0, age: 0 });
$("#goalForm").addEventListener("submit", (e) => {
  e.preventDefault();
  const raw = String($("#goalInput").value || "").trim().replace(",", ".");
  const gb = parseFloat(raw);
  if (!(gb > 0)) return toast(esc(t("goalInvalid")), { err: true });
  $("#goalInput").blur();
  setGoal(gb * 1024 ** 3);
});
$("#showKept").onchange = (e) => {
  const cur = current();
  S.showKept = e.target.checked;
  const list = visible();
  const i = cur ? list.findIndex((x) => x.path === cur.path) : -1;
  S.sel = i >= 0 ? i : nextUndecided(list, 0);
  e.target.blur();
  render();
};
$("#settingsBtn").onclick = () => {
  if (!$("#settings").classList.contains("hidden")) { show("start"); return; }
  if (S.polling) { clearInterval(S.polling); S.polling = null; S.scanStatus = null; api("/api/scan/cancel", {}); }
  stopDupes();
  stopMap();
  stopCleanup();
  pauseMedia();
  show("settings");
  renderSettings();
};
$("#settingsBack").onclick = () => show("start");
$("#homeBtn").onclick = () => {
  if (S.polling) { clearInterval(S.polling); S.polling = null; S.scanStatus = null; api("/api/scan/cancel", {}); }
  stopDupes();
  stopMap();
  stopCleanup();
  pauseMedia();
  show("start");
  loadInfo();
};
$("#emptyBin").onclick = async () => {
  if (!S.platform || S.platform === "windows") toast(esc(t("toastConfirmBin")), { ms: 5000 });
  const res = await api("/api/empty-bin", {}).catch((x) => toast(esc(trServer(x.message)), { err: true }));
  if (res && res.bin) {
    renderBin(res.bin); renderDrives(res.drives);
    if (!res.bin.items) {
      $("#emptyBin").classList.remove("nudge");
      S.history = [];
      renderSession();
      toast(esc(t("toastBinEmptied")));
    }
  }
};
$("#dupesForm").addEventListener("submit", (e) => {
  e.preventDefault();
  const v = $("#dupesInput").value.trim().replace(/^"|"$/g, "");
  if (v) { $("#dupesInput").blur(); startDupesScan(v); }
});
$("#dupesBack").onclick = () => { stopDupes(); show("start"); };
$("#dupesCancel").onclick = cancelDupesScan;
$("#dupesSelectAll").onclick = () => {
  if (!S.dupes) return;
  S.dupeSel = new Set();
  for (const g of S.dupes.groups) g.files.forEach((f, i) => { if (i > 0) S.dupeSel.add(key(f.path)); });
  renderDupeGroups();
  updateDupeSummary();
};
$("#dupesSelectNone").onclick = () => {
  if (!S.dupes) return;
  S.dupeSel = new Set();
  renderDupeGroups();
  updateDupeSummary();
};
$("#dupesBinBtn").onclick = binSelectedDupes;
$("#mapForm").addEventListener("submit", (e) => {
  e.preventDefault();
  const v = $("#mapInput").value.trim().replace(/^"|"$/g, "");
  if (v) { $("#mapInput").blur(); startMapScan(v); }
});
$("#cleanBtn").onclick = startCleanupScan;
$("#cleanBack").onclick = () => { stopCleanup(); show("start"); };
$("#cleanCancel").onclick = () => { stopCleanup(); show("start"); };
$("#mapBack").onclick = () => { stopMap(); show("start"); };
$("#mapCancel").onclick = () => { stopMap(); show("start"); };
$("#mapClean").onclick = () => {
  const r = S.map;
  if (!r) return;
  stopMap();
  scan(r.root);
};
$("#mapCanvas").addEventListener("mousemove", (e) => {
  const cell = e.target.closest(".map-cell");
  if (!cell || !cell._node || !S.map) {
    if (S.mapHover) { S.mapHover = null; renderMapInfo(); }
    return;
  }
  if (S.mapHover === cell) return;
  S.mapHover = cell;
  const n = cell._node;
  const pct = S.map.total ? (n.size / S.map.total) * 100 : 0;
  const pctTxt = pct >= 0.1 ? pct.toFixed(1) + "%" : "<0.1%";
  $("#mapInfo").innerHTML = `<b>${esc(mapNodeName(n))}</b> \u00b7 ${fmt(n.size)} \u00b7 ${pctTxt} \u00b7 ${esc(n.path || "")}`;
});
$("#mapCanvas").addEventListener("mouseleave", () => {
  if (S.mapHover) { S.mapHover = null; renderMapInfo(); }
});
$("#mapCanvas").addEventListener("click", (e) => {
  const cell = e.target.closest(".map-cell");
  if (!cell) return;
  // A click on a file block zooms into the folder that holds it.
  const dirCell = cell._node.dir ? cell : cell.parentElement.closest(".map-cell.dir");
  const n = dirCell && dirCell._node;
  if (!n || !n.children || !n.children.length) return;
  S.mapStack.push(n);
  renderMap();
});
$("#mapCanvas").addEventListener("dblclick", (e) => {
  const cell = e.target.closest(".map-cell");
  const n = cell && cell._node;
  if (n && !n.dir && n.path) api("/api/reveal", { path: n.path }).catch(() => {});
});
let mapResizeTimer = 0;
window.addEventListener("resize", () => {
  clearTimeout(mapResizeTimer);
  mapResizeTimer = setTimeout(() => {
    if (S.map && S.mapStack.length && !$("#map").classList.contains("hidden")) renderMap();
  }, 150);
});
document.addEventListener("change", (e) => {
  if (!e.target.matches("input[data-dupe-path]") || !S.dupes) return;
  const k = key(e.target.dataset.dupePath);
  if (e.target.checked) {
    const group = S.dupes.groups.find((g) => g.files.some((f) => key(f.path) === k));
    const othersKept = group ? group.files.filter((f) => key(f.path) !== k && !S.dupeSel.has(key(f.path))).length : 1;
    if (othersKept < 1) {
      e.target.checked = false;
      toast(esc(t("dupesKeepOne")), { err: true });
      return;
    }
    S.dupeSel.add(k);
  } else {
    S.dupeSel.delete(k);
  }
  const row = e.target.closest(".dupe-file");
  if (row) {
    row.classList.toggle("on", e.target.checked);
    const state = row.querySelector(".dupe-state");
    if (state) {
      state.className = "dupe-state " + (e.target.checked ? "bin" : "keep");
      state.textContent = t(e.target.checked ? "dupesWillBin" : "dupesKept");
    }
  }
  updateDupeSummary();
});
document.querySelectorAll("button").forEach((b) => b.addEventListener("keydown", (e) => { if (e.key === " " || e.key === "Enter") e.preventDefault(); }));

applyStatic();
loadInfo();
