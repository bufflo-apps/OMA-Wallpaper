"use strict";
const invoke = window.OMAInvoke;
const listen = window.OMAListen;
const DEMO = !invoke;

const THEMES = ["black","dark-green","navy","dark-gray","caramel","light-gray","slate","beige-pink","lavender","clean-white"];
const I18N = {
  en:{menuFile:"File",menuEdit:"Edit",menuTools:"Tools",menuHelp:"Help",
    chooseFolder:"Choose photo folder…",openFolder:"Open photo folder",quit:"Quit",
    changeNow:"Change now (my folder)",previous:"Previous wallpaper",
    onlineNow:"Online photo now",rescan:"Rescan",settings:"Settings",about:"About / photo credit",close:"Close",
    current:"Current wallpaper",myFolder:"My photo folder",choose:"Choose…",
    recursive:"Include subfolders",
    onlineHint:"Online photos come from Lorem Picsum (picsum.photos), no account or key needed. The photographer credit is shown above.",
    schedule:"Change automatically on a schedule",
    scheduleHint:"Off by default. Nothing changes by itself until you turn this on, and it only runs while this app is open.",
    every:"Every",minutes:"minutes",source:"Source",srcFolder:"My folder",srcOnline:"Online (Lorem Picsum)",
    listHint:"Click a photo in the list to set it right away. “Change now” picks one at random.",
    onlineSize:"Online photo size",autostart:"Start on login (needed for the schedule after reboot)",
    autostartHint:"Only registered when you turn it on here. The schedule itself stays off unless you enable it on the main screen.",
    theme:"Theme",language:"Language",saveClose:"Save & Close",
    aboutText:"Wallpaper changer for Linux. Random photos from your own folder, or online photos from Lorem Picsum (picsum.photos) — free to use, photographer credit shown in the app. On KDE Plasma the wallpaper is set on every screen through the Plasma shell; GNOME, XFCE, Cinnamon, MATE, LXQt, Sway and Hyprland are supported as far as their tools allow. The schedule is off by default and only runs while the app is open.",
    schedOn:"Schedule ON",schedOff:"Schedule OFF",nextAt:"next change",noCurrent:"No wallpaper set from this app yet.\nPress “Change now” or “Online photo now”.",
    noPreview:"(preview skipped — large file)",fromFolder:"From my folder",fromOnline:"Online photo",
    creditSource:"source page",photosFound:"photos found",truncated:"(very many — showing the first 20,000)",
    scanning:"Scanning folder…",noPhotos:"No photos in this folder.",noMatch:"No matching photos.",
    showingFirst:"showing first 200 — use search to narrow down",
    searchPh:"Search photos…",working:"Working…",downloading:"Downloading online photo…",
    doneFolder:"Wallpaper changed (my folder)",doneOnline:"Wallpaper changed (online photo)",
    doneFile:"Wallpaper changed",donePrev:"Back to the previous wallpaper",failed:"Failed",
    scheduledDone:"Scheduled change done",scheduledFail:"Scheduled change failed",
    folderSaved:"Folder saved",settingsSaved:"Settings saved",dataFile:"State file: ",
    demoNote:"Demo preview (not connected to the desktop)"},
  ko:{menuFile:"파일",menuEdit:"편집",menuTools:"도구",menuHelp:"도움말",
    chooseFolder:"사진 폴더 선택…",openFolder:"사진 폴더 열기",quit:"종료",
    changeNow:"지금 바꾸기 (내 폴더)",previous:"이전 사진으로 되돌리기",
    onlineNow:"온라인 사진으로 바꾸기",rescan:"다시 스캔",settings:"설정",about:"정보 / 사진 출처",close:"닫기",
    current:"현재 배경화면",myFolder:"내 사진 폴더",choose:"선택…",
    recursive:"하위 폴더 포함",
    onlineHint:"온라인 사진은 Lorem Picsum(picsum.photos)에서 가져와요. 계정·키가 필요 없고, 사진가 출처는 위에 표시돼요.",
    schedule:"예약해서 자동으로 바꾸기",
    scheduleHint:"기본은 꺼짐이에요. 켜기 전에는 저절로 바뀌지 않고, 이 앱이 열려 있을 때만 동작해요.",
    every:"간격",minutes:"분마다",source:"가져올 곳",srcFolder:"내 폴더",srcOnline:"온라인 (Lorem Picsum)",
    listHint:"목록에서 사진을 누르면 바로 그 사진으로 바뀌어요. “지금 바꾸기”는 무작위로 골라요.",
    onlineSize:"온라인 사진 크기",autostart:"로그인할 때 시작 (재부팅 후 예약에 필요)",
    autostartHint:"여기서 켤 때만 등록돼요. 예약 자체는 메인 화면에서 켜지 않으면 꺼진 상태로 남아요.",
    theme:"테마",language:"언어",saveClose:"저장하고 닫기",
    aboutText:"리눅스 배경화면 교체 프로그램이에요. 내 폴더 사진 무작위 교체, 또는 Lorem Picsum(picsum.photos) 온라인 사진(무료 사용, 사진가 출처 앱에 표시)을 써요. KDE Plasma에서는 Plasma 셸로 모든 화면에 적용하고, GNOME·XFCE·Cinnamon·MATE·LXQt·Sway·Hyprland는 각 도구 범위에서 지원해요. 예약은 기본 꺼짐이고 앱이 열려 있을 때만 동작해요.",
    schedOn:"예약 켜짐",schedOff:"예약 꺼짐",nextAt:"다음 교체",noCurrent:"아직 이 앱으로 바꾼 배경화면이 없어요.\n“지금 바꾸기”나 “온라인 사진으로 바꾸기”를 눌러주세요.",
    noPreview:"(큰 파일이라 미리보기 생략)",fromFolder:"내 폴더 사진",fromOnline:"온라인 사진",
    creditSource:"출처 페이지",photosFound:"장 찾음",truncated:"(너무 많아서 처음 20,000장만)",
    scanning:"폴더 스캔 중…",noPhotos:"이 폴더에 사진이 없어요.",noMatch:"맞는 사진이 없어요.",
    showingFirst:"처음 200장만 표시 — 검색으로 좁혀주세요",
    searchPh:"사진 검색…",working:"작업 중…",downloading:"온라인 사진 받는 중…",
    doneFolder:"배경화면을 바꿨어요 (내 폴더)",doneOnline:"배경화면을 바꿨어요 (온라인 사진)",
    doneFile:"배경화면을 바꿨어요",donePrev:"이전 사진으로 되돌렸어요",failed:"실패했어요",
    scheduledDone:"예약 교체 완료",scheduledFail:"예약 교체 실패",
    folderSaved:"폴더를 저장했어요",settingsSaved:"설정을 저장했어요",dataFile:"상태 파일: ",
    demoNote:"데모 미리보기 (데스크톱과 연결 안 됨)"}
};

