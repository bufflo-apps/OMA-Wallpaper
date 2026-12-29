"use strict";
window.OMAInvoke=window.__TAURI_INTERNALS__?(cmd,args)=>window.__TAURI_INTERNALS__.invoke(cmd,args):undefined;
window.OMAListen=window.__TAURI_INTERNALS__?(ev,cb)=>window.__TAURI_INTERNALS__.invoke("plugin:event|listen",{event:ev,target:{kind:"Any"},handler:window.__TAURI_INTERNALS__.transformCallback(cb)}):undefined;