let state = null;      // StateView from Rust
let files = [];        // scanned folder photos
let truncated = false;
let busy = false;
const $ = (id) => document.getElementById(id);
const t = () => I18N[state?.settings?.lang === "ko" ? "ko" : "en"];

function demoState() {
  return {
    settings:{folder:"/home/user/Pictures",recursive:true,schedule_enabled:false,interval_min:30,
      schedule_source:"folder",online_width:1920,online_height:1080,theme:"caramel",lang:"en",autostart:false,favorites:[],excluded:[],follow_symlinks:false,avoid_recent:10,fill_mode:"fill"},
    current:{path:"/home/user/Pictures/lake-sunset.jpg",source:"folder",credit:"",credit_url:"",at:0},
    can_previous:true,can_next:false,history:[],de:"kde",method:"KDE Plasma (qdbus)",method_warning:"",
    autostart_on:false,data_path:"~/.local/share/omawallpaper/state.json",next_due_at:0
  };
}

async function call(cmd, args) {
  if (DEMO) return null;
  return invoke(cmd, args);
}

function toast(msg) {
  const el = $("toast");
  el.textContent = msg;
  el.classList.remove("hidden");
  clearTimeout(toast._timer);
  toast._timer = setTimeout(() => el.classList.add("hidden"), 2000);
}

// --- common progress status window: task name, current item, real % or indeterminate ---
function progEnsure() {
  if (document.getElementById("progOverlay")) return;
  const d = document.createElement("div");
  d.id = "progOverlay"; d.hidden = true;
  d.innerHTML = '<div class="prog-card" role="status" aria-live="polite">' +
    '<div class="prog-title" id="progTitle"></div>' +
    '<div class="prog-item" id="progItem"></div>' +
    '<div class="prog-track"><div class="prog-fill indet" id="progFill"></div></div>' +
    '<div class="prog-meta"><span id="progPct"></span><span id="progCount"></span></div></div>';
  document.body.appendChild(d);
}
function progShow(title, item, total) {
  progEnsure();
  document.getElementById("progTitle").textContent = title || "";
  const it = document.getElementById("progItem");
  it.textContent = item || ""; it.title = item || "";
  const fill = document.getElementById("progFill");
  fill.className = "prog-fill indet"; fill.style.width = "";
  document.getElementById("progPct").textContent = "";
  document.getElementById("progCount").textContent = total ? `0 / ${total}` : "";
  document.getElementById("progOverlay").hidden = false;
}
function progUpdate(done, total, item) {
  progEnsure();
  if (item !== undefined) {
    const it = document.getElementById("progItem");
    it.textContent = item || ""; it.title = item || "";
  }
  const fill = document.getElementById("progFill");
  if (total > 0) {
    const pct = Math.min(100, Math.round(done * 100 / total));
    fill.className = "prog-fill"; fill.style.width = pct + "%";
    document.getElementById("progPct").textContent = pct + "%";
    document.getElementById("progCount").textContent = `${done} / ${total}`;
  } else {
    fill.className = "prog-fill indet"; fill.style.width = "";
    document.getElementById("progPct").textContent = "";
    document.getElementById("progCount").textContent = "";
  }
}
function progHide() {
  const d = document.getElementById("progOverlay");
  if (d) d.hidden = true;
}


function showResult(kind, text) {
  const bar = $("resultBar");
  bar.className = "result " + kind;
  bar.innerHTML = "";
  if (kind === "busy") {
    const sp = document.createElement("span");
    sp.className = "spinner";
    bar.appendChild(sp);
  }
  bar.appendChild(document.createTextNode(text));
  bar.classList.remove("hidden");
}

function setBusy(on, label, item) {
  busy = on;
  for (const id of ["changeBtn","onlineBtn","prevBtn","chooseBtn","rescanBtn"]) {
    $(id).disabled = on || (id === "prevBtn" && !state?.can_previous);
  }
  if (on) { showResult("busy", label || t().working); progShow(label || t().working, item || ""); }
  else progHide();
}

function baseName(p) { return (p || "").split("/").pop() || p || ""; }

function applyLangTheme() {
  document.documentElement.dataset.theme = state.settings.theme || "caramel";
  document.documentElement.lang = state.settings.lang || "en";
  document.querySelectorAll("[data-i18n]").forEach(el => {
    const key = el.dataset.i18n;
    if (t()[key]) el.textContent = t()[key];
  });
  $("search").placeholder = t().searchPh;
  // select options keep their data-i18n text from the loop above
}

async function render() {
  applyLangTheme();
  const s = state.settings;
  const badge = $("scheduleBadge");
  badge.textContent = s.schedule_enabled
    ? `${t().schedOn} · ${s.interval_min}${state.settings.lang === "ko" ? "분" : " min"}`
    : t().schedOff;
  badge.className = "badge " + (s.schedule_enabled ? "on" : "off");
  $("methodBadge").textContent = state.method || state.de;
  const warn = $("warnBar");
  if (state.method_warning) { warn.textContent = state.method_warning; warn.classList.remove("hidden"); }
  else warn.classList.add("hidden");

  $("scheduleOn").checked = !!s.schedule_enabled;
  $("intervalSel").value = String(s.interval_min);
  if ($("intervalSel").value !== String(s.interval_min)) $("intervalSel").value = "30";
  $("sourceSel").value = s.schedule_source;
  $("recursiveOn").checked = !!s.recursive;
  if (document.activeElement !== $("folderPath")) $("folderPath").value = s.folder;
  $("nextDue").textContent = (s.schedule_enabled && state.next_due_at > 0)
    ? `${t().nextAt}: ${new Date(state.next_due_at * 1000).toLocaleTimeString(
        s.lang === "ko" ? "ko-KR" : "en-US", {hour:"2-digit", minute:"2-digit"})}`
    : "";
  $("prevBtn").disabled = busy || !state.can_previous;
  $("status").textContent = DEMO ? t().demoNote : "";

  const cur = state.current;
  const img = $("previewImg"), empty = $("previewEmpty");
  if (!cur) {
    img.classList.add("hidden"); empty.classList.remove("hidden");
    empty.textContent = t().noCurrent;
    $("currentPath").textContent = "";
    $("creditLine").textContent = "";
  } else {
    $("currentPath").textContent = cur.path;
    const credit = $("creditLine");
    credit.innerHTML = "";
    const label = cur.source === "online"
      ? `${t().fromOnline} · ${cur.credit || "Lorem Picsum"}`
      : t().fromFolder;
    credit.appendChild(document.createTextNode(label));
    if (cur.credit_url) {
      credit.appendChild(document.createTextNode(" · "));
      const a = document.createElement("a");
      a.href = "#"; a.textContent = t().creditSource;
      a.addEventListener("click", (e) => { e.preventDefault(); call("open_path", {path: cur.credit_url}); });
      credit.appendChild(a);
    }
    if (DEMO) {
      img.classList.add("hidden"); empty.classList.remove("hidden");
      empty.textContent = "🖼 " + baseName(cur.path);
    } else {
      const src = await call("preview_data", {path: cur.path});
      if (src) { img.src = src; img.classList.remove("hidden"); empty.classList.add("hidden"); }
      else { img.classList.add("hidden"); empty.classList.remove("hidden"); empty.textContent = "🖼 " + baseName(cur.path) + "\n" + t().noPreview; }
    }
  }
  $("fillSel").value=s.fill_mode||"fill"; $("followSym").checked=!!s.follow_symlinks; $("avoidRecent").value=s.avoid_recent??10;
  $("nextBtn").disabled=busy||!state.can_next;
  $("favList").textContent="★ "+(s.favorites||[]).length+" · 🚫 "+(s.excluded||[]).length;
  $("historyList").textContent=(state.history||[]).slice(-8).map(e=>baseName(e.path)).join(" → ");
  renderList();
}

function renderList() {
  const q = $("search").value.trim().toLowerCase();
  const matched = q ? files.filter(f => f.toLowerCase().includes(q)) : files;
  $("folderCount").textContent = files.length
    ? `${files.length.toLocaleString()} ${t().photosFound}${truncated ? " " + t().truncated : ""}`
    : "";
  const list = $("fileList");
  list.innerHTML = "";
  if (!matched.length) {
    const d = document.createElement("div");
    d.className = "list-note";
    d.textContent = files.length ? t().noMatch : t().noPhotos;
    list.appendChild(d);
    return;
  }
  const curPath = state.current?.path || "";
  for (const f of matched.slice(0, list._limit||200)) {
    const row = document.createElement("div");
    row.className = "file-item" + (f === curPath ? " current" : "");
    row.textContent = (f === curPath ? "● " : "") + baseName(f);
    row.title = f;
    row.addEventListener("click", () => changeToPath(f));
    list.appendChild(row);
  }
  if (matched.length > (list._limit||200)) {
    const d = document.createElement("div");
    d.className = "list-note";
    d.textContent = `${matched.length.toLocaleString()} · ${t().showingFirst}`;
    list.appendChild(d);
  }
}

async function refresh() {
  state = DEMO ? demoState() : await call("get_state");
  await render();
}

async function rescan() {
  if (DEMO) {
    files = ["/home/user/Pictures/lake-sunset.jpg","/home/user/Pictures/mountain.png",
             "/home/user/Pictures/family/beach.jpg","/home/user/Pictures/city-night.webp"];
    truncated = false; renderList(); return;
  }
  $("folderCount").textContent = t().scanning;
  progShow(t().scanning, state.settings.folder);
  try {
    const res = await call("scan_folder_cmd", {
      folder: state.settings.folder, recursive: state.settings.recursive, followSymlinks: !!state.settings.follow_symlinks
    });
    files = res.files; truncated = res.truncated; $("unreadableList").textContent=(res.unreadable||[]).length?("⚠ 읽을 수 없음: "+res.unreadable.slice(0,5).join(", ")):"";
    toast(`${files.length.toLocaleString()} ${t().photosFound}`);
  } catch (e) {
    showResult("fail", `${t().failed}: ${e}`);
    toast(`${t().failed}: ${e}`);
  } finally { progHide(); }
  renderList();
}

async function saveSettings(patch, quiet) {
  const settings = {...state.settings, ...patch};
  if (DEMO) { state.settings = settings; await render(); return; }
  state = await call("save_settings", {settings});
  await render();
  if (!quiet) toast(t().settingsSaved);
}

function resultText(res, scheduled) {
  const done = {changed_folder:t().doneFolder, changed_online:t().doneOnline,
                changed_file:t().doneFile, previous:t().donePrev}[res.code];
  if (res.code === "failed") {
    return `${scheduled ? t().scheduledFail : t().failed}: ${res.detail}`;
  }
  const head = scheduled ? `${t().scheduledDone} — ${done}` : done;
  return `${head} · ${baseName(res.detail)}${res.method ? " · " + res.method : ""}`;
}

async function runChange(cmd, args, busyLabel, item) {
  if (busy) return;
  setBusy(true, busyLabel, item);
  try {
    if (DEMO) { showResult("ok", t().demoNote); return; }
    const res = await call(cmd, args);
    showResult(res.code === "failed" ? "fail" : "ok", resultText(res, false));
    toast(resultText(res, false));
    await refresh();
  } catch (e) {
    showResult("fail", `${t().failed}: ${e}`);
    toast(`${t().failed}: ${e}`);
    await refresh().catch(() => {});
  } finally {
    setBusy(false);
    await render();
  }
}

const changeNow = () => runChange("change_now_cmd", {source:"folder"}, t().working, state?.settings?.folder || "");
const onlineNow = () => runChange("change_now_cmd", {source:"online"}, t().downloading, "Lorem Picsum");
const goPrevious = () => runChange("previous_cmd", {}, t().working);
const changeToPath = (p) => runChange("change_to_path_cmd", {path:p}, t().working, p);

// ---------- menus ----------
function closeMenus() {
  document.querySelectorAll(".menu-list").forEach(m => m.classList.add("hidden"));
  document.querySelectorAll(".menu-btn").forEach(b => b.classList.remove("open"));
}
document.querySelectorAll(".menu-btn").forEach(btn => {
  btn.addEventListener("click", (e) => {
    e.stopPropagation();
    const list = $("menu-" + btn.dataset.menu);
    const wasHidden = list.classList.contains("hidden");
    closeMenus();
    if (wasHidden) { list.classList.remove("hidden"); btn.classList.add("open"); }
  });
});
document.addEventListener("click", closeMenus);

async function chooseFolder() {
  closeMenus();
  if (DEMO) return;
  try {
    const picked = await call("pick_folder_cmd", {current: state.settings.folder});
    if (picked) {
      await saveSettings({folder: picked}, true);
      toast(t().folderSaved);
      await rescan();
    }
  } catch (e) {
    showResult("fail", `${t().failed}: ${e}`);
  }
}

function openSettings() {
  closeMenus();
  const s = state.settings;
  $("setSize").value = `${s.online_width}x${s.online_height}`;
  if (!$("setSize").value) $("setSize").value = "1920x1080";
  $("setAutostart").checked = !!s.autostart;
  const themeSel = $("setTheme");
  themeSel.innerHTML = "";
  for (const name of THEMES) {
    const o = document.createElement("option");
    o.value = name; o.textContent = name;
    themeSel.appendChild(o);
  }
  themeSel.value = s.theme;
  $("setLang").value = s.lang;
  $("dataPath").textContent = t().dataFile + state.data_path;
  $("settingsPanel").classList.remove("hidden");
}

// ---------- wiring ----------
$("changeBtn").addEventListener("click", changeNow);
$("onlineBtn").addEventListener("click", onlineNow);
$("prevBtn").addEventListener("click", goPrevious);
$("chooseBtn").addEventListener("click", chooseFolder);
$("rescanBtn").addEventListener("click", async () => {
  const typed = $("folderPath").value.trim();
  if (typed && typed !== state.settings.folder) await saveSettings({folder: typed}, true);
  await rescan();
});
$("folderPath").addEventListener("keydown", (e) => { if (e.key === "Enter") $("rescanBtn").click(); });
let _st; $("search").addEventListener("input",()=>{clearTimeout(_st);_st=setTimeout(()=>{$("fileList")._limit=200;renderList();},120);});
$("fileList").addEventListener("scroll",e=>{const el=e.target;if(el.scrollTop+el.clientHeight>el.scrollHeight-200){el._limit=(el._limit||200)+200;renderList();}});
$("recursiveOn").addEventListener("change", async (e) => {
  await saveSettings({recursive: e.target.checked}, true);
  await rescan();
});
$("scheduleOn").addEventListener("change", (e) =>
  saveSettings({schedule_enabled: e.target.checked}, true));
$("intervalSel").addEventListener("change", (e) =>
  saveSettings({interval_min: parseInt(e.target.value, 10)}, true));
$("sourceSel").addEventListener("change", (e) =>
  saveSettings({schedule_source: e.target.value}, true));

$("mChooseFolder").addEventListener("click", chooseFolder);
$("mOpenFolder").addEventListener("click", () => { closeMenus(); call("open_path", {path: state.settings.folder}); });
$("mQuit").addEventListener("click", () => call("quit_app"));
$("mChangeNow").addEventListener("click", () => { closeMenus(); changeNow(); });
$("mPrevious").addEventListener("click", () => { closeMenus(); goPrevious(); });
$("mOnline").addEventListener("click", () => { closeMenus(); onlineNow(); });
$("mRescan").addEventListener("click", () => { closeMenus(); rescan(); });
$("mSettings").addEventListener("click", openSettings);
$("mAbout").addEventListener("click", () => { closeMenus(); $("aboutPanel").classList.remove("hidden"); });
$("aboutClose").addEventListener("click", () => $("aboutPanel").classList.add("hidden"));
$("settingsClose").addEventListener("click", async () => {
  const [w, h] = $("setSize").value.split("x").map(n => parseInt(n, 10));
  $("settingsPanel").classList.add("hidden");
  await saveSettings({
    online_width: w, online_height: h,
    autostart: $("setAutostart").checked,
    theme: $("setTheme").value,
    lang: $("setLang").value
  });
});

$("favBtn").addEventListener("click",async()=>{const cur=state.current?.path;if(!cur)return;const f=new Set(state.settings.favorites||[]);f.has(cur)?f.delete(cur):f.add(cur);await saveSettings({favorites:[...f]});});
$("excludeBtn").addEventListener("click",async()=>{const cur=state.current?.path;if(!cur||!confirm(cur))return;await saveSettings({excluded:[...new Set([...(state.settings.excluded||[]),cur])]});await rescan();});
$("nextBtn").addEventListener("click",()=>runChange("next_cmd",{},t().working));
$("fillSel").addEventListener("change",e=>saveSettings({fill_mode:e.target.value},true));
$("followSym").addEventListener("change",async e=>{await saveSettings({follow_symlinks:e.target.checked},true);await rescan();});
$("avoidRecent").addEventListener("change",e=>saveSettings({avoid_recent:parseInt(e.target.value,10)||0},true));
(async () => {
  await refresh();
  await rescan();
  if (listen) {
    await listen("wallpaper-result", async (event) => {
      const res = event.payload;
      showResult(res.code === "failed" ? "fail" : "ok", resultText(res, true));
      toast(resultText(res, true));
      await refresh();
    });
  }
  // Keep the "next change" clock honest while the app sits open.
  setInterval(() => { if (!busy && state?.settings?.schedule_enabled) refresh(); }, 30000);
})();
